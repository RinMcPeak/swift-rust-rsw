/*
 A project is a folder with a Cargo.toml and a src/ folder, which is what the
 build tool builds. The server reads a project's sources the way the tool
 does, except that a file open in the editor is read from the editor, so what
 is reported matches what is on screen and not what was last saved.
*/

use interop_scan::model::Scan;
use interop_scan::sections::Language;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub type OpenFiles = HashMap<PathBuf, String>;

/* The project a file belongs to: the nearest folder above it that is one. */
pub fn project_holding(file: &Path) -> Option<PathBuf> {
    file.ancestors()
        .skip(1)
        .find(|folder| folder.join("Cargo.toml").is_file() && folder.join("src").is_dir())
        .map(Path::to_path_buf)
}

/* Every source the build tool would read: .rsw files, and plain Swift and Rust beside them. */
pub fn sources_of(project: &Path) -> Vec<PathBuf> {
    let mut sources = Vec::new();
    let mut waiting = vec![project.join("src")];
    while let Some(folder) = waiting.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                waiting.push(path);
            } else if language_of(&path).is_some() || is_combined(&path) {
                sources.push(path);
            }
        }
    }
    sources.sort();
    sources
}

pub fn text_of(file: &Path, open: &OpenFiles) -> Option<String> {
    open.get(file).cloned().or_else(|| std::fs::read_to_string(file).ok())
}

/* Reads the given sources for everything marked to cross, and for every problem with how it is marked. */
pub fn scan_of(sources: &[PathBuf], open: &OpenFiles) -> Scan {
    let mut scan = Scan::default();
    for file in sources {
        let Some(text) = text_of(file, open) else { continue };
        let name = file.to_string_lossy();
        if is_combined(file) {
            interop_scan::read_combined(&name, &text, &mut scan);
        } else if let Some(language) = language_of(file) {
            interop_scan::read(language, &name, &text, &mut scan);
        }
    }
    interop_scan::finish(&mut scan);
    scan
}

pub fn is_combined(file: &Path) -> bool {
    file.extension().is_some_and(|extension| extension == "rsw")
}

fn language_of(file: &Path) -> Option<Language> {
    match file.extension()?.to_str()? {
        "swift" => Some(Language::Swift),
        "rs" => Some(Language::Rust),
        _ => None,
    }
}
