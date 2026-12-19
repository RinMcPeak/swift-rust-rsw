/*
 Awaits everything waiting.rsw declares, and prints what comes back. The lines
 are compared with tests/expected/waiting.txt.
*/

/* Prints what a call that can throw gave back, what it threw, or that it was cancelled. */
func report<Value>(_ label: String, _ call: () async throws -> Value) async {
    do {
        let value = try await call()
        print("\(label): \(value)")
    } catch is CancellationError {
        print("\(label): cancelled")
    } catch {
        print("\(label): threw \(error)")
    }
}

func awaitCallsThatCannotFail() async {
    let sum = await addNow(2, b: 3)
    print("addNow: \(sum)")

    let afterYields = await addAfterYields(20, b: 22)
    print("addAfterYields: \(afterYields)")

    let doubled = await raced(21)
    print("raced: \(doubled)")

    let greeting = await greetLater("world")
    print("greetLater: \(greeting)")

    let length = await lengthLater([Point(x: 3, y: 4), Point(x: 6, y: 8)])
    print("lengthLater: \(length)")

    let points = await pointsLater(3)
    let listed = points.map { point in "\(point.x),\(point.y)" }.joined(separator: " ")
    print("pointsLater: \(listed)")

    let middle = await middleLater(Point(x: 0, y: 0), b: Point(x: 4, y: 10))
    print("middleLater: \(middle.x) \(middle.y)")

    let reading = await readingLater(2.5)
    print("readingLater: \(reading.label) \(reading.value)")

    let heard = Heard()
    await notifyLater(heard, times: 5)
    print("notifyLater: the listener heard \(heard.total)")

    let counter = Counter()
    let total = await counter.addLater(10, name: "abc")
    print("Counter.addLater: \(total)")
}

func awaitCallsThatCanFail() async {
    await report("divideLater") { try await divideLater(21, b: 7) }
    await report("divideLater") { try await divideLater(21, b: 0) }
    await report("checkedPointsLater") { try await checkedPointsLater(2).count }
    await report("checkedPointsLater") { try await checkedPointsLater(-1).count }
    await report("checkedReadingLater") { try await checkedReadingLater(1.5).label }
    await report("checkedReadingLater") { try await checkedReadingLater(-1).label }
    await report("slowNotify") { try await slowNotify(Heard(), milliseconds: 5) }

    let counter = Counter()
    await report("Counter.addSlowly") { try await counter.addSlowly(4, milliseconds: 5) }
}

/*
 Calls given five seconds are cancelled as soon as Rust has begun the guarded
 one, so it is certain to be interrupted part-way. Rust must have dropped it
 by the time the call throws.
*/
func cancelCallsThatAreWaiting() async {
    let dividing = Task { try await slowDivide(21, b: 7, milliseconds: 5_000) }
    let listing = Task { try await slowPoints(3, milliseconds: 5_000) }
    while guardedCallsBegun() < 1 {
        try? await Task.sleep(nanoseconds: 1_000_000)
    }
    dividing.cancel()
    listing.cancel()

    await report("slowDivide, cancelled") { try await dividing.value }
    await report("slowPoints, cancelled") { try await listing.value.count }
    print("abandoned: \(abandoned())")
    await report("slowDivide, left alone") { try await slowDivide(21, b: 7, milliseconds: 10) }
}

await awaitCallsThatCannotFail()
await awaitCallsThatCanFail()
await cancelCallsThatAreWaiting()
