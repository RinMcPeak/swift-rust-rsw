/*
 rsw-lsp: the language server for .rsw files.

 An editor starts it and talks to it over standard input and output. It gives
 two things: squiggles, and completions for what only this tool knows.

     squiggles     problems with what is marked to cross, as you type
                   errors and warnings from swiftc and rustc, when you save
     completions   section markers, the // @interop marker, and the names
                   that cross the boundary

 It does not stand in for Swift's or Rust's own language servers. See
 completions.rs for what is offered and building.rs for how compiler errors
 are found.
*/

mod building;
mod completions;
mod places;
mod project;
mod squiggles;
mod whereabouts;
mod wire;

use completions::Cursor;
use project::OpenFiles;
use serde_json::{json, Value};
use squiggles::{Squiggle, SquigglesByFile};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/* What the server knows at any moment. The thread that builds shares it with the one that listens. */
#[derive(Default)]
struct Known {
    open: OpenFiles,
    /* Found by the scanner in what is on screen now. */
    while_typing: SquigglesByFile,
    /* Found by the last build of each project, keyed by project folder. */
    when_built: HashMap<PathBuf, SquigglesByFile>,
    /* Files the editor has been told to underline something in, so that it can be told to stop. */
    underlined: BTreeSet<PathBuf>,
    builds: HashMap<PathBuf, Build>,
}

/* A save while a build is running is answered with one more build when it ends, never with two at once. */
#[derive(Clone, Copy, PartialEq)]
enum Build {
    Running,
    RunningAndWantedAgain,
}

type Shared = Arc<Mutex<Known>>;

fn main() {
    let known = Shared::default();
    let mut input = std::io::stdin().lock();
    while let Some(message) = wire::next_message(&mut input) {
        if handled_the_last(&message, &known) {
            break;
        }
    }
}

/* Deals with one message; true once the editor has said it is finished. */
fn handled_the_last(message: &Value, known: &Shared) -> bool {
    let method = message["method"].as_str().unwrap_or("");
    let parameters = &message["params"];
    let file = places::path_behind(parameters["textDocument"]["uri"].as_str().unwrap_or(""));

    match (method, file) {
        ("initialize", _) => answer(message, what_this_server_does()),
        ("shutdown", _) => answer(message, Value::Null),
        ("exit", _) => return true,
        ("textDocument/didOpen", Some(file)) => {
            remember(&file, parameters["textDocument"]["text"].as_str(), known);
            check_while_typing(&file, known);
            build_in_the_background(&file, known);
        }
        ("textDocument/didChange", Some(file)) => {
            let whole_text = parameters["contentChanges"].as_array().and_then(|changes| changes.last());
            remember(&file, whole_text.and_then(|change| change["text"].as_str()), known);
            check_while_typing(&file, known);
        }
        ("textDocument/didSave", Some(file)) => build_in_the_background(&file, known),
        ("textDocument/didClose", Some(file)) => {
            known.lock().unwrap().open.remove(&file);
        }
        ("textDocument/completion", Some(file)) => answer(message, offers_for(&file, parameters, known)),
        _ if message.get("id").is_some() && !method.is_empty() => refuse(message),
        _ => {}
    }
    false
}

fn what_this_server_does() -> Value {
    json!({
        "capabilities": {
            /* 1 asks the editor for the whole text on every change, which is all a file this size needs. */
            "textDocumentSync": { "openClose": true, "change": 1, "save": { "includeText": false } },
            "completionProvider": { "triggerCharacters": ["-", "@", ":", "/"] },
        },
        "serverInfo": { "name": "rsw-lsp", "version": env!("CARGO_PKG_VERSION") },
    })
}

fn remember(file: &Path, text: Option<&str>, known: &Shared) {
    if let Some(text) = text {
        known.lock().unwrap().open.insert(file.to_path_buf(), text.to_string());
    }
}

// ---------------------------------------------------------------------------
// Squiggles
// ---------------------------------------------------------------------------

/* The files to read together with one file: its whole project, or the file alone if it is in none. */
fn sources_around(file: &Path) -> Vec<PathBuf> {
    match project::project_holding(file) {
        Some(project) => project::sources_of(&project),
        None => vec![file.to_path_buf()],
    }
}

fn check_while_typing(file: &Path, known: &Shared) {
    let sources = sources_around(file);
    let mut known = known.lock().unwrap();
    let scan = project::scan_of(&sources, &known.open);
    let found = squiggles::from_scanning(&scan);
    for source in &sources {
        known.while_typing.remove(source);
    }
    known.while_typing.extend(found);
    tell_the_editor(&mut known);
}

/*
 Building takes seconds, so it runs on a thread of its own and the squiggles
 it finds arrive when it is done. Nothing is built for a file outside a project.
*/
fn build_in_the_background(file: &Path, known: &Shared) {
    let Some(project) = project::project_holding(file) else { return };
    {
        let mut known = known.lock().unwrap();
        if known.builds.contains_key(&project) {
            known.builds.insert(project, Build::RunningAndWantedAgain);
            return;
        }
        known.builds.insert(project.clone(), Build::Running);
    }
    let known = Arc::clone(known);
    std::thread::spawn(move || loop {
        let found = squiggles_from_one_build_of(&project, &known);
        let mut known = known.lock().unwrap();
        known.when_built.insert(project.clone(), found);
        tell_the_editor(&mut known);
        if known.builds.get(&project) == Some(&Build::RunningAndWantedAgain) {
            known.builds.insert(project.clone(), Build::Running);
        } else {
            known.builds.remove(&project);
            return;
        }
    });
}

fn squiggles_from_one_build_of(project: &Path, known: &Shared) -> SquigglesByFile {
    match building::complaints_from_building(project) {
        Ok(complaints) => {
            let open = known.lock().unwrap().open.clone();
            let mut found = complaints.placed;
            for message in complaints.unplaced {
                let (file, squiggle) = whereabouts::placed_by_what_it_names(&message, project, &open);
                found.entry(file).or_default().push(squiggle);
            }
            found
        }
        Err(reason) => {
            log(&reason);
            SquigglesByFile::new()
        }
    }
}

/* Sends every file's current underlines, and clears files that no longer have any. */
fn tell_the_editor(known: &mut Known) {
    let mut by_file: HashMap<PathBuf, Vec<&Squiggle>> = HashMap::new();
    let every_source = known.while_typing.iter().chain(known.when_built.values().flatten());
    for (file, squiggles) in every_source {
        let listed = by_file.entry(file.clone()).or_default();
        for squiggle in squiggles {
            /* A problem the scanner finds is also the first thing a build reports; once is enough. */
            if !listed.iter().any(|already| already.line == squiggle.line && already.message == squiggle.message) {
                listed.push(squiggle);
            }
        }
    }

    let mut output = std::io::stdout().lock();
    let cleared: Vec<PathBuf> = known.underlined.iter().filter(|file| !by_file.contains_key(*file)).cloned().collect();
    for file in &cleared {
        wire::send(&mut output, &squiggles::publication_for(file, &[], &known.open));
    }
    for (file, squiggles) in &by_file {
        wire::send(&mut output, &squiggles::publication_for(file, squiggles, &known.open));
    }
    known.underlined = by_file.into_keys().collect();
}

// ---------------------------------------------------------------------------
// Completions
// ---------------------------------------------------------------------------

fn offers_for(file: &Path, parameters: &Value, known: &Shared) -> Value {
    let known = known.lock().unwrap();
    let Some(text) = project::text_of(file, &known.open) else { return json!([]) };
    let cursor = Cursor {
        line: parameters["position"]["line"].as_u64().unwrap_or(0) as usize,
        column: parameters["position"]["character"].as_u64().unwrap_or(0) as usize,
    };
    let scan = project::scan_of(&sources_around(file), &known.open);
    json!(completions::offers_at(&cursor, &text, &scan))
}

// ---------------------------------------------------------------------------
// Answering
// ---------------------------------------------------------------------------

fn answer(request: &Value, result: Value) {
    let reply = json!({ "jsonrpc": "2.0", "id": request["id"], "result": result });
    wire::send(&mut std::io::stdout().lock(), &reply);
}

/* For a request this server has no answer to; the protocol asks that it be told so. */
fn refuse(request: &Value) {
    let reply = json!({
        "jsonrpc": "2.0",
        "id": request["id"],
        "error": { "code": -32601, "message": "rsw-lsp does not answer this request" },
    });
    wire::send(&mut std::io::stdout().lock(), &reply);
}

/* A line in the editor's log for this server. */
fn log(text: &str) {
    let note = json!({ "jsonrpc": "2.0", "method": "window/logMessage", "params": { "type": 2, "message": text } });
    wire::send(&mut std::io::stdout().lock(), &note);
}
