# RSW for Zed

Syntax highlighting for `.rsw` files in [Zed](https://zed.dev). The Swift
sections are coloured as Swift and the Rust sections as Rust, each by Zed's
own support for that language; the section markers and the shared sections are
coloured by the grammar in `tree-sitter-rsw/`.

## Installing

1. Install Zed's Swift extension, if you have not: open the Extensions page
   and search for Swift. Rust is built in.
2. Run `zed: install dev extension` from the command palette and choose this
   folder, `editors/zed`.

Zed fetches the grammar from GitHub at the commit named in `extension.toml`
and compiles it, which takes a moment the first time. It needs Rust installed
through rustup. If nothing is coloured, `zed: open log` says why.

## What it does not do

It colours. There is no completion, no jump to definition and no error
squiggles in a `.rsw` file: those come from a language server, and neither
rust-analyzer nor SourceKit knows what a `.rsw` file is.

## Changing it

The queries in `languages/rsw/` decide what gets which colour, and Zed reads
them from here. The grammar is separate. After a change to it, push, put the
new commit in `extension.toml`, and run `zed: install dev extension` again.
