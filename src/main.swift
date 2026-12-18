/*
 Entry point of the linked program.

 Swift to Rust: the Weather enum and any value conforming to the Shape protocol.
 Rust to Swift: the ShapeReport struct, and every Rust function called below.
 The generated glue makes each of them look native on the side that uses it.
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
