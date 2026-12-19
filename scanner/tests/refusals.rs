/*
 Every file in tests/refusals holds source the scanner has to turn down. What
 it says about each one, and on which line, is compared with the .expected
 file beside it.

 To write the .expected files again after changing a message on purpose:

     UPDATE_EXPECTED=1 cargo test --test refusals
*/

use interop_scan::model::Scan;
use interop_scan::sections::Language;
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn each_refusal_is_reported_on_its_line_in_the_words_expected() {
    let rewriting = std::env::var_os("UPDATE_EXPECTED").is_some();
    let mut disagreements = Vec::new();

    for case in cases() {
        let reported = what_the_scanner_says_about(&case);
        let expected_file = case.with_extension("expected");
        if rewriting {
            fs::write(&expected_file, &reported).expect("the .expected file can be written");
            continue;
        }
        let expected = fs::read_to_string(&expected_file).unwrap_or_default();
        if reported != expected {
            disagreements.push(format!("{}\n--- expected\n{expected}--- reported\n{reported}", name_of(&case)));
        }
    }

    assert!(disagreements.is_empty(), "\n\n{}", disagreements.join("\n"));
}

#[test]
fn every_case_refuses_something() {
    for case in cases() {
        assert!(!what_the_scanner_says_about(&case).is_empty(), "{} is accepted whole", name_of(&case));
    }
}

/* One line for each problem, `line: message`, in the order the scanner reports them. */
fn what_the_scanner_says_about(case: &Path) -> String {
    let text = fs::read_to_string(case).expect("the case can be read");
    let file = name_of(case);
    let mut scan = Scan::default();

    match case.extension().and_then(|extension| extension.to_str()) {
        Some("rsw") => interop_scan::read_combined(&file, &text, &mut scan),
        Some("swift") => interop_scan::read(Language::Swift, &file, &text, &mut scan),
        Some("rs") => interop_scan::read(Language::Rust, &file, &text, &mut scan),
        _ => interop_scan::read(Language::Shared, &file, &text, &mut scan),
    }
    interop_scan::finish(&mut scan);

    scan.problems.iter().map(|problem| format!("{}: {}\n", problem.line, problem.message)).collect()
}

fn cases() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/refusals");
    let mut cases: Vec<PathBuf> = fs::read_dir(folder)
        .expect("tests/refusals can be listed")
        .map(|entry| entry.expect("its entries can be read").path())
        .filter(|path| path.extension().is_some_and(|extension| extension != "expected"))
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "tests/refusals holds no cases");
    cases
}

fn name_of(case: &Path) -> String {
    case.file_name().expect("a case is a file").to_string_lossy().into_owned()
}
