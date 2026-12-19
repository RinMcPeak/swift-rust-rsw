/*
 Entry point of the example. A Swift value goes to Rust behind a protocol, a
 Rust struct comes back, and a shared struct crosses in both directions.
*/

let shapes: [any Shape] = [Circle(radius: 1), Rectangle(width: 3, height: 4)]

for shape in shapes {
    let report = measure(shape, unit: "metres")
    print("Rust measured \(report.summary). Large: \(report.isLarge)")
}

let square = squareMatching(Rectangle(width: 2, height: 8))
let larger = doubled(square)
print("Shared Size from Rust: \(square.width) x \(square.height), doubled: \(larger.width) x \(larger.height)")
