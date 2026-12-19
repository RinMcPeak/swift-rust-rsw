/*
 A .rsw file, divided the way the build tool divides it.

 A line that is exactly `--- swift`, `--- rust` or `--- shared` starts a
 section. Each language's slice keeps that language's lines on their original
 line numbers and leaves every other line blank, so a position in a slice is
 the same position in the .rsw file.
*/

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    Swift,
    Rust,
    Shared,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    BeforeTheFirstMarker,
    Marker(Language),
    In(Language),
}

pub struct Sections<'text> {
    lines: Vec<(&'text str, Line)>,
    /* Line numbers, from 1, of anything but a comment or a blank ahead of the first marker. */
    pub code_before_the_first_marker: Vec<usize>,
}

pub fn of(text: &str) -> Sections<'_> {
    let mut lines = Vec::new();
    let mut code_before_the_first_marker = Vec::new();
    let mut current = None;

    for (index, line) in text.lines().enumerate() {
        let kind = match (marker_on(line), current) {
            (Some(language), _) => {
                current = Some(language);
                Line::Marker(language)
            }
            (None, Some(language)) => Line::In(language),
            (None, None) => {
                if !is_comment_or_blank(line) {
                    code_before_the_first_marker.push(index + 1);
                }
                Line::BeforeTheFirstMarker
            }
        };
        lines.push((line, kind));
    }
    Sections { lines, code_before_the_first_marker }
}

impl Sections<'_> {
    pub fn has(&self, language: Language) -> bool {
        self.lines.iter().any(|(_, kind)| *kind == Line::Marker(language))
    }

    /* The whole file with only this language's lines left in. */
    pub fn slice_in(&self, language: Language) -> String {
        let kept: Vec<&str> =
            self.lines.iter().map(|(line, kind)| if *kind == Line::In(language) { *line } else { "" }).collect();
        kept.join("\n") + "\n"
    }

    /* What the line at this index, from 0, is; a line past the end counts as part of the last section. */
    pub fn kind_of_line(&self, index: usize) -> Line {
        match self.lines.get(index).or(self.lines.last()) {
            Some((_, Line::Marker(language))) if index >= self.lines.len() => Line::In(*language),
            Some((_, kind)) => *kind,
            None => Line::BeforeTheFirstMarker,
        }
    }
}

/* Which section a line starts, if it is a marker. */
pub fn marker_on(line: &str) -> Option<Language> {
    match line.strip_prefix("---")?.trim() {
        "swift" => Some(Language::Swift),
        "rust" => Some(Language::Rust),
        "shared" => Some(Language::Shared),
        _ => None,
    }
}

fn is_comment_or_blank(line: &str) -> bool {
    let written = line.trim();
    written.is_empty() || written.starts_with("//")
}
