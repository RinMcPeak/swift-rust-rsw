// @interop
pub const LIMIT: i32 = 3;

// @interop
pub enum Rusty { A }

// @interop objekt
pub struct Typo;

mod inner {
    // @interop
    pub fn nested() {}
}

pub fn body() {
    // @interop
    let x = 1;
}
