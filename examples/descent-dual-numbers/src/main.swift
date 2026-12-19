/*
 Entry point of the example. Rust searches for the lowest point of a curve that
 Swift describes, asking Swift for the height and slope wherever it stands.
*/

let lowest = lowestPoint(Landscape(), from: -2, to: 2, starts: 8)
print("Lowest point, Swift's dual numbers and Rust's threads: \(describe(lowest))")
