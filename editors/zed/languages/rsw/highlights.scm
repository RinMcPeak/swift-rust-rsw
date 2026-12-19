; The markers that divide a .rsw file, and its shared sections. Swift and Rust
; sections are coloured by their own languages; see injections.scm.
;
; A marker is styled as a title where the theme has one, and as a keyword
; where it does not.

[
  (swift_marker)
  (rust_marker)
  (shared_marker)
] @keyword @title

(comment) @comment

"struct" @keyword

(shared_struct name: (type_identifier) @type)

(shared_field name: (field_identifier) @property)

(shared_field type: (type_identifier) @type)

((shared_field type: (type_identifier) @type.builtin)
  (#any-of? @type.builtin "i32" "i64" "f64" "bool" "Int32" "Int64" "Double" "Bool"))

[
  "{"
  "}"
] @punctuation.bracket

[
  ":"
  ","
] @punctuation.delimiter
