/*
 Reading source files for everything marked to cross between Swift and Rust.

 Two programs are built on this: interop-scan, which the build tool runs, and
 the language server, which reads the same sources as they are being typed.
*/

pub mod marker;
pub mod model;
pub mod rust_side;
pub mod sections;
pub mod shared_side;
pub mod swift_side;

use model::{Origin, Scan};
use sections::Language;
use std::path::Path;

/* Reads one file that is wholly in one language. */
pub fn read(language: Language, file: &str, text: &str, scan: &mut Scan) {
    match language {
        Language::Swift => swift_side::scan(file, text, scan),
        Language::Rust => rust_side::scan(file, &module_named_by(file), text, scan),
        Language::Shared => shared_side::scan(file, text, scan),
    }
}

/*
 Reads a .rsw file. Each language sees its own lines on their own line
 numbers, so whatever is found is reported against the .rsw file itself.
*/
pub fn read_combined(file: &str, text: &str, scan: &mut Scan) {
    let sections = sections::of(text);
    for line in &sections.code_before_the_first_marker {
        scan.report(
            file,
            *line,
            "code before the first section marker. Start a section with a line that says `--- swift`, `--- rust` or `--- shared`.",
        );
    }
    for language in [Language::Shared, Language::Swift, Language::Rust] {
        if sections.has(language) {
            read(language, file, &sections.slice_in(language), scan);
        }
    }
}

/* Call once every file has been read: checks that span files, and problems put in reading order. */
pub fn finish(scan: &mut Scan) {
    report_names_declared_twice(scan);
    scan.problems.sort_by(|one, other| (&one.file, one.line).cmp(&(&other.file, other.line)));
}

/* A Rust file is a module of the generated crate, named after the file. */
fn module_named_by(file: &str) -> String {
    Path::new(file).file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default()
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
