/*
 interop-scan: reads source files and reports, as JSON, everything marked to
 cross between Swift and Rust.

     interop-scan --swift A.swift --rust b.rs c.rs --shared d.shared

 Each switch says what language the files after it are in. The report always
 goes to standard output; problems in the sources are part of the report, and
 only a file that cannot be opened makes the program itself fail.
*/

mod marker;
mod model;
mod rust_side;
mod shared_side;
mod swift_side;

use model::{Origin, Scan};
use std::path::Path;
use std::process::ExitCode;

#[derive(Clone, Copy)]
enum Language {
    Swift,
    Rust,
    Shared,
}

fn main() -> ExitCode {
    let mut scan = Scan::default();
    let mut language = None;

    for argument in std::env::args().skip(1) {
        match argument.as_str() {
            "--swift" => language = Some(Language::Swift),
            "--rust" => language = Some(Language::Rust),
            "--shared" => language = Some(Language::Shared),
            file => match (language, std::fs::read_to_string(file)) {
                (Some(language), Ok(text)) => read(language, file, &text, &mut scan),
                (None, _) => return failure(format!("say what `{file}` is with --swift, --rust or --shared")),
                (_, Err(error)) => return failure(format!("{file} could not be read: {error}")),
            },
        }
    }

    report_names_declared_twice(&mut scan);
    scan.problems.sort_by(|one, other| (&one.file, one.line).cmp(&(&other.file, other.line)));
    println!("{}", serde_json::to_string_pretty(&scan).expect("the report is plain data"));
    ExitCode::SUCCESS
}

fn read(language: Language, file: &str, text: &str, scan: &mut Scan) {
    match language {
        Language::Swift => swift_side::scan(file, text, scan),
        Language::Rust => rust_side::scan(file, &module_named_by(file), text, scan),
        Language::Shared => shared_side::scan(file, text, scan),
    }
}

/* A Rust file is a module of the generated crate, named after the file. */
fn module_named_by(file: &str) -> String {
    Path::new(file).file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default()
}

fn failure(message: String) -> ExitCode {
    eprintln!("interop-scan: {message}");
    ExitCode::from(2)
}

/*
 Everything that crosses becomes a type of the same name in both languages, so
 one name can only be used once across all the files.
*/
fn report_names_declared_twice(scan: &mut Scan) {
    let mut declared: Vec<(String, Origin)> = Vec::new();
    declared.extend(scan.shared.iter().map(|shared| (shared.name.clone(), shared.declared_at.clone())));
    declared.extend(scan.enums.iter().map(|declared| (declared.name.clone(), declared.declared_at.clone())));
    declared.extend(scan.protocols.iter().map(|protocol| (protocol.name.clone(), protocol.declared_at.clone())));
    declared.extend(scan.structs.iter().map(|declared| (declared.name.clone(), declared.declared_at.clone())));
    declared.extend(scan.objects.iter().map(|object| (object.name.clone(), object.declared_at.clone())));

    declared.sort_by(|(_, one), (_, other)| one.cmp(other));
    for (index, (name, (file, line))) in declared.iter().enumerate() {
        if declared[..index].iter().any(|(earlier, _)| earlier == name) {
            scan.report(file, *line, format!("`{name}` is already declared to cross somewhere else; each name can be used once"));
        }
    }
}
