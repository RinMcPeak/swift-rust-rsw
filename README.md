# swift-rust-rsw

A test of building Swift and Rust as if they were one language: write both in
one `.rsw` file, then run one command.

    ./build run examples/weather

The tool is `build` and `scanner/`. Everything under `examples/` is a project
built with it, and yours can live anywhere:

    ./build FOLDER          regenerate glue if needed, compile both, link
    ./build run FOLDER      the same, then run the program
    ./build watch FOLDER    rebuild and rerun whenever a file under src/ changes
    ./build clean FOLDER    remove .build/ and generated/
    ./build rust FOLDER     regenerate glue and compile the Rust half only

`FOLDER` is the project: a folder with a `Cargo.toml` and a `src/` folder. Leave
it out to build the folder you are in. Add `--merged` to build, run or watch
for the build where the glue disappears.

Needs `swiftc` (Xcode or its command line tools), `cargo` and `python3`.
The first build also compiles the tool's own scanner, which takes a minute or
so and downloads its parsers from crates.io.

## A .rsw file

A line that is exactly `--- swift`, `--- rust` or `--- shared` starts a section.
Sections may alternate as often as you like; only blank lines and `//` comments
may come before the first one.

    --- shared
    struct Size {
        width: f64
        height: f64
    }

    --- swift
    // @interop
    enum Weather {
        case sunny
        case rainy
    }

    --- rust
    use crate::{Size, Weather};

    // @interop
    pub fn typical_celsius(weather: Weather) -> i32 {
        match weather {
            Weather::Sunny => 24,
            Weather::Rainy => 12,
        }
    }

Swift code elsewhere then calls `typicalCelsius(.rainy)` and uses `Size` directly.

Each `.rsw` file is split into one slice per language under `.build/slices/`.
A slice keeps its own language's lines on their original line numbers, so
compiler errors from both swiftc and cargo point at the right line of the
`.rsw` file. Plain `.swift` and `.rs` files under `src/` work alongside;
top-level Swift statements belong in `main.swift` or `main.rsw`.

## Layout

    build               the build tool
    scanner/            the part of the tool that reads your sources, in Rust
    lsp/                a language server: squiggles and completions for editors
    examples/           one small project per idea; see examples/README.md
    comparison/         timing the same calls through this tool, BoltFFI and UniFFI
    tree-sitter-rsw/    a grammar for .rsw files
    editors/zed/        syntax highlighting for the Zed editor
    tests/              every check there is, run with tests/run

A project keeps what the tool makes for it beside its own sources:

    Cargo.toml          the Rust half's manifest
    src/                .rsw files, and plain .swift and .rs files if you like
    generated/          the glue, rewritten when a signature changes
    .build/             slices, compiler output and the linked programs

## Editor support

`editors/zed/` is an extension for [Zed](https://zed.dev) that colours a `.rsw`
file: the Swift and Rust sections each by their own grammar, and the markers and
shared sections by the grammar in `tree-sitter-rsw/`. To use it, run
`zed: install dev extension` in Zed and choose the `editors/zed` folder. The
Swift sections need Zed's Swift extension installed as well.

## Tests

    tests/run

runs every check the repository has and lists what it could not run on the
machine it is on. Without Swift it still checks the scanner, the language
server, the grammar, the generated glue and the Rust half of every crossing;
with Swift it also builds and runs every example, plain and `--merged`, and
compares what each prints. `tests/README.md` describes each stage.

## What crosses, and what it costs

    shared struct      declared once in a shared section    no conversion, either direction
    Swift enum         // @interop                           one integer
    Swift protocol     // @interop, taken as &dyn Name       value is lent, nothing allocated;
                                                             Rust calls its Swift methods
    &str parameter     on a Rust // @interop function        Swift's own bytes are lent, no copy
    String             returned by Rust or by a protocol     one copy
                       method, or a Rust struct field
    &[T] parameter     on a Rust // @interop function        the Swift array's storage is lent, no copy
    Vec<T>             returned by Rust                      one copy into a Swift array
    Rust pub struct    // @interop, returned to Swift        converted field by field
    Rust object        // @interop object on a struct        Swift holds it as a class; one
                                                             call per method, nothing copied
    Box<dyn Protocol>  on a Rust // @interop function        the Swift value is boxed once and
                       or constructor                        kept until Rust drops it
    Result<T, E>       returned by Rust                      the Swift function throws; nothing
                                                             is allocated when it succeeds
    Rust async fn      // @interop                           an async function in Swift; two
                                                             small allocations per call. One
                                                             that returns a Result can be cancelled
    Rust pub fn        // @interop                           callable from Swift

Shared structs are handed over by address rather than by value. swiftc and
rustc describe a small struct argument to LLVM differently, which would stop the
merged build from inlining the call; an address looks the same from both sides.

The one copy for a String cannot be removed: a Swift String must own its storage,
and so must a Rust one. A Rust function that only reads text should take `&str`. Lists follow the
same rule, and hold scalars or shared structs.

## Objects and callbacks that outlive a call

A Rust struct marked `// @interop object` becomes a Swift class. The marked
functions in its `impl` block become the class's members: `new` becomes `init`,
any other function returning `Self` becomes a static function, and functions
taking `&self` become methods. The Rust object lives until the Swift class is
deallocated.

    --- swift
    // @interop
    protocol Listener {
        func changed(_ value: Int32)
    }

    --- rust
    // @interop object
    pub struct Counter {
        value: AtomicI64,
        listener: Box<dyn Listener>,
    }

    impl Counter {
        // @interop
        pub fn new(listener: Box<dyn Listener>) -> Self { ... }

        // @interop
        pub fn add(&self, amount: i64) -> i64 { ... }
    }

Swift then writes `let counter = Counter(tally)` and `counter.add(1)`.

`Box<dyn Listener>` is how Rust keeps a Swift value: it may store the box and
call it at any later time, from any thread, and the Swift value is released
when the box is dropped. `&dyn Listener` remains the cheaper form for a value
that is only needed during the call.

Methods take `&self`, never `&mut self`, because Swift may call an object from
any thread; state that changes sits behind a `Mutex` or an atomic. The build
fails if the object's type is not `Send + Sync`.

## Functions that can fail

A Rust function that returns `Result<T, E>` becomes a Swift function that
`throws`. The error type is a marked Swift enum that conforms to `Error`, or a
`String`, which Swift receives as a `RustError` carrying the message.

    --- swift
    // @interop
    enum MathError: Error {
        case divideByZero
    }

    --- rust
    // @interop
    pub fn checked_divide(a: i32, b: i32) -> Result<i32, MathError> { ... }

Swift then writes `try checkedDivide(21, b: 7)`.

## Functions that take time

A Rust `async fn` becomes a Swift `async` function, and one that returns a
`Result` becomes `async throws`. This works on plain functions and on an
object's methods.

    --- rust
    // @interop
    pub async fn square_slowly(value: i64, milliseconds: i64) -> i64 { ... }

Swift then writes `await squareSlowly(12, milliseconds: 300)`, or starts
several with `async let` and awaits them together, as `examples/later` does.

Swift drives the Rust future. Calling the function creates the future and runs
nothing. Swift then polls it: the poll runs the Rust code until it finishes or
has to wait. When it has to wait, the Swift task is suspended and holds no
thread, and whatever wakes the Rust future, from whichever thread, resumes the
task so that it polls again. Rust needs no async runtime of its own for this.
A future that relies on one, such as a tokio timer or socket, still has to be
given that runtime on the Rust side.

### Cancelling

An async function that returns a `Result` can be cancelled from Swift.

    --- rust
    // @interop
    pub async fn think_slowly(question: &str, milliseconds: i64) -> Result<String, String> { ... }

    --- swift
    let asking = Task { try await thinkSlowly("what is all this for?", milliseconds: 5_000) }
    asking.cancel()

Cancelling the Swift task drops the Rust future. That is how cancellation
works in Rust: whatever the future was waiting on, a timer, a request or a
channel, is let go of, and every value it held is dropped. The Swift call then
throws `CancellationError`. If the future had already finished when the
cancellation arrived, the call returns its result as usual.

Only a function that can fail can be cancelled, because a cancelled call ends
without the value it promised, and throwing is the one way a Swift function can
end like that. An async function with a plain return type runs to its end, as a
Swift function that never checks for cancellation does.

### What an async function may borrow

An async function outlives the call that starts it, which changes what it may
borrow:

- `&str` and `&[T]` parameters are copied once when the call starts.
- A protocol value is taken as `Box<dyn Name>`; `&dyn Name` is refused.
- A method keeps its object alive until the future finishes, even if Swift lets
  go of the object first.

## How the sources are read

The scanner in `scanner/` finds what is marked. It parses Rust with `syn`, the
parser Rust's own macros are written with, and Swift with tree-sitter, and it
reads every signature from the syntax tree. A marker that sits where nothing
can cross is reported with its file and line, as is anything the boundary
cannot carry yet:

    examples/weather/src/weather.rsw:17: `typical_celsius` has to be `pub` for the generated glue to call it

All such problems are listed together, so one build shows everything there is
to fix. `build` compiles the scanner when it is missing or its source has
changed.

## How a call crosses

    main.swift  measure(circle, unit: "metres")
    Glue.swift  lends the address of the value and the bytes of the string
    glue.h      the C declarations both compilers agree on
    glue.rs     presents them as `&dyn Shape` and `&str`, calls shapes::measure
    shapes      your function; shape.area() runs the Swift method
    glue.rs     ShapeReport -> its C-layout twin
    Glue.swift  the twin -> a Swift ShapeReport

The glue is C at the boundary because the C ABI is what both compilers speak
natively. It is generated when you build, never edited, and kept in `generated/`.

## Glue that disappears

    ./build run examples/shapes --merged

With `--merged`, swiftc and rustc both stop at LLVM bitcode, and rust-lld
(shipped inside the Rust toolchain) optimizes the two as one program, inlines
across the boundary and strips the shims that are no longer called. The build
names rust-lld by its full path, because a Swift toolchain may carry an older
lld of its own that cannot read the bitcode rustc writes. The result is in the
project's `.build/` folder, with `-merged` after its name. Every build ends
with a count of what is left:

    [ glue] left in the binary: 0 shim functions, 0 calls to them

swiftc marks its functions with a stack-probe setting that only Apple's LLVM
implements on arm64, and rust-lld aborts on it. The tool rewrites that setting
inside Swift's bitcode to the inline probes rustc itself uses, so Swift
functions keep probing the stack. If that rewrite is ever rejected, the build
says so and falls back to removing the probes.

An `async` Swift function is a coroutine until the optimizer splits it into
ordinary functions, and swiftc leaves that step to the linker. rust-lld cannot
do it for Swift, because LLVM changed how an unsplit coroutine is written down
after the version inside swiftc. So when the Swift bitcode contains async code,
the build has swiftc run its whole optimizer first, which splits the
coroutines, and has the clang beside swiftc add the summary the linker needs to
inline across modules. Rust is still inlined into Swift after that. A project
with no async code is built exactly as before.

The two inlining limits at the top of `build` decide how large a Rust function
may be and still be folded into its Swift caller.

## Limits of the prototype

- A section marker inside a multi-line string would be taken for a marker.
- Only an async function that returns a `Result` can be cancelled. Rust hears
  of a cancellation by having its future dropped; there is nothing to check
  for in the middle of a long computation.
- Protocol methods cannot be async or throw, so Rust cannot await Swift.
- A panic in Rust stops the program, in an async function as in any other.
- Shared structs hold scalars only, and their field names are used as written
  in both languages.
- Protocols: Rust may use the value only for the length of the call, and may
  call it from several threads in that time. Nothing checks that the Swift type
  tolerates this; one without mutable state does. Protocols with Self or
  associated-type requirements (Hashable, Equatable) cannot be mirrored this way.
- Swift starts every call; Rust reaches Swift only through protocol methods.
- Editors do not know `.rsw`, so there is no highlighting or completion yet.
