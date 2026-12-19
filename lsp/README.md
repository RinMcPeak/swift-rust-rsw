# rsw-lsp

The language server for `.rsw` files. An editor starts it and gets two things.

**Squiggles.** Problems with what is marked to cross are found as you type:
a marked function that is not `pub`, a marker with nothing beneath it, code
before the first section, Rust that does not parse. Errors and warnings from
swiftc and rustc appear when you save, because the server builds the project
with the build tool and reads what the two compilers say.

**Completions**, for what only this tool knows:

- the section markers, once a line begins with `-`
- `// @interop` and `// @interop object`
- in a Swift section, the marked Rust functions and types, spelled the way the
  glue spells them for Swift: `typical_celsius` is offered as `typicalCelsius`
- in a Rust section, the Swift enums, protocols and shared structs, and the
  cases of an enum after `Weather::`
- in a shared section, the types a field may have

It does not stand in for Swift's or Rust's own language servers. Completion of
everything else in either language, hover and jump to definition are theirs to
give, and neither of them reads `.rsw` files yet.

## Installing

    cargo install --path lsp

from the top of the repository. That puts `rsw-lsp` in `~/.cargo/bin`, where
an editor finds it on your `PATH`. Run it again after pulling changes to it.

The server looks for the build tool in the repository it was installed from.
If you move the repository, install again, or name the tool in
`RSW_BUILD_TOOL`.

## How it is made

    src/main.rs          the messages it understands, and what it remembers
    src/squiggles.rs     what gets underlined
    src/building.rs      reading the build tool's output for compiler errors
    src/whereabouts.rs   placing an error that came without a line
    src/completions.rs   what is offered
    src/project.rs       finding and reading a project's sources
    src/places.rs        file addresses and columns
    src/wire.rs          the protocol's framing

`cargo test` runs its tests. The sources are read with the scanner in
`scanner/`, so the server and the build tool cannot disagree about what is
marked.
