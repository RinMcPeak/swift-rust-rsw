// The benchmark workload, as bridged by UniFFI. The function bodies match the
// rsw and boltffi folders. UniFFI has no closure parameters, so the callback is
// a trait that Swift implements.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};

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

#[uniffi::export(with_foreign)]
pub trait Listener: Send + Sync {
    fn changed(&self, value: i32);
}

#[derive(uniffi::Object)]
pub struct Counter {
    value: AtomicI64,
    listener: Arc<dyn Listener>,
}

#[uniffi::export]
impl Counter {
    #[uniffi::constructor]
    pub fn new(listener: Arc<dyn Listener>) -> Arc<Self> {
        Arc::new(Counter { value: AtomicI64::new(0), listener })
    }

    pub fn add(&self, amount: i64) -> i64 {
        self.value.fetch_add(amount, Ordering::Relaxed) + amount
    }

    pub fn notify(&self, times: i32) {
        (0..times).for_each(|index| self.listener.changed(index));
    }
}

#[derive(Debug, uniffi::Error)]
pub enum MathError {
    DivideByZero,
}

impl std::fmt::Display for MathError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "division by zero")
    }
}

impl std::error::Error for MathError {}

#[uniffi::export]
pub fn checked_divide(a: i32, b: i32) -> Result<i32, MathError> {
    if b == 0 {
        return Err(MathError::DivideByZero);
    }
    Ok(a / b)
}

/* Not ready the first time it is polled: it asks to be woken, and is ready the second time. */
struct WokenOnce {
    woken: bool,
}

impl Future for WokenOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.woken {
            return Poll::Ready(());
        }
        self.woken = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

#[uniffi::export]
pub async fn add_later(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[uniffi::export]
pub async fn add_once_woken(a: i32, b: i32) -> i32 {
    WokenOnce { woken: false }.await;
    a.wrapping_add(b)
}

#[uniffi::export]
pub async fn checked_divide_later(a: i32, b: i32) -> Result<i32, MathError> {
    if b == 0 {
        return Err(MathError::DivideByZero);
    }
    Ok(a / b)
}
