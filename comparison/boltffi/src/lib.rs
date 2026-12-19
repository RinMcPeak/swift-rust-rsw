// The benchmark workload, as bridged by BoltFFI. The function bodies match the
// rsw and uniffi folders.

use boltffi::{data, export};

boltffi::scaffolding!();

#[data]
#[derive(Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[export]
pub fn add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[export]
pub fn distance(a: Point, b: Point) -> f64 {
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
}

#[export]
pub fn text_length(text: &str) -> i32 {
    text.len() as i32
}

#[export]
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

#[export]
pub fn sum_of(count: i32, source: impl Fn(i32) -> f64) -> f64 {
    (0..count).map(|index| source(index)).sum()
}

#[export]
pub fn total_length(points: &[Point]) -> f64 {
    points.iter().map(|point| (point.x * point.x + point.y * point.y).sqrt()).sum()
}

#[export]
pub fn make_points(count: i32) -> Vec<Point> {
    (0..count).map(|index| Point { x: index as f64, y: 1.0 }).collect()
}
