/*
 The part of the .rsw grammar that works a line at a time.

 A section marker is a line that is exactly `--- swift`, `--- rust` or
 `--- shared`, apart from spaces. Everything from a Swift or Rust marker to the
 next marker line is one token of code, whatever it contains, so a `---` inside
 a string or a comment only ends a section if it has a line to itself, which is
 also how the build tool reads the file.

 The scanner keeps nothing between calls.
*/

#include "tree_sitter/parser.h"

#include <stdbool.h>
#include <stdint.h>

enum TokenType {
  SWIFT_MARKER,
  RUST_MARKER,
  SHARED_MARKER,
  CODE,
  NOT_A_MARKER,
};

static bool is_space_within_a_line(int32_t character) {
  return character == ' ' || character == '\t' || character == '\r';
}

static bool at_end_of_line(TSLexer *lexer) {
  return lexer->lookahead == '\n' || lexer->eof(lexer);
}

/* Consumes `word` if the text ahead spells it out. */
static bool consumed_word(TSLexer *lexer, const char *word) {
  for (; *word != '\0'; word++) {
    if (lexer->lookahead != (int32_t)*word) {
      return false;
    }
    lexer->advance(lexer, false);
  }
  return true;
}

/*
 Reads the line ahead as a marker, starting from its first character. Returns
 which marker it is, or NOT_A_MARKER, having consumed part of the line either
 way. When the marker is to be the token, its end is marked just after the
 marker's word; when the line is only being looked at, nothing is marked.
*/
static enum TokenType marker_on_this_line(TSLexer *lexer, bool is_the_token) {
  for (int dash = 0; dash < 3; dash++) {
    if (lexer->lookahead != '-') {
      return NOT_A_MARKER;
    }
    lexer->advance(lexer, false);
  }
  while (is_space_within_a_line(lexer->lookahead)) {
    lexer->advance(lexer, false);
  }

  enum TokenType marker = NOT_A_MARKER;
  if (lexer->lookahead == 's') {
    lexer->advance(lexer, false);
    if (lexer->lookahead == 'w') {
      marker = consumed_word(lexer, "wift") ? SWIFT_MARKER : NOT_A_MARKER;
    } else {
      marker = consumed_word(lexer, "hared") ? SHARED_MARKER : NOT_A_MARKER;
    }
  } else if (lexer->lookahead == 'r') {
    marker = consumed_word(lexer, "rust") ? RUST_MARKER : NOT_A_MARKER;
  }
  if (marker == NOT_A_MARKER) {
    return NOT_A_MARKER;
  }

  if (is_the_token) {
    lexer->mark_end(lexer);
  }
  while (is_space_within_a_line(lexer->lookahead)) {
    lexer->advance(lexer, false);
  }
  return at_end_of_line(lexer) ? marker : NOT_A_MARKER;
}

static void consume_rest_of_line(TSLexer *lexer) {
  while (!at_end_of_line(lexer)) {
    lexer->advance(lexer, false);
  }
  if (!lexer->eof(lexer)) {
    lexer->advance(lexer, false);
  }
}

/*
 Consumes lines of code until the next one is a marker or the file ends. The
 token ends where the last line of code does; the marker that stopped it is
 left for the next call.
*/
static void consume_code_up_to_the_next_marker(TSLexer *lexer) {
  for (;;) {
    consume_rest_of_line(lexer);
    lexer->mark_end(lexer);
    if (lexer->eof(lexer) || marker_on_this_line(lexer, false) != NOT_A_MARKER) {
      return;
    }
  }
}

bool tree_sitter_rsw_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
  (void)payload;
  bool a_marker_fits = valid_symbols[SWIFT_MARKER] || valid_symbols[RUST_MARKER] || valid_symbols[SHARED_MARKER];
  if (!a_marker_fits && !valid_symbols[CODE]) {
    return false;
  }

  /* Blank space before a token is not part of it. A marker counts only at the very start of its line. */
  bool at_start_of_line = lexer->get_column(lexer) == 0;
  while (lexer->lookahead == '\n' || is_space_within_a_line(lexer->lookahead)) {
    at_start_of_line = lexer->lookahead == '\n';
    lexer->advance(lexer, true);
  }
  if (lexer->eof(lexer)) {
    return false;
  }

  if (at_start_of_line) {
    enum TokenType marker = marker_on_this_line(lexer, true);
    if (marker != NOT_A_MARKER) {
      lexer->result_symbol = marker;
      return valid_symbols[marker];
    }
  }

  if (!valid_symbols[CODE]) {
    return false;
  }
  consume_code_up_to_the_next_marker(lexer);
  lexer->result_symbol = CODE;
  return true;
}

void *tree_sitter_rsw_external_scanner_create(void) {
  return NULL;
}

void tree_sitter_rsw_external_scanner_destroy(void *payload) {
  (void)payload;
}

unsigned tree_sitter_rsw_external_scanner_serialize(void *payload, char *buffer) {
  (void)payload;
  (void)buffer;
  return 0;
}

void tree_sitter_rsw_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
  (void)payload;
  (void)buffer;
  (void)length;
}
