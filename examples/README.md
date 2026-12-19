# Examples

Each folder is a complete small project: a `Cargo.toml`, a `src/main.swift`
entry point, and the sources that show one idea. Build and run one from the
top of the repository:

    ./build run examples/weather
    ./build run examples/weather --merged

    weather/                a Swift enum, and the Rust functions that take it
    shapes/                 a shared struct, a Swift protocol, a Rust struct
    descent/                Swift's compiler-made gradient driving Rust's parallel search
    descent-dual-numbers/   the same search, built with Xcode's toolchain alone
    workspace/              questions about a node graph: Apple's language model plus a Rust graph crate
    later/                  slow work in Rust that Swift awaits, and gives up on
    plain-files/            no .rsw file: separate .swift and .rs sources, marked the same way

To run them all, one after the other:

    for example in examples/*/; do ./build run "$example"; done

## weather

The smallest one, and the place to start.

    sunny: 24°C. Rust says: wear sunglasses (Sunny received from Swift)
    rainy: 12°C. Rust says: bring an umbrella (Rainy received from Swift)
    snowy: -6°C. Rust says: find your warmest boots (Snowy received from Swift)

## shapes

Every way data crosses, in one file: a struct declared once for both languages,
a Swift value that Rust calls through a protocol, and a Rust struct that Swift
reads.

    Rust measured a circle covering 3.14 square metres. Large: false
    Rust measured a rectangle covering 12.00 square metres. Large: true
    Shared Size from Rust: 4.0 x 4.0, doubled: 8.0 x 8.0

## descent

Finds the lowest point of `x⁴ − 3x² + x`, a curve with two dips. Swift marks
the function `@differentiable`, so the compiler itself produces its exact
derivative. Rust runs eight gradient descents at once on scoped threads, each
asking Swift for the height and slope where it stands, and keeps the deepest
result.

    Lowest point, Swift's gradient and Rust's threads: x = -1.3008, height = -3.5139

This needs the `_Differentiation` module, which a toolchain from swift.org
includes and Xcode's own does not. macOS does not carry the module's runtime
library either, so after linking the build points the program at the
toolchain's copy. The program then runs as it is, with no `DYLD_LIBRARY_PATH`
to set; build again after switching Swift toolchains.

## descent-dual-numbers

The same example without that requirement. The function is written once,
generically, and run on dual numbers, which carry a slope along with every
value. It should find the same point, and it builds with Xcode's toolchain
alone.

## workspace

The one where each language brings something the other cannot practically get.

A small workspace is held as two structures: a tree of clusters that says where
each node lives, and a directed graph of wires that says what feeds what. You
ask about it in plain English.

- Swift runs each question through Apple's on-device language model, which
  reduces every word to its base form: "payments" becomes "payment", "built"
  becomes "build". The model ships with macOS and is reachable only through
  Apple's frameworks.
- Rust recognises the question and answers it with the `petgraph` crate:
  what a change reaches, what a node depends on, the shortest route between
  two nodes, and a valid build order. That half is ordinary portable Rust; it
  also builds and runs on Linux.

The printed "Swift heard" lines come from Apple's model, so their exact wording
can differ between macOS versions. The last question only works because of it:
without the model, "built" never becomes "build" and Rust cannot tell what is
being asked. The model is not always right. It hears "broke" in the first
question as "brake", so the Rust half accepts that spelling as well.

    Q: What broke after the login changed?
       Rust answers: a change to login reaches cart, checkout, payment, receipt, profile, menu
    Q: Which nodes come before payments?
       Rust answers: payment depends on catalog, login, cart, checkout
    Q: Where does the cart live?
       Rust answers: App > Store > Purchase > cart
    Q: How do I get from the catalog to receipts?
       Rust answers: catalog -> cart -> checkout -> payment -> receipt
    Q: In what order should everything be built?
       Rust answers: catalog, login, cart, checkout, payment, receipt, profile, menu

The first build downloads `petgraph` from crates.io.

## later

Two async Rust functions. Swift asks the first two questions at once and stays
free while both are worked on, then gives up on a third: cancelling the Swift
task drops the Rust future, and the call throws `CancellationError`.

    Swift asked Rust two slow questions and is free while they run.
    Rust answered [144, 400] after 503 ms, the time of the slower question alone.
    Swift gave up on a five-second question after 104 ms. Questions Rust dropped: 1

The numbers of milliseconds vary a little from run to run. The first build
downloads `futures-channel` from crates.io.

## plain-files

The weather and shapes boundaries as they were first written, before `.rsw`
files existed: ordinary `.swift` and `.rs` sources side by side. A `.rsw` file
is a convenience, not a requirement; `// @interop` marks what crosses either way.

    sunny: 24°C. Rust says: wear sunglasses (Sunny received from Swift)
    rainy: 12°C. Rust says: bring an umbrella (Rainy received from Swift)
    snowy: -6°C. Rust says: find your warmest boots (Snowy received from Swift)
    Rust measured a circle covering 3.14 square units. Large: false
    Rust measured a rectangle covering 12.00 square units. Large: true
