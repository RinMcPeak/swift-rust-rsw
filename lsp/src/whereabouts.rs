/*
 Placing an error that came without a line.

 The build tool reports a type that cannot cross by naming the declaration and
 nothing more:

     later.rs, fn borrow_later: an async function outlives the call ...
     protocol Shape, method area: ...
     shared struct Size: ...

 The server finds that declaration in the project's sources and underlines it
 there. An error that names nothing it can find goes on the first line of the
 first source, so that it is still seen.
*/

use crate::project::{sources_of, text_of, OpenFiles};
use crate::squiggles::{Severity, Squiggle};
use regex::Regex;
use std::path::{Path, PathBuf};

pub fn placed_by_what_it_names(message: &str, project: &Path, open: &OpenFiles) -> (PathBuf, Squiggle) {
    let sources = sources_of(project);
    let squiggle = |line| Squiggle { line, column: None, severity: Severity::Error, message: message.to_string() };

    if let Some(declaration) = declaration_named_by(message) {
        for file in &sources {
            let Some(text) = text_of(file, open) else { continue };
            if let Some(index) = text.lines().position(|line| declaration.is_match(line)) {
                return (file.clone(), squiggle(index + 1));
            }
        }
    }
    let somewhere_to_be_seen = sources.first().cloned().unwrap_or_else(|| project.join("Cargo.toml"));
    (somewhere_to_be_seen, squiggle(1))
}

/* A pattern for the line that declares what the message is about: `fn name`, `func name`, `struct Name`. */
fn declaration_named_by(message: &str) -> Option<Regex> {
    let named = Regex::new(r"^(?:\w+\.rs, )?(?:protocol \w+, )?(shared struct|struct|fn|method) (?:\w+::)?(\w+):").unwrap();
    let parts = named.captures(message)?;
    let keyword = match &parts[1] {
        "fn" => "fn",
        "method" => "func",
        _ => "struct",
    };
    Regex::new(&format!(r"\b{keyword}\s+{}\b", regex::escape(&parts[2]))).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pattern_for(message: &str) -> String {
        declaration_named_by(message).map(|pattern| pattern.as_str().to_string()).unwrap_or_default()
    }

    #[test]
    fn finds_what_each_kind_of_message_names() {
        assert_eq!(pattern_for("later.rs, fn borrow_later: an async function ..."), r"\bfn\s+borrow_later\b");
        assert_eq!(pattern_for("later.rs, fn Counter::add_slowly: `X` cannot cross"), r"\bfn\s+add_slowly\b");
        assert_eq!(pattern_for("shapes.rs, struct ShapeReport: `X` cannot cross"), r"\bstruct\s+ShapeReport\b");
        assert_eq!(pattern_for("protocol Shape, method area: `X` cannot cross"), r"\bfunc\s+area\b");
        assert_eq!(pattern_for("shared struct Size: `X` cannot cross"), r"\bstruct\s+Size\b");
        assert_eq!(pattern_for("`swiftc` was not found. Install it"), "");
    }
}
