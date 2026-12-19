; Each language's sections are parsed together, as one Swift file and one Rust
; file, which is how the build tool compiles them.

((swift_code) @injection.content
  (#set! injection.language "swift")
  (#set! injection.combined))

((rust_code) @injection.content
  (#set! injection.language "rust")
  (#set! injection.combined))
