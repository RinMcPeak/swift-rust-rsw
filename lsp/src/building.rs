/*
 Compiler errors, by way of the build tool.

 Only swiftc and rustc can say whether the code in a section is right, and the
 build tool already runs both and already names the .rsw file and line in what
 they print. So the server builds the project whenever a file is saved and
 reads the tool's output for anything that has a place in a file.

 Three kinds of line are understood:

     [error] src/weather.rsw:17: `typical_celsius` has to be `pub` ...      the tool itself
     error[E0308]: mismatched types                                          rustc, by way of cargo,
       --> src/weather.rsw:20:27                                             over two lines
     /path/to/src/later.rsw:14:23: error: cannot find 'x' in scope           swiftc

 The tool also reports some errors without a line, such as a type that cannot
 cross: `later.rs, fn borrow_later: ...`. Those are kept as they are, for the
 server to place by looking for the declaration they name.
*/

use crate::squiggles::{Severity, Squiggle, SquigglesByFile};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::process::Command;

/* The build tool this server was compiled beside, unless RSW_BUILD_TOOL names another. */
pub fn build_tool() -> PathBuf {
    match std::env::var_os("RSW_BUILD_TOOL") {
        Some(named) => PathBuf::from(named),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("build"),
    }
}

/* What one build complained about. */
#[derive(Default)]
pub struct Complaints {
    pub placed: SquigglesByFile,
    /* Errors from the tool that name no file and line. */
    pub unplaced: Vec<String>,
}

/* Builds the project and returns what the build complained about, or why the build could not be run at all. */
pub fn complaints_from_building(project: &Path) -> Result<Complaints, String> {
    let tool = build_tool();
    let finished = Command::new(&tool)
        .arg(project)
        .current_dir(project)
        .output()
        .map_err(|error| format!("the build tool at {} could not be run: {error}", tool.display()))?;
    let printed = String::from_utf8_lossy(&finished.stdout) + "\n" + String::from_utf8_lossy(&finished.stderr);
    Ok(complaints_in(&printed, project))
}

/* Reads everything a build printed. Paths that are not absolute are taken from the project folder, where the build ran. */
pub fn complaints_in(printed: &str, project: &Path) -> Complaints {
    let printed = without_colour(printed);
    let lines: Vec<&str> = printed.lines().collect();
    let mut found = Complaints::default();

    for (index, line) in lines.iter().enumerate() {
        let located = from_the_tool(line)
            .or_else(|| from_swiftc(line))
            .or_else(|| from_rustc(line, &lines[index + 1..]));
        if let Some((file, squiggle)) = located {
            found.placed.entry(tidy(&project.join(file))).or_default().push(squiggle);
        } else if let Some(message) = from_the_tool_without_a_place(line) {
            found.unplaced.push(message);
        }
    }
    found
}

type Located = (PathBuf, Squiggle);

/* The tool's own errors: one after `[error]`, and any further ones indented beneath it. */
fn from_the_tool(line: &str) -> Option<Located> {
    let pattern = Regex::new(r"^(?:\[error\] |\s{8})(.+?):(\d+): (.+)$").unwrap();
    let parts = pattern.captures(line)?;
    let squiggle = Squiggle { line: parts[2].parse().ok()?, column: None, severity: Severity::Error, message: parts[3].to_string() };
    Some((PathBuf::from(&parts[1]), squiggle))
}

/*
 An error from the tool with no line number. One that only points back at a
 compiler's output adds nothing, since that output is read as well.
*/
fn from_the_tool_without_a_place(line: &str) -> Option<String> {
    let message = line.strip_prefix("[error] ")?;
    let points_at_other_output = message.ends_with("output above.");
    (!points_at_other_output).then(|| message.to_string())
}

fn from_swiftc(line: &str) -> Option<Located> {
    let pattern = Regex::new(r"^(/.+?):(\d+):(\d+): (error|warning): (.+)$").unwrap();
    let parts = pattern.captures(line)?;
    let squiggle = Squiggle {
        line: parts[2].parse().ok()?,
        column: parts[3].parse().ok(),
        severity: severity_named(&parts[4]),
        message: parts[5].to_string(),
    };
    Some((PathBuf::from(&parts[1]), squiggle))
}

/* rustc gives the message on one line and the place on the next line that starts with an arrow. */
fn from_rustc(line: &str, following: &[&str]) -> Option<Located> {
    let headline = Regex::new(r"^(error|warning)(?:\[\w+\])?: (.+)$").unwrap();
    let arrow = Regex::new(r"^\s*--> (.+?):(\d+):(\d+)$").unwrap();
    let parts = headline.captures(line)?;
    let place = following.iter().take_while(|next| !next.trim().is_empty()).find_map(|next| arrow.captures(next))?;
    let squiggle = Squiggle {
        line: place[2].parse().ok()?,
        column: place[3].parse().ok(),
        severity: severity_named(&parts[1]),
        message: parts[2].to_string(),
    };
    Some((PathBuf::from(&place[1]), squiggle))
}

fn severity_named(word: &str) -> Severity {
    if word == "error" { Severity::Error } else { Severity::Warning }
}

fn without_colour(printed: &str) -> String {
    Regex::new("\x1b\\[[0-9;]*m").unwrap().replace_all(printed, "").into_owned()
}

/* cargo names a plain Rust file by way of the generated folder, as in generated/../src/shapes.rs. */
fn tidy(path: &Path) -> PathBuf {
    let mut tidied = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                tidied.pop();
            }
            std::path::Component::CurDir => {}
            other => tidied.push(other),
        }
    }
    tidied
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: &str = "/work/weather";

    fn found_in(printed: &str) -> Vec<(String, usize, Option<usize>, Severity, String)> {
        let mut found: Vec<_> = complaints_in(printed, Path::new(PROJECT))
            .placed
            .into_iter()
            .flat_map(|(file, squiggles)| {
                squiggles.into_iter().map(move |s| (file.to_string_lossy().into_owned(), s.line, s.column, s.severity, s.message))
            })
            .collect();
        found.sort_by(|one, other| (&one.0, one.1).cmp(&(&other.0, other.1)));
        found
    }

    #[test]
    fn reads_the_tools_own_errors_including_those_listed_beneath_the_first() {
        let printed = "[ glue] signatures changed\n\
                       [error] src/weather.rsw:17: `typical_celsius` has to be `pub` for the generated glue to call it\n        \
                       src/weather.rsw:26: `advice_for` is generic; a function that crosses needs concrete types\n";
        let found = found_in(printed);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].0.as_str(), found[0].1, found[0].2), ("/work/weather/src/weather.rsw", 17, None));
        assert_eq!(found[1].1, 26);
        assert!(found[1].4.starts_with("`advice_for` is generic"));
    }

    #[test]
    fn reads_rustc_errors_and_warnings_with_their_columns() {
        let printed = "error[E0308]: mismatched types\n  --> src/weather.rsw:20:27\n   |\n18 | pub fn typical_celsius(weather: Weather) -> i32 {\n\n\
                       warning: unused variable: `unused`\n  --> src/weather.rsw:28:9\n   |\n\n\
                       error: could not compile `weather-example` (lib) due to 1 previous error; 1 warning emitted\n\
                       [error] cargo failed; see its output above.\n";
        let found = found_in(printed);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].1, found[0].2, found[0].3), (20, Some(27), Severity::Error));
        assert_eq!(found[0].4, "mismatched types");
        assert_eq!((found[1].1, found[1].2, found[1].3), (28, Some(9), Severity::Warning));
    }

    #[test]
    fn reads_swiftc_errors_and_leaves_its_notes_out() {
        let printed = "/work/weather/src/later.rsw:14:23: error: cannot find 'squareSlowl' in scope\n\
                       \x20   async let first = squareSlowl(12, milliseconds: 300)\n\
                       /work/weather/src/later.rsw:15:9: note: did you mean 'squareSlowly'?\n\
                       /work/weather/src/main.swift:3:1: warning: result of call is unused\n";
        let found = found_in(printed);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].0.as_str(), found[0].1, found[0].2), ("/work/weather/src/later.rsw", 14, Some(23)));
        assert_eq!(found[1].3, Severity::Warning);
    }

    #[test]
    fn names_a_plain_rust_file_by_its_real_path() {
        let printed = "error[E0425]: cannot find value `x` in this scope\n  --> generated/../src/shapes/shapes.rs:9:5\n";
        assert_eq!(found_in(printed)[0].0, "/work/weather/src/shapes/shapes.rs");
    }

    #[test]
    fn keeps_errors_that_have_no_line_and_drops_those_that_point_at_a_compiler() {
        let printed = "[error] later.rs, fn borrow_later: an async function outlives the call that starts it\n\
                       [error] cargo failed; see its output above.\n\
                       [error] the merged link failed; see the linker's output above.\n";
        let complaints = complaints_in(printed, Path::new(PROJECT));
        assert_eq!(complaints.unplaced, vec!["later.rs, fn borrow_later: an async function outlives the call that starts it"]);
        assert!(complaints.placed.is_empty());
    }

    #[test]
    fn strips_colour_before_reading() {
        let printed = "\x1b[1m\x1b[31merror[E0308]\x1b[0m: mismatched types\n  \x1b[34m-->\x1b[0m src/weather.rsw:20:27\n";
        assert_eq!(found_in(printed).len(), 1);
    }
}
