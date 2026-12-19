# tree-sitter-rsw

A [tree-sitter](https://tree-sitter.github.io) grammar for `.rsw` files, which
hold Swift and Rust side by side.

The grammar knows the section markers and the shared sections. It does not
parse Swift or Rust. Each of those sections is a single node, `swift_code` or
`rust_code`, that an editor hands to that language's own grammar; the queries
in `queries/injections.scm` say so.

    source_file
      comment                    only before the first marker, or in a shared section
      swift_section
        swift_marker             --- swift
        swift_code               everything up to the next marker line
      rust_section
        rust_marker              --- rust
        rust_code
      shared_section
        shared_marker            --- shared
        shared_struct
          name: type_identifier
          shared_field
            name: field_identifier
            type: type_identifier

A marker is a line that is exactly `--- swift`, `--- rust` or `--- shared`,
apart from spaces, which is how the build tool reads the file too. Finding
such a line means looking a whole line ahead, so the markers and the code
between them come from the scanner in `src/scanner.c`.

## Working on it

`grammar.js` and `src/scanner.c` are written by hand. Everything else under
`src/` is generated from them and committed, because editors compile
`src/parser.c` directly.

    npm install tree-sitter-cli        # once, anywhere
    tree-sitter generate --abi 14      # after changing grammar.js
    tree-sitter test                   # the cases in test/corpus/

If the build tool's idea of a `.rsw` file changes, this grammar has to change
with it, and the editor extensions that pin a commit of it need the new commit.
