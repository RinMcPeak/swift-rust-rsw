/*
 Rust receives any Swift value conforming to Shape, asks it questions through
 the mirrored trait, and answers with a struct that Rust owns and Swift reads.
*/

use crate::Shape;

const LARGE_FROM_AREA: f64 = 10.0;

// @interop
pub struct ShapeReport {
    pub summary: String,
    pub area: f64,
    pub is_large: bool,
}

// @interop
pub fn measure(shape: &dyn Shape) -> ShapeReport {
    let area = shape.area();
    ShapeReport {
        summary: format!("a {} covering {:.2} square units", shape.name(), area),
        area,
        is_large: area > LARGE_FROM_AREA,
    }
}
