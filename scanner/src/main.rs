/*
 interop-scan: reads source files and reports, as JSON, everything marked to
 cross between Swift and Rust.

     interop-scan --swift A.swift --rust b.rs c.rs --shared d.shared

 Each switch says what language the files after it are in. The report always
 goes to standard output; problems in the sources are part of the report, and
 only a file that cannot be opened makes the program itself fail.
*/

use interop_scan::model::Scan;
use interop_scan::sections::Language;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut scan = Scan::default();
    let mut language = None;

    for argument in std::env::args().skip(1) {
        match argument.as_str() {
            "--swift" => language = Some(Language::Swift),
            "--rust" => language = Some(Language::Rust),
            "--shared" => language = Some(Language::Shared),
            file => match (language, std::fs::read_to_string(file)) {
                (Some(language), Ok(text)) => interop_scan::read(language, file, &text, &mut scan),
                (None, _) => return failure(format!("say what `{file}` is with --swift, --rust or --shared")),
                (_, Err(error)) => return failure(format!("{file} could not be read: {error}")),
            },
        }
    }

    interop_scan::finish(&mut scan);
    println!("{}", serde_json::to_string_pretty(&scan).expect("the report is plain data"));
    ExitCode::SUCCESS
}

fn failure(message: String) -> ExitCode {
    eprintln!("interop-scan: {message}");
    ExitCode::from(2)
}
