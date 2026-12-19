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

let thousandPoints = (0..<1_000).map { Point(x: Double($0), y: 1) }
let tenThousandPoints = (0..<10_000).map { Point(x: Double($0), y: 1) }

measure("list_in_1k", calls: 20_000, unitsPerCall: 1_000) { _ in
    Int(totalLength(points: thousandPoints))
}

measure("list_in_10k", calls: 2_000, unitsPerCall: 10_000) { _ in
    Int(totalLength(points: tenThousandPoints))
}

measure("list_out_1k", calls: 20_000, unitsPerCall: 1_000) { _ in
    makePoints(count: 1_000).count
}

measure("list_out_10k", calls: 2_000, unitsPerCall: 10_000) { _ in
    makePoints(count: 10_000).count
}

final class Tally: Listener, @unchecked Sendable {
    var total = 0

    func changed(value: Int32) {
        total &+= Int(value)
    }
}

let tally = Tally()
let counter = Counter(listener: tally)

measure("object_method", calls: 20_000_000) { _ in
    Int(counter.add(amount: 1))
}

measure("stored_callback", calls: 2_000, unitsPerCall: 1_000) { _ in
    counter.notify(times: 1_000)
    return tally.total
}

measure("may_fail_ok", calls: 20_000_000) { index in
    (try? Int(checkedDivide(a: Int32(truncatingIfNeeded: index), b: 7))) ?? -1
}

measure("may_fail_error", calls: 5_000_000) { index in
    do {
        return Int(try checkedDivide(a: Int32(truncatingIfNeeded: index), b: 0))
    } catch {
        return 1
    }
}

/*
 The awaited calls are measured from a function of their own, which belongs to
 no actor, so that no time goes to switching between Swift's executors.
*/
func measureAwaitedCalls() async {
    await measureAwaiting("async_ready", calls: 500_000) { index in
        Int(await addLater(a: Int32(truncatingIfNeeded: index), b: 7))
    }

    await measureAwaiting("async_woken", calls: 500_000) { index in
        Int(await addOnceWoken(a: Int32(truncatingIfNeeded: index), b: 7))
    }

    await measureAwaiting("async_may_fail", calls: 500_000) { index in
        Int((try? await checkedDivideLater(a: Int32(truncatingIfNeeded: index), b: 7)) ?? -1)
    }
}

await measureAwaitedCalls()
