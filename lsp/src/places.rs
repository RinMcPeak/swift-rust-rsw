/*
 Where things are: the address an editor uses for a file, the path it stands
 for, and columns counted the way the protocol counts them.
*/

use std::path::{Path, PathBuf};

/* The path behind a `file://` address, or None for anything that is not a file on this machine. */
pub fn path_behind(address: &str) -> Option<PathBuf> {
    let escaped = address.strip_prefix("file://")?;
    let mut bytes = Vec::new();
    let mut rest = escaped.bytes();
    while let Some(byte) = rest.next() {
        if byte == b'%' {
            let digits = [rest.next()?, rest.next()?];
            bytes.push(u8::from_str_radix(std::str::from_utf8(&digits).ok()?, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    Some(PathBuf::from(String::from_utf8(bytes).ok()?))
}

pub fn address_of(path: &Path) -> String {
    let mut address = String::from("file://");
    for byte in path.to_string_lossy().bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            address.push(byte as char);
        } else {
            address.push_str(&format!("%{byte:02X}"));
        }
    }
    address
}

/* The protocol counts a column in UTF-16 units, so a character outside the basic plane counts twice. */
pub fn columns_in(text: &str) -> usize {
    text.encode_utf16().count()
}

/* The part of a line that lies before a column counted the protocol's way. */
pub fn before_column(line: &str, column: usize) -> &str {
    let mut counted = 0;
    for (offset, character) in line.char_indices() {
        if counted >= column {
            return &line[..offset];
        }
        counted += character.len_utf16();
    }
    line
}
