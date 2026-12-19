/*
 Messages to and from the editor. Each is a JSON value behind a small header
 that gives its length in bytes, as the Language Server Protocol lays down.
*/

use serde_json::Value;
use std::io::{BufRead, Write};

/* The next message, or None once the editor has closed the stream. */
pub fn next_message(input: &mut impl BufRead) -> Option<Value> {
    let length = length_announced_by(input)?;
    let mut body = vec![0; length];
    input.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

fn length_announced_by(input: &mut impl BufRead) -> Option<usize> {
    let mut length = None;
    loop {
        let mut header = String::new();
        if input.read_line(&mut header).ok()? == 0 {
            return None;
        }
        if header.trim().is_empty() {
            return length;
        }
        if let Some(value) = header.to_ascii_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().ok();
        }
    }
}

pub fn send(output: &mut impl Write, message: &Value) {
    let body = message.to_string();
    let sent = write!(output, "Content-Length: {}\r\n\r\n{}", body.len(), body).and_then(|_| output.flush());
    if sent.is_err() {
        /* The editor has gone away; there is nobody left to serve. */
        std::process::exit(0);
    }
}
