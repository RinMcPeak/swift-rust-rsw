/*
 Entry point of the example. Nothing here is in a .rsw file: the Swift and Rust
 beside this file are ordinary sources, and // @interop marks what crosses.
*/

for weather in Weather.allCases {
    let celsius = typicalCelsius(weather)
    let advice = adviceFor(weather)
    print("\(weather): \(celsius)°C. Rust says: \(advice)")
}

let shapes: [any Shape] = [Circle(radius: 1), Rectangle(width: 3, height: 4)]

for shape in shapes {
    let report = measure(shape)
    print("Rust measured \(report.summary). Large: \(report.isLarge)")
}
