# swift-rust-interop

A test of building Swift and Rust as if they were one language: write `.swift`
and `.rs` files side by side under `src/`, then run one command.

    ./build          regenerate glue if needed, compile both, link
    ./build run      the same, then run the program
    ./build watch    rebuild and rerun whenever a file under src/ changes
    ./build clean    remove .build/ and generated/

Needs `swiftc` (Xcode or its command line tools), `cargo` and `python3`.

## Layout

    build                     the build tool
    Cargo.toml                Rust essentials (static library)
    src/main.swift            Swift essentials (program entry point)
    src/weather/Weather.swift a Swift enum, marked // @interop
    src/weather/weather.rs    Rust functions that take that enum, marked // @interop
    generated/                the glue, rewritten when a marked signature changes
    .build/                   compiler output and the linked program

## How a call crosses

    main.swift  adviceFor(.rainy)
    Glue.swift  enum case -> Int32, calls interop_advice_for
    glue.h      the C declaration both compilers agree on
    glue.rs     Int32 -> Weather::Rainy, calls weather::advice_for
    weather.rs  your function

The glue is C at the boundary because the C ABI is what both compilers speak
natively; the generated Swift and Rust on either side keep that out of sight.

## Expected output

    sunny: 24°C. Rust says: wear sunglasses (Sunny received from Swift)
    rainy: 12°C. Rust says: bring an umbrella (Rainy received from Swift)
    snowy: -6°C. Rust says: find your warmest boots (Snowy received from Swift)

## Limits of the prototype

Signatures are read with regular expressions. Across the boundary: payload-free
Swift enums, and Rust functions using i32, i64, f64, bool and those enums, with
String or nothing also allowed as a return type. Calls go Swift to Rust only.
