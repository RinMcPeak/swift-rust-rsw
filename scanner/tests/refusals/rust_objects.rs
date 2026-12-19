pub struct Plain;

impl Plain {
    // @interop
    pub fn method(&self) {}
}

// @interop object
pub struct Thing;

impl Thing {
    // @interop
    pub fn change(&mut self) {}

    // @interop
    pub fn neither(count: i32) -> i32 { count }

    // @interop
    pub fn try_new() -> Result<Self, String> { todo!() }

    // @interop
    pub async fn make() -> Self { Thing }
}

impl Default for Thing {
    // @interop
    fn default() -> Self { Thing }
}
