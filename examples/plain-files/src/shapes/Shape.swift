/*
 The protocol is owned by Swift. The @interop marker asks ./build to mirror it
 into Rust as a trait, so Rust can call name() and area() on any Swift value
 that conforms, without knowing which concrete type it was handed.
*/

// @interop
protocol Shape {
    func name() -> String
    func area() -> Double
}

struct Circle: Shape {
    let radius: Double

    func name() -> String {
        return "circle"
    }

    func area() -> Double {
        return Double.pi * radius * radius
    }
}

struct Rectangle: Shape {
    let width: Double
    let height: Double

    func name() -> String {
        return "rectangle"
    }

    func area() -> Double {
        return width * height
    }
}
