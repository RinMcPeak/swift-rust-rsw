/*
 The marker comment, shared by both languages.

 A line holding nothing but `// @interop` marks the declaration below it as
 crossing the boundary. `// @interop object` marks a Rust struct that Swift
 holds onto as an object.
*/

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Marker {
    Plain,
    Object,
}

pub enum MarkerLine {
    NotAMarker,
    Marker(Marker),
    Unknown(String),
}

/* Reads one whole comment, or one whole line, that might be a marker. */
pub fn marker_in(text: &str) -> MarkerLine {
    let Some(comment) = text.trim().strip_prefix("//") else {
        return MarkerLine::NotAMarker;
    };
    let Some(options) = comment.trim_start().strip_prefix("@interop") else {
        return MarkerLine::NotAMarker;
    };
    if options.starts_with(|next: char| next.is_alphanumeric() || next == '_') {
        return MarkerLine::NotAMarker;
    }
    match options.trim() {
        "" => MarkerLine::Marker(Marker::Plain),
        "object" => MarkerLine::Marker(Marker::Object),
        other => MarkerLine::Unknown(other.to_string()),
    }
}
