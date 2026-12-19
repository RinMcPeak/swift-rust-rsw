// @interop
protocol Factory {
    static func make() -> Int32
}

let x = 1 // @interop

// @interop
indirect enum Tree<Leaf> {
    case leaf(Leaf)
}

struct Outer {
    // @interop
    enum Inner { case a }
}
