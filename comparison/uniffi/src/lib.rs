// The benchmark workload, as bridged by UniFFI. The function bodies match the
// rsw and boltffi folders. UniFFI has no closure parameters, so the callback is
// a trait that Swift implements.

use std::sync::Arc;

uniffi::setup_scaffolding!();

#[derive(uniffi::Record, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[uniffi::export(with_foreign)]
pub trait Sampler: Send + Sync {
    fn sample(&self, index: i32) -> f64;
}

#[uniffi::export]
pub fn add(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[uniffi::export]
pub fn distance(a: Point, b: Point) -> f64 {
    ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
}

#[uniffi::export]
pub fn text_length(text: &str) -> i32 {
    text.len() as i32
}

#[uniffi::export]
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

#[uniffi::export]
pub fn sum_of(count: i32, source: Arc<dyn Sampler>) -> f64 {
    (0..count).map(|index| source.sample(index)).sum()
}

#[uniffi::export]
pub fn total_length(points: Vec<Point>) -> f64 {
    points.iter().map(|point| (point.x * point.x + point.y * point.y).sqrt()).sum()
}

#[uniffi::export]
pub fn make_points(count: i32) -> Vec<Point> {
    (0..count).map(|index| Point { x: index as f64, y: 1.0 }).collect()
}
