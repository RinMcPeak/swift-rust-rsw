/*
 What gets underlined, and where each underline comes from.

 Two sources feed them. Problems with what is marked to cross are found by the
 scanner, on every keystroke. Problems only a compiler can find are read out of
 the build tool's output, each time a file is saved; see building.rs.
*/

use crate::places::columns_in;
use crate::project::{text_of, OpenFiles};
use interop_scan::model::Scan;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Severity {
    Error,
    Warning,
}

/* One underline. Lines and columns count from 1 here, as compilers print them; the editor is told from 0. */
#[derive(Clone, PartialEq, Debug)]
pub struct Squiggle {
    pub line: usize,
    /* None underlines the whole line; a compiler that names a column underlines from there to the line's end. */
    pub column: Option<usize>,
    pub severity: Severity,
    pub message: String,
}

pub type SquigglesByFile = HashMap<PathBuf, Vec<Squiggle>>;

/* The scanner's problems, grouped by the file they are in. */
pub fn from_scanning(scan: &Scan) -> SquigglesByFile {
    let mut by_file = SquigglesByFile::new();
    for problem in &scan.problems {
        by_file.entry(PathBuf::from(&problem.file)).or_default().push(Squiggle {
            line: problem.line,
            column: None,
            severity: Severity::Error,
            message: problem.message.clone(),
        });
    }
    by_file
}

/* The message that tells the editor what to underline in one file; an empty list clears it. */
pub fn publication_for(file: &Path, squiggles: &[&Squiggle], open: &OpenFiles) -> Value {
    let text = text_of(file, open).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let diagnostics: Vec<Value> = squiggles.iter().map(|squiggle| diagnostic_for(squiggle, &lines)).collect();
    json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": { "uri": crate::places::address_of(file), "diagnostics": diagnostics },
    })
}

fn diagnostic_for(squiggle: &Squiggle, lines: &[&str]) -> Value {
    let line_index = squiggle.line.saturating_sub(1);
    let written = lines.get(line_index).copied().unwrap_or("");
    let indentation = written.len() - written.trim_start().len();
    let starts = match squiggle.column {
        Some(column) => column.saturating_sub(1).min(written.len()),
        None => indentation,
    };
    /* A column past the end, or between the bytes of a character, falls back to the start of the text. */
    let start = written.get(..starts).map_or(columns_in(&written[..indentation]), columns_in);
    let end = columns_in(written.trim_end()).max(start + 1);
    json!({
        "range": {
            "start": { "line": line_index, "character": start },
            "end": { "line": line_index, "character": end },
        },
        "severity": if squiggle.severity == Severity::Error { 1 } else { 2 },
        "source": "rsw",
        "message": squiggle.message,
    })
}
