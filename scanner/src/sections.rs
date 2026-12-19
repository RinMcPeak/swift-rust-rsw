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

#[cfg(test)]
mod tests {
    use super::*;

    const COMBINED: &str = "// about\n--- swift\nlet a = 1\n--- rust\nfn b() {}\n--- swift\nlet c = 2\n";

    #[test]
    fn a_slice_keeps_its_own_lines_where_they_were_and_blanks_the_rest() {
        let sections = of(COMBINED);
        assert_eq!(sections.slice_in(Language::Swift), "\n\nlet a = 1\n\n\n\nlet c = 2\n");
        assert_eq!(sections.slice_in(Language::Rust), "\n\n\n\nfn b() {}\n\n\n");
        assert_eq!(sections.slice_in(Language::Shared), "\n\n\n\n\n\n\n");
    }

    #[test]
    fn a_language_is_present_only_if_a_marker_names_it() {
        let sections = of(COMBINED);
        assert!(sections.has(Language::Swift) && sections.has(Language::Rust));
        assert!(!sections.has(Language::Shared));
    }

    #[test]
    fn a_marker_is_a_whole_line_starting_in_the_first_column() {
        assert_eq!(marker_on("--- swift"), Some(Language::Swift));
        assert_eq!(marker_on("---rust"), Some(Language::Rust));
        assert_eq!(marker_on("---   shared  "), Some(Language::Shared));
        assert_eq!(marker_on(" --- swift"), None);
        assert_eq!(marker_on("--- swift code"), None);
        assert_eq!(marker_on("--- python"), None);
        assert_eq!(marker_on("// --- swift"), None);
    }

    #[test]
    fn only_code_ahead_of_the_first_marker_is_out_of_place() {
        let sections = of("// fine\n\nlet stray = 1\n--- rust\nfn b() {}\n");
        assert_eq!(sections.code_before_the_first_marker, vec![3]);
        assert!(of(COMBINED).code_before_the_first_marker.is_empty());
    }

    #[test]
    fn a_line_past_the_end_belongs_to_the_last_section() {
        let sections = of("--- swift\nlet a = 1\n--- rust");
        assert_eq!(sections.kind_of_line(0), Line::Marker(Language::Swift));
        assert_eq!(sections.kind_of_line(1), Line::In(Language::Swift));
        assert_eq!(sections.kind_of_line(2), Line::Marker(Language::Rust));
        assert_eq!(sections.kind_of_line(3), Line::In(Language::Rust));
        assert_eq!(of("").kind_of_line(0), Line::BeforeTheFirstMarker);
    }
}
