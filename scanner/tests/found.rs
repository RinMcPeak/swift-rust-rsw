/*
 What the scanner reports for source it accepts: the things that are easy to
 get subtly wrong, such as which spelling a type is reported in and which
 label a Swift caller writes.
*/

use interop_scan::model::Scan;

const COMBINED: &str = "\
--- shared
struct Point {
    x: f64
    y: f64
}
--- swift
// @interop
enum Weather: Int32, CaseIterable {
    case sunny, rainy
    case snowy
}

// @interop
protocol Guide {
    func step(from point: Point, _ count: Int32) -> Double
    func rest()
}

enum Private { case hidden }
--- rust
// @interop
pub struct Reading {
    pub label: String,
    pub value: f64,
}

// @interop object
pub struct Counter;

impl Counter {
    // @interop
    pub fn new() -> Self { Counter }

    // @interop
    pub async fn add(&self, amount: i64, name: &str) -> Result<i64, String> { Ok(amount) }

    pub fn unmarked(&self) {}
}

// @interop
pub fn walk(guide: &dyn Guide, points: &[Point]) -> Vec<Point> { Vec::new() }

pub fn unmarked() {}
";

fn scan_of(text: &str) -> Scan {
    let mut scan = Scan::default();
    interop_scan::read_combined("trip.rsw", text, &mut scan);
    interop_scan::finish(&mut scan);
    scan
}

#[test]
fn accepted_source_has_no_problems() {
    let problems: Vec<String> = scan_of(COMBINED).problems.into_iter().map(|problem| problem.message).collect();
    assert_eq!(problems, Vec::<String>::new());
}

#[test]
fn only_what_is_marked_is_found() {
    let scan = scan_of(COMBINED);
    assert_eq!(names(scan.enums.iter().map(|found| &found.name)), ["Weather"]);
    assert_eq!(names(scan.functions.iter().map(|found| &found.name)), ["walk"]);
    assert_eq!(names(scan.objects[0].methods.iter().map(|found| &found.name)), ["add"]);
    assert_eq!(names(scan.objects[0].constructors.iter().map(|found| &found.name)), ["new"]);
}

#[test]
fn enum_cases_are_found_whether_listed_on_one_line_or_several() {
    let scan = scan_of(COMBINED);
    assert_eq!(scan.enums[0].cases, ["sunny", "rainy", "snowy"]);
    assert_eq!(scan.enums[0].conformances, ["Int32", "CaseIterable"]);
}

#[test]
fn swift_types_are_reported_in_their_rust_spelling() {
    let scan = scan_of(COMBINED);
    let step = &scan.protocols[0].methods[0];
    assert_eq!(step.returns, "f64");
    assert_eq!(step.parameters[1].type_name, "i32");
    assert_eq!(scan.protocols[0].methods[1].returns, "()");
}

#[test]
fn a_protocol_parameter_keeps_the_label_a_swift_caller_writes() {
    let scan = scan_of(COMBINED);
    let parameters = &scan.protocols[0].methods[0].parameters;
    assert_eq!((parameters[0].label.as_deref(), parameters[0].name.as_str()), (Some("from"), "point"));
    assert_eq!((parameters[1].label.as_deref(), parameters[1].name.as_str()), (None, "count"));
}

#[test]
fn rust_types_are_reported_as_written() {
    let scan = scan_of(COMBINED);
    let walk = &scan.functions[0];
    assert_eq!(walk.parameters[0].type_name, "&dyn Guide");
    assert_eq!(walk.parameters[1].type_name, "&[Point]");
    assert_eq!(walk.returns, "Vec<Point>");

    let add = &scan.objects[0].methods[0];
    assert!(add.is_async && !walk.is_async);
    assert_eq!(add.returns, "Result<i64, String>");
    assert_eq!(names(add.parameters.iter().map(|parameter| &parameter.name)), ["amount", "name"]);
}

#[test]
fn rust_declarations_belong_to_the_module_named_after_their_file() {
    let scan = scan_of(COMBINED);
    assert_eq!(scan.functions[0].module, "trip");
    assert_eq!(scan.structs[0].module, "trip");
    assert_eq!(scan.objects[0].module, "trip");
}

#[test]
fn problems_come_out_in_reading_order_whichever_language_found_them() {
    let scan = scan_of("--- rust\n// @interop\nfn private() {}\n--- shared\nstruct Empty {}\n--- swift\nlet x = 1 // @interop\n");
    let lines: Vec<usize> = scan.problems.iter().map(|problem| problem.line).collect();
    assert_eq!(lines, [2, 5, 7]);
}

fn names<'a>(found: impl Iterator<Item = &'a String>) -> Vec<&'a str> {
    found.map(String::as_str).collect()
}
