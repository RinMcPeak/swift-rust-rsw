/*
 A .rsw file holds Swift and Rust side by side. A line that is exactly
 `--- swift`, `--- rust` or `--- shared` starts a section, and only comments
 and blank lines may come before the first one.

 This grammar knows the markers and the shared sections. It does not parse
 Swift or Rust: each of those sections is one node, swift_code or rust_code,
 for an editor to hand to that language's own grammar.

 Finding where a section ends means looking a whole line ahead, which a
 grammar rule cannot do, so the markers and the code between them come from
 the scanner in src/scanner.c.
*/

module.exports = grammar({
  name: "rsw",

  externals: $ => [
    $.swift_marker,
    $.rust_marker,
    $.shared_marker,
    $._code,
  ],

  extras: $ => [/\s/, $.comment],

  rules: {
    source_file: $ => repeat(choice($.swift_section, $.rust_section, $.shared_section)),

    swift_section: $ => seq($.swift_marker, optional(alias($._code, $.swift_code))),

    rust_section: $ => seq($.rust_marker, optional(alias($._code, $.rust_code))),

    shared_section: $ => seq($.shared_marker, repeat($.shared_struct)),

    // Plain data declared once for both languages. Fields are separated by
    // line breaks or commas.
    shared_struct: $ => seq(
      "struct",
      field("name", $.type_identifier),
      "{",
      repeat(seq($.shared_field, optional(","))),
      "}",
    ),

    shared_field: $ => seq(
      field("name", $.field_identifier),
      ":",
      field("type", $.type_identifier),
    ),

    type_identifier: $ => /[\p{L}_][\p{L}\p{N}_]*/,

    field_identifier: $ => /[\p{L}_][\p{L}\p{N}_]*/,

    comment: $ => token(seq("//", /[^\n]*/)),
  },
});
