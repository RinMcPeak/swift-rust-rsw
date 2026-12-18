# swift-rust-interop

A test of building Swift and Rust as if they were one language: write `.swift`
and `.rs` files side by side under `src/`, then run one command.

    ./build          regenerate glue if needed, compile both, link
    ./build run      the same, then run the program
    ./build watch    rebuild and rerun whenever a file under src/ changes
    ./build clean    remove .build/ and generated/

Needs `swiftc` (Xcode or its command line tools), `cargo` and `python3`.

## Glue that disappears

    ./build run --merged

The C shims are a compile-time contract. With `--merged`, swiftc and rustc both
stop at LLVM bitcode, and rust-lld (shipped inside the Rust toolchain) optimizes
the two as one program, inlines across the boundary and strips the shims that
are no longer called. The result is `.build/interop_demo-merged`.

Every build ends with a count of what is left of the glue in the binary:

    [ glue] left in the binary: 4 shim functions, 3 calls to them    plain
    [ glue] left in the binary: 0 shim functions, 0 calls to them    merged

What does not disappear is the work the contract implies: a String crossing the
boundary is still copied, and a protocol value is still boxed for the call.

swiftc marks its functions with a stack-probe attribute that only Apple's LLVM
implements on arm64, and rust-lld aborts on it. The tool renames that attribute
inside Swift's bitcode so it is ignored; Swift functions in the merged binary
therefore do not probe the stack before using a very large frame.

rust-lld's LLVM must be at least as new as the one inside swiftc, since it has
to read Swift's bitcode. The two inlining limits at the top of `build` decide
how large a Rust function may be and still be folded into its Swift caller.

## Layout

    build                     the build tool
    Cargo.toml                Rust essentials (static library)
    src/main.swift            Swift essentials (program entry point)
    src/weather/Weather.swift a Swift enum, marked // @interop
    src/weather/weather.rs    Rust functions that take that enum
    src/shapes/Shape.swift    a Swift protocol, marked // @interop, and two conforming types
    src/shapes/shapes.rs      a Rust struct and a Rust function that takes any Shape
    generated/                the glue, rewritten when a marked signature changes
    .build/                   compiler output and the linked program

## What can be marked // @interop

    Swift enum       mirrored into Rust as an enum
    Swift protocol   mirrored into Rust as a trait; Rust calls the Swift methods
    Rust pub struct  mirrored into Swift as a struct
    Rust pub fn      callable from Swift

## How a call crosses

    main.swift  measure(Circle(radius: 1))
    Glue.swift  boxes the Circle, pairs it with one C function per protocol method
    glue.h      the C declarations both compilers agree on
    glue.rs     wraps the pair as `&dyn Shape`, calls shapes::measure
    shapes.rs   your function; shape.area() runs the Swift method
    glue.rs     ShapeReport -> its C-layout twin
    Glue.swift  the twin -> a Swift ShapeReport

The glue is C at the boundary because the C ABI is what both compilers speak
natively; the generated Swift and Rust on either side keep that out of sight.

## Expected output

    sunny: 24°C. Rust says: wear sunglasses (Sunny received from Swift)
    rainy: 12°C. Rust says: bring an umbrella (Rainy received from Swift)
    snowy: -6°C. Rust says: find your warmest boots (Snowy received from Swift)
    Rust measured a circle covering 3.14 square units. Large: false
    Rust measured a rectangle covering 12.00 square units. Large: true

## Limits of the prototype

Signatures are read with regular expressions, not a real parser.

- Scalars: i32, i64, f64, bool. String as a return value or struct field.
- Enums: payload-free, declared in Swift.
- Protocols: declared in Swift, methods without parameters, taken by Rust
  functions as `&dyn Name` and usable only for the length of that call.
  Protocols with Self or associated-type requirements (Hashable, Equatable)
  cannot be mirrored this way.
- Structs: declared in Rust with pub fields, returned to Swift.
- Swift starts every call; Rust reaches Swift only through protocol methods.
