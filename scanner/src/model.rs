/*
 What the scanner reports: everything that crosses the boundary, and every
 problem found while reading. Type names are spelled the Rust way throughout,
 whichever language they were written in, so `Double` arrives as `f64`.
*/

use serde::Serialize;

#[derive(Serialize, Default)]
pub struct Scan {
    pub shared: Vec<SharedStruct>,
    pub enums: Vec<Enum>,
    pub protocols: Vec<Protocol>,
    pub structs: Vec<Struct>,
    pub objects: Vec<Object>,
    pub functions: Vec<Function>,
    pub problems: Vec<Problem>,
}

/* Where something was declared: the file and the line. Kept out of the JSON. */
pub type Origin = (String, usize);

#[derive(Serialize)]
pub struct Field {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
}

#[derive(Serialize)]
pub struct SharedStruct {
    #[serde(skip)]
    pub declared_at: Origin,
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Serialize)]
pub struct Enum {
    #[serde(skip)]
    pub declared_at: Origin,
    pub name: String,
    pub cases: Vec<String>,
    pub conformances: Vec<String>,
}

#[derive(Serialize)]
pub struct Protocol {
    #[serde(skip)]
    pub declared_at: Origin,
    pub name: String,
    pub methods: Vec<Method>,
}

#[derive(Serialize)]
pub struct Method {
    pub name: String,
    pub parameters: Vec<MethodParameter>,
    pub returns: String,
}

/* The label is what a Swift caller writes; it is absent when Swift says `_`. */
#[derive(Serialize)]
pub struct MethodParameter {
    pub label: Option<String>,
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
}

#[derive(Serialize)]
pub struct Struct {
    #[serde(skip)]
    pub declared_at: Origin,
    pub module: String,
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Serialize)]
pub struct Object {
    #[serde(skip)]
    pub declared_at: Origin,
    pub module: String,
    pub name: String,
    pub constructors: Vec<Function>,
    pub methods: Vec<Function>,
}

#[derive(Serialize)]
pub struct Function {
    pub module: String,
    pub name: String,
    pub parameters: Vec<Field>,
    pub returns: String,
    pub is_async: bool,
}

#[derive(Serialize)]
pub struct Problem {
    pub file: String,
    pub line: usize,
    pub message: String,
}

impl Scan {
    pub fn report(&mut self, file: &str, line: usize, message: impl Into<String>) {
        self.problems.push(Problem { file: file.to_string(), line, message: message.into() });
    }
}

/* Swift's spelling of each scalar, and the Rust spelling it is reported as. */
const SWIFT_SCALARS: &[(&str, &str)] = &[
    ("Int32", "i32"),
    ("Int64", "i64"),
    ("Double", "f64"),
    ("Bool", "bool"),
    ("Void", "()"),
];

pub fn rust_spelling_of(swift_type: &str) -> String {
    SWIFT_SCALARS
        .iter()
        .find(|(swift, _)| *swift == swift_type)
        .map_or(swift_type, |(_, rust)| rust)
        .to_string()
}
