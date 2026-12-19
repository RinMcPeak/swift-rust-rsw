/*
 Calls everything crossing.rsw declares, and prints what comes back. The lines
 are compared with tests/expected/crossing.txt.
*/

/* Prints what a call that can throw gave back, or what it threw. */
func report<Value>(_ label: String, _ call: () throws -> Value) {
    do {
        let value = try call()
        print("\(label): \(value)")
    } catch {
        print("\(label): threw \(error)")
    }
}

nothing()
print("add: \(add(2, b: 3))")
print("scaled: \(scaled(10, by: 2.5, negated: true))")
print("isEven: \(isEven(4)) \(isEven(7))")

let opposites = Direction.allCases.map { direction in "\(opposite(direction))" }.joined(separator: " ")
print("opposite: \(opposites)")

let origin = Point(x: 0, y: 0)
let corner = Point(x: 3, y: 4)
print("distance: \(distance(origin, b: corner))")

let middle = midpoint(origin, b: corner)
print("midpoint: \(middle.x) \(middle.y)")

print("textLength: \(textLength("héllo"))")
print("greet: \(greet("world", times: 2))")
print("sumOf: \(sumOf(Ramp(), count: 5))")

let journey = walk(Compass(), from: origin, steps: 4)
print("walk: \(journey.guide) to \(journey.end.x),\(journey.end.y) going \(journey.last), \(journey.steps) steps, arrived \(journey.arrived)")

print("totalLength: \(totalLength([corner, Point(x: 6, y: 8)]))")
print("largest: \(largest([1.5, 9.25, -3]))")

let made = makePoints(3).map { point in "\(point.x),\(point.y)" }.joined(separator: " ")
print("makePoints: \(made)")
print("squares: \(squares(5))")

report("checkedDivide") { try checkedDivide(21, b: 7) }
report("checkedDivide") { try checkedDivide(1, b: 0) }
report("checkedDivide") { try checkedDivide(Int32.min, b: -1) }
report("parsed") { try parsed(" 42 ") }
report("parsed") { try parsed("forty") }
report("requirePositive") { try requirePositive(1) }
report("requirePositive") { try requirePositive(0) }
report("pointsUpTo") { try pointsUpTo(2).count }
report("pointsUpTo") { try pointsUpTo(2000).count }
report("journeyOrReason") { try journeyOrReason(Compass(), steps: 1).steps }
report("journeyOrReason") { try journeyOrReason(Compass(), steps: -1).steps }

let tally = Tally()
let counter = Counter(tally)
print("Counter.add: \(counter.add(5)) \(counter.add(2))")
counter.notify(4)
print("Counter.notify: the listener heard \(tally.total)")
print("Counter.label: \(counter.label("count "))")
report("Counter.addBelow") { try counter.addBelow(1, limit: 10) }
report("Counter.addBelow") { try counter.addBelow(5, limit: 10) }

let later = Counter.startingAt(100, listener: Tally())
print("Counter.startingAt: \(later.add(1))")
