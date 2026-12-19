/* The benchmark calls, spelled the way the .rsw tool's glue exposes them. */

let ramp = Ramp()

measure("add", calls: 20_000_000) { index in
    Int(add(Int32(truncatingIfNeeded: index), b: 7))
}

measure("struct", calls: 20_000_000) { index in
    let far = Point(x: Double(index), y: 4)
    return Int(distance(Point(x: 0, y: 0), b: far))
}

measure("text_in", calls: 5_000_000) { _ in
    Int(textLength(sentence))
}

measure("text_in_out", calls: 2_000_000) { _ in
    greet("workspace").utf8.count
}

measure("callback", calls: 2_000, unitsPerCall: 1_000) { _ in
    Int(sumOf(ramp, count: 1_000))
}
