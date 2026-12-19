# RSW for Zed

Highlighting, squiggles and completions for `.rsw` files in
[Zed](https://zed.dev).

The Swift sections are coloured as Swift and the Rust sections as Rust, each by
Zed's own support for that language; the section markers and the shared
sections are coloured by the grammar in `tree-sitter-rsw/`. Squiggles and
completions come from the language server in `lsp/`; its README says what it
underlines and what it offers.

## Installing

1. Install Zed's Swift extension, if you have not: open the Extensions page
   and search for Swift. Rust is built in.
2. Install the language server, from the top of the repository:

       cargo install --path lsp

3. Run `zed: install dev extension` from the command palette and choose this
   folder, `editors/zed`. Do the same again after pulling a change to it.

Zed fetches the grammar from GitHub at the commit named in `extension.toml`
and compiles it and the code in `src/`, which takes a moment the first time.
It needs Rust installed through rustup. If nothing is coloured, or nothing is
underlined, `zed: open log` says why.

## What it does not do

Squiggles for Swift and Rust errors appear when you save, not as you type,
because they come from building the project. Completion covers the names that
cross between the two languages and the tool's own markers. Completion of
everything else in Swift and Rust, hover and jump to definition come from
those languages' own servers, and neither rust-analyzer nor SourceKit knows
what a `.rsw` file is.

## Changing it

The queries in `languages/rsw/` decide what gets which colour, and Zed reads
them from here. `src/lib.rs` only tells Zed how to start the language server.
The grammar is separate. After a change to it, push, put the new commit in
`extension.toml`, and run `zed: install dev extension` again.
