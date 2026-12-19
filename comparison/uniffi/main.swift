/* The benchmark calls, spelled the way UniFFI's generated Swift exposes them. */

final class Ramp: Sampler {
    func sample(index: Int32) -> Double {
        return Double(index) * 0.5
    }
}

let ramp = Ramp()

measure("add", calls: 20_000_000) { index in
    Int(add(a: Int32(truncatingIfNeeded: index), b: 7))
}

measure("struct", calls: 20_000_000) { index in
    let far = Point(x: Double(index), y: 4)
    return Int(distance(a: Point(x: 0, y: 0), b: far))
}

measure("text_in", calls: 5_000_000) { _ in
    Int(textLength(text: sentence))
}

measure("text_in_out", calls: 2_000_000) { _ in
    greet(name: "workspace").utf8.count
}

measure("callback", calls: 2_000, unitsPerCall: 1_000) { _ in
    Int(sumOf(count: 1_000, source: ramp))
}
