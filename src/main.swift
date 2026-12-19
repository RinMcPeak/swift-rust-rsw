/*
 Entry point of the linked program, as a plain Swift file.

 Everything it uses is declared in the .rsw files beside it: the Swift half of
 each is visible here directly, the Rust half arrives through the generated glue.
*/

for weather in Weather.allCases {
    let celsius = typicalCelsius(weather)
    let advice = adviceFor(weather)
    print("\(weather): \(celsius)°C. Rust says: \(advice)")
}

let shapes: [any Shape] = [Circle(radius: 1), Rectangle(width: 3, height: 4)]

for shape in shapes {
    let report = measure(shape, unit: "metres")
    print("Rust measured \(report.summary). Large: \(report.isLarge)")
}

let square = squareMatching(Rectangle(width: 2, height: 8))
let larger = doubled(square)
print("Shared Size from Rust: \(square.width) x \(square.height), doubled: \(larger.width) x \(larger.height)")

let lowest = lowestPoint(Landscape(), from: -2, to: 2, starts: 8)
print("Lowest point, Swift's gradient and Rust's threads: \(describe(lowest))")

askEveryWorkspaceQuestion()

await askRustTwoSlowQuestions()
await giveUpOnASlowQuestion()
