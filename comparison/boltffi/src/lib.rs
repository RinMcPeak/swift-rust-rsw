// The benchmark workload, as bridged by BoltFFI. The function bodies match the
// rsw and uniffi folders.

use boltffi::{data, error, export};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicI64, Ordering};
use std::task::{Context, Poll};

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

#[export]
pub trait Listener: Send + Sync {
    fn changed(&self, value: i32);
}

#[export]
pub struct Counter {
    value: AtomicI64,
    listener: Box<dyn Listener>,
}

#[export]
impl Counter {
    pub fn new(listener: Box<dyn Listener>) -> Self {
        Counter { value: AtomicI64::new(0), listener }
    }

    pub fn add(&self, amount: i64) -> i64 {
        self.value.fetch_add(amount, Ordering::Relaxed) + amount
    }

    pub fn notify(&self, times: i32) {
        (0..times).for_each(|index| self.listener.changed(index));
    }
}

#[error]
pub enum MathError {
    DivideByZero,
}

#[export]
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

#[export]
pub async fn add_later(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[export]
pub async fn add_once_woken(a: i32, b: i32) -> i32 {
    WokenOnce { woken: false }.await;
    a.wrapping_add(b)
}

#[export]
pub async fn checked_divide_later(a: i32, b: i32) -> Result<i32, MathError> {
    if b == 0 {
        return Err(MathError::DivideByZero);
    }
    Ok(a / b)
}
