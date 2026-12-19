/*
 What the server offers as you type: the things only this tool knows.

 The section markers and the `// @interop` marker are its own syntax. The
 names that cross the boundary are its own knowledge: in a Swift section, the
 Rust functions and types that Swift may use, spelled the way the glue spells
 them for Swift; in a Rust section, the Swift enums, protocols and shared
 structs that Rust may use. Neither language's own tools can know those
 without the generated glue.

 Everything else about Swift and Rust is left to their own language servers,
 which this server does not stand in for.
*/

use crate::places::before_column;
use interop_scan::model::{Function, Scan};
use interop_scan::sections::{self, Language, Line};
use serde_json::{json, Value};

/* The kinds the protocol numbers, for the icon an editor shows beside an offer. */
const FUNCTION: u8 = 3;
const CLASS: u8 = 7;
const INTERFACE: u8 = 8;
const ENUM: u8 = 13;
const KEYWORD: u8 = 14;
const ENUM_MEMBER: u8 = 20;
const STRUCT: u8 = 22;

const SHARED_TYPES: [&str; 4] = ["f64", "i32", "i64", "bool"];

/* The cursor: lines and columns counted from 0, columns the protocol's way. */
pub struct Cursor {
    pub line: usize,
    pub column: usize,
}

pub fn offers_at(cursor: &Cursor, text: &str, scan: &Scan) -> Vec<Value> {
    let written = text.lines().nth(cursor.line).unwrap_or("");
    let typed = before_column(written, cursor.column);
    let here = sections::of(text).kind_of_line(cursor.line);

    if typed.starts_with('-') && typed.len() <= "--- shared".len() {
        return section_markers(cursor, typed);
    }
    match here {
        Line::BeforeTheFirstMarker | Line::Marker(_) => Vec::new(),
        Line::In(Language::Shared) => for_a_shared_section(typed),
        Line::In(Language::Swift) => for_a_swift_section(cursor, typed, scan),
        Line::In(Language::Rust) => for_a_rust_section(cursor, typed, scan),
    }
}

// ---------------------------------------------------------------------------
// The tool's own syntax
// ---------------------------------------------------------------------------

fn section_markers(cursor: &Cursor, typed: &str) -> Vec<Value> {
    ["swift", "rust", "shared"]
        .iter()
        .map(|language| replacing(cursor, typed, &format!("--- {language}"), KEYWORD, "starts a section"))
        .collect()
}

/* Offered while a comment that could become the marker is being typed, such as `//` or `// @int`. */
fn interop_markers(cursor: &Cursor, typed: &str, marks_objects: bool) -> Vec<Value> {
    let comment = typed.trim_start();
    let could_become_the_marker = comment.starts_with("//") && "// @interop object".starts_with(&spaced(comment));
    if !could_become_the_marker {
        return Vec::new();
    }
    let mut offers = vec![replacing(cursor, comment, "// @interop", KEYWORD, "the declaration below crosses the boundary")];
    if marks_objects {
        offers.push(replacing(cursor, comment, "// @interop object", KEYWORD, "the struct below is an object Swift holds"));
    }
    offers
}

/* `//@int` and `// @int` are the same beginning. */
fn spaced(comment: &str) -> String {
    let after_slashes = comment.trim_start_matches('/').trim_start();
    format!("// {after_slashes}").trim_end().to_string()
}

fn for_a_shared_section(typed: &str) -> Vec<Value> {
    let naming_a_type = typed.rsplit_once(':').is_some_and(|(_, after)| after.trim().chars().all(char::is_alphanumeric));
    if naming_a_type {
        return SHARED_TYPES.iter().map(|name| offer(name, name, KEYWORD, "the same in Swift and Rust")).collect();
    }
    let starting_a_line = typed.trim().chars().all(char::is_alphabetic);
    if starting_a_line {
        return vec![snippet("struct", "struct ${1:Name} {\n    ${2:field}: ${3:f64}\n}", STRUCT, "plain data with one layout in both languages")];
    }
    Vec::new()
}

// ---------------------------------------------------------------------------
// Names that cross the boundary
// ---------------------------------------------------------------------------

fn for_a_swift_section(cursor: &Cursor, typed: &str, scan: &Scan) -> Vec<Value> {
    let mut offers = interop_markers(cursor, typed, false);
    if !offers.is_empty() || in_a_comment(typed) {
        return offers;
    }
    for function in &scan.functions {
        offers.push(snippet(
            &lower_camel(&function.name),
            &swift_call_of(function),
            FUNCTION,
            &format!("Rust, in {}: {}", function.module, rust_signature_of(function)),
        ));
    }
    for object in &scan.objects {
        offers.push(offer(&object.name, &object.name, CLASS, &format!("a Rust object, from {}", object.module)));
    }
    for declared in &scan.structs {
        offers.push(offer(&declared.name, &declared.name, STRUCT, &format!("a Rust struct, from {}", declared.module)));
    }
    for shared in &scan.shared {
        offers.push(offer(&shared.name, &shared.name, STRUCT, "a shared struct"));
    }
    offers
}

fn for_a_rust_section(cursor: &Cursor, typed: &str, scan: &Scan) -> Vec<Value> {
    let mut offers = interop_markers(cursor, typed, true);
    if !offers.is_empty() || in_a_comment(typed) {
        return offers;
    }
    if let Some(cases) = cases_of_the_enum_being_named(typed, scan) {
        return cases;
    }
    for declared in &scan.enums {
        offers.push(offer(&declared.name, &declared.name, ENUM, "a Swift enum, mirrored into Rust"));
    }
    for protocol in &scan.protocols {
        offers.push(offer(&protocol.name, &protocol.name, INTERFACE, "a Swift protocol, as a Rust trait"));
    }
    for shared in &scan.shared {
        offers.push(offer(&shared.name, &shared.name, STRUCT, "a shared struct"));
    }
    offers
}

/* After `Weather::`, the cases of the Swift enum, spelled as Rust variants. */
fn cases_of_the_enum_being_named(typed: &str, scan: &Scan) -> Option<Vec<Value>> {
    let (before, being_typed) = typed.rsplit_once("::")?;
    if !being_typed.chars().all(|character| character.is_alphanumeric() || character == '_') {
        return None;
    }
    let named = before.rsplit(|character: char| !(character.is_alphanumeric() || character == '_')).next()?;
    let declared = scan.enums.iter().find(|declared| declared.name == named)?;
    let detail = format!("a case of the Swift enum {named}");
    Some(declared.cases.iter().map(|case| offer(&upper_first(case), &upper_first(case), ENUM_MEMBER, &detail)).collect())
}

fn in_a_comment(typed: &str) -> bool {
    typed.contains("//")
}

/* The call as Swift writes it: the first argument has no label, the rest are labelled by name. */
fn swift_call_of(function: &Function) -> String {
    let arguments: Vec<String> = function
        .parameters
        .iter()
        .enumerate()
        .map(|(index, parameter)| {
            let name = lower_camel(&parameter.name);
            let placeholder = format!("${{{}:{}}}", index + 1, name);
            if index == 0 { placeholder } else { format!("{name}: {placeholder}") }
        })
        .collect();
    format!("{}({})", lower_camel(&function.name), arguments.join(", "))
}

fn rust_signature_of(function: &Function) -> String {
    let parameters: Vec<String> = function.parameters.iter().map(|p| format!("{}: {}", p.name, p.type_name)).collect();
    let returns = if function.returns == "()" { String::new() } else { format!(" -> {}", function.returns) };
    let waits = if function.is_async { "async " } else { "" };
    format!("{waits}fn {}({}){returns}", function.name, parameters.join(", "))
}

/* The glue's spelling of a Rust name in Swift: typical_celsius becomes typicalCelsius. */
fn lower_camel(snake_name: &str) -> String {
    let mut words = snake_name.split('_');
    let first = words.next().unwrap_or("").to_string();
    words.fold(first, |name, word| name + &upper_first(&word.to_lowercase()))
}

fn upper_first(word: &str) -> String {
    let mut letters = word.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

// ---------------------------------------------------------------------------
// Offers, in the protocol's form
// ---------------------------------------------------------------------------

fn offer(label: &str, inserted: &str, kind: u8, detail: &str) -> Value {
    json!({ "label": label, "kind": kind, "detail": detail, "insertText": inserted })
}

/* An offer with placeholders to tab through. */
fn snippet(label: &str, inserted: &str, kind: u8, detail: &str) -> Value {
    json!({ "label": label, "kind": kind, "detail": detail, "insertText": inserted, "insertTextFormat": 2 })
}

/* An offer that takes the place of what has been typed on the line so far, which an ordinary one would add to. */
fn replacing(cursor: &Cursor, typed_part: &str, with: &str, kind: u8, detail: &str) -> Value {
    let start = cursor.column - crate::places::columns_in(typed_part);
    json!({
        "label": with,
        "kind": kind,
        "detail": detail,
        "filterText": typed_part,
        "textEdit": {
            "range": {
                "start": { "line": cursor.line, "character": start },
                "end": { "line": cursor.line, "character": cursor.column },
            },
            "newText": with,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "\
// A weather example.

--- shared
struct Size {
    width: f64
}

--- swift
// @interop
enum Weather { case sunny, heavyRain }

--- rust
use crate::Weather;

// @interop
pub fn typical_celsius(weather: Weather, in_shade: bool) -> i32 { 24 }
";

    fn scan() -> Scan {
        let mut scan = Scan::default();
        interop_scan::read_combined("weather.rsw", FILE, &mut scan);
        interop_scan::finish(&mut scan);
        scan
    }

    /* What is offered once `typed` has been typed on a new line added after the given line, counted from 1. */
    fn labels_after_typing(typed: &str, after_line: usize) -> Vec<String> {
        let mut lines: Vec<&str> = FILE.lines().collect();
        lines.insert(after_line, typed);
        let text = lines.join("\n");
        let cursor = Cursor { line: after_line, column: typed.encode_utf16().count() };
        offers_at(&cursor, &text, &scan()).iter().map(|offer| offer["label"].as_str().unwrap().to_string()).collect()
    }

    #[test]
    fn offers_the_section_markers_at_the_start_of_a_line() {
        assert_eq!(labels_after_typing("--", 16), ["--- swift", "--- rust", "--- shared"]);
    }

    #[test]
    fn offers_rust_functions_to_swift_under_their_swift_names() {
        let labels = labels_after_typing("let x = ", 10);
        assert!(labels.contains(&"typicalCelsius".to_string()));
        assert!(labels.contains(&"Size".to_string()));
        assert!(!labels.contains(&"Weather".to_string()), "Swift declared it; Swift's own tools know it");
    }

    #[test]
    fn spells_the_swift_call_with_its_labels() {
        let scan = scan();
        assert_eq!(swift_call_of(&scan.functions[0]), "typicalCelsius(${1:weather}, inShade: ${2:inShade})");
        assert_eq!(rust_signature_of(&scan.functions[0]), "fn typical_celsius(weather: Weather, in_shade: bool) -> i32");
    }

    #[test]
    fn offers_swift_types_to_rust_and_an_enums_cases_after_its_name() {
        assert!(labels_after_typing("    let w: ", 16).contains(&"Weather".to_string()));
        assert_eq!(labels_after_typing("    let w = Weather::", 16), ["Sunny", "HeavyRain"]);
    }

    #[test]
    fn offers_the_interop_marker_where_it_can_be_used() {
        assert_eq!(labels_after_typing("// @", 16), ["// @interop", "// @interop object"]);
        assert_eq!(labels_after_typing("//", 10), ["// @interop"]);
        assert!(labels_after_typing("// a remark", 16).is_empty());
    }

    #[test]
    fn offers_types_and_a_struct_in_a_shared_section() {
        assert_eq!(labels_after_typing("    height: ", 5), SHARED_TYPES);
        assert_eq!(labels_after_typing("", 6), ["struct"]);
    }

    #[test]
    fn offers_nothing_before_the_first_marker() {
        assert!(labels_after_typing("let x", 1).is_empty());
    }
}
