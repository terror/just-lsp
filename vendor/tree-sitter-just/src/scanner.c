#include "tree_sitter/parser.h"

#include <stdio.h>
#include <string.h>
#include <wctype.h>

#ifndef __FILE_NAME__
#define __FILE_NAME__ __FILE__
#endif

#ifdef __wasm__
#define assertf(...) (void)0
#else

#define panic(...)                                                             \
  do {                                                                         \
    fprintf(stderr, "panic at %s:%d: ", __FILE_NAME__, __LINE__);              \
    fprintf(stderr, __VA_ARGS__);                                              \
    fprintf(stderr, "\n");                                                     \
    exit(1);                                                                   \
  } while (0)

#define assertf(condition, ...)                                                \
  do {                                                                         \
    if (__builtin_expect(!(condition), 0)) {                                   \
      panic(__VA_ARGS__);                                                      \
    }                                                                          \
  } while (0)

#ifndef __GNUC__
#define __builtin_expect(a, b) a
#endif

#endif

#define SBYTES sizeof(Scanner)

enum TokenType {
  INDENT,
  DEDENT,
  NEWLINE,
  TEXT,
  ERROR_RECOVERY,
  UNPAIRED_CARRIAGE_RETURN,
  DELIMITED_NEWLINE,
  OPEN_PAREN,
  CLOSE_PAREN,
  OPEN_BRACKET,
  CLOSE_BRACKET,
  OPEN_BRACE,
  CLOSE_BRACE,
  OPEN_INTERPOLATION,
  CLOSE_INTERPOLATION,
};

typedef struct Scanner {
  uint32_t prev_indent;
  uint32_t depth;
  bool has_seen_eof;
} Scanner;

// This function should create your scanner object. It will only be called once
// anytime your language is set on a parser. Often, you will want to allocate
// memory on the heap and return a pointer to it. If your external scanner
// doesn’t need to maintain any state, it’s ok to return NULL.
void *tree_sitter_just_external_scanner_create(void) {
  Scanner *ptr = (Scanner *)calloc(SBYTES, 1);
  assertf(ptr, "tree_sitter_just_external_scanner_create: out of memory");
  return ptr;
}

// This function should free any memory used by your scanner. It is called once
// when a parser is deleted or assigned a different language. It receives as an
// argument the same pointer that was returned from the create function. If your
// create function didn’t allocate any memory, this function can be a noop.
void tree_sitter_just_external_scanner_destroy(void *payload) {
  assertf(payload, "got null payload at destroy");
  free(payload);
}

// Serialize the state of the scanner. This is called when the parser is
// serialized. It receives as an argument the same pointer that was returned
// from the create function.
unsigned tree_sitter_just_external_scanner_serialize(void *payload,
                                                     char *buffer) {
  assertf(SBYTES < TREE_SITTER_SERIALIZATION_BUFFER_SIZE,
          "invalid scanner size");
  memcpy(buffer, payload, SBYTES);
  return SBYTES;
}

// Reconstruct a scanner from the serialized state. This is called when the
// parser is deserialized.
void tree_sitter_just_external_scanner_deserialize(void *payload,
                                                   const char *buffer,
                                                   unsigned length) {
  Scanner *ptr = (Scanner *)payload;
  if (length == 0) {
    ptr->prev_indent = 0;
    ptr->depth = 0;
    ptr->has_seen_eof = false;
    return;
  }
  memcpy(ptr, buffer, SBYTES);
}

// Continue and include the preceding character in the token
static inline void advance(TSLexer *lexer) { lexer->advance(lexer, false); }

// Continue and discard the preceding character
static inline void skip(TSLexer *lexer) { lexer->advance(lexer, true); }

static bool open_delimiter(TSLexer *lexer, Scanner *state,
                           enum TokenType symbol) {
  advance(lexer);
  lexer->mark_end(lexer);
  lexer->result_symbol = symbol;
  state->depth++;
  return true;
}

static bool close_delimiter(TSLexer *lexer, Scanner *state,
                            enum TokenType symbol) {
  advance(lexer);
  lexer->mark_end(lexer);
  lexer->result_symbol = symbol;
  if (state->depth > 0) {
    state->depth--;
  }
  return true;
}

static bool scan_delimiter(TSLexer *lexer, Scanner *state,
                           const bool *valid_symbols) {
  switch (lexer->lookahead) {
  case '\n':
  case '\r':
    if (state->depth == 0 || valid_symbols[NEWLINE] ||
        !valid_symbols[DELIMITED_NEWLINE]) {
      return false;
    }

    if (lexer->lookahead == '\r') {
      advance(lexer);

      if (lexer->lookahead != '\n') {
        return false;
      }
    }

    advance(lexer);
    lexer->mark_end(lexer);
    lexer->result_symbol = DELIMITED_NEWLINE;
    return true;
  case '(':
    return valid_symbols[OPEN_PAREN] &&
           open_delimiter(lexer, state, OPEN_PAREN);
  case ')':
    return valid_symbols[CLOSE_PAREN] &&
           close_delimiter(lexer, state, CLOSE_PAREN);
  case '[':
    return valid_symbols[OPEN_BRACKET] &&
           open_delimiter(lexer, state, OPEN_BRACKET);
  case ']':
    return valid_symbols[CLOSE_BRACKET] &&
           close_delimiter(lexer, state, CLOSE_BRACKET);
  case '{':
    if (valid_symbols[OPEN_INTERPOLATION]) {
      advance(lexer);

      if (lexer->lookahead != '{') {
        return false;
      }

      advance(lexer);
      lexer->mark_end(lexer);

      uint32_t braces = 2;

      while (lexer->lookahead == '{' && braces < 4) {
        advance(lexer);
        braces++;
      }

      if (braces == 4) {
        return false;
      }

      lexer->result_symbol = OPEN_INTERPOLATION;
      state->depth++;
      return true;
    }

    return valid_symbols[OPEN_BRACE] &&
           open_delimiter(lexer, state, OPEN_BRACE);
  case '}':
    if (valid_symbols[CLOSE_INTERPOLATION]) {
      advance(lexer);

      if (lexer->lookahead != '}') {
        return false;
      }

      return close_delimiter(lexer, state, CLOSE_INTERPOLATION);
    }

    return valid_symbols[CLOSE_BRACE] &&
           close_delimiter(lexer, state, CLOSE_BRACE);
  default:
    return false;
  }
}

// An EOF works as a dedent
static bool handle_eof(TSLexer *lexer, Scanner *state,
                       const bool *valid_symbols) {
  assertf(lexer->eof(lexer), "expected EOF");
  lexer->mark_end(lexer);

  if (valid_symbols[DEDENT]) {
    lexer->result_symbol = DEDENT;
    state->depth = 0;
    return true;
  }

  if (valid_symbols[NEWLINE]) {
    if (state->has_seen_eof) {
      // allow EOF to count for a single symbol. Don't return true more than
      // once, otherwise it will keep calling us thinking there are more tokens.
      return false;
    }

    lexer->result_symbol = NEWLINE;
    state->depth = 0;
    state->has_seen_eof = true;
    return true;
  }
  return false;
}

// This function is responsible for recognizing external tokens. It should
// return true if a token was recognized, and false otherwise.
bool tree_sitter_just_external_scanner_scan(void *payload, TSLexer *lexer,
                                            const bool *valid_symbols) {
  Scanner *scanner = (Scanner *)(payload);

  bool text_valid = valid_symbols[TEXT] && !valid_symbols[ERROR_RECOVERY];

  bool line_start =
      !valid_symbols[ERROR_RECOVERY] || lexer->get_column(lexer) == 0;

  if (lexer->eof(lexer)) {
    return handle_eof(lexer, scanner, valid_symbols);
  }

  if (!valid_symbols[ERROR_RECOVERY] && !valid_symbols[TEXT]) {
    while (lexer->lookahead == ' ' || lexer->lookahead == '\t') {
      skip(lexer);
    }

    if (scan_delimiter(lexer, scanner, valid_symbols)) {
      return true;
    }
  }

  if (valid_symbols[NEWLINE] && !text_valid) {
    while (1) {
      while (lexer->lookahead == ' ' || lexer->lookahead == '\t') {
        skip(lexer);
      }

      if (lexer->lookahead == '\r') {
        advance(lexer);

        if (lexer->lookahead != '\n') {
          lexer->mark_end(lexer);
          lexer->result_symbol = UNPAIRED_CARRIAGE_RETURN;
          return true;
        }
      }

      if (lexer->lookahead != '\\') {
        break;
      }

      skip(lexer);

      if (lexer->lookahead == '\r') {
        skip(lexer);
      }

      if (lexer->lookahead != '\n') {
        return false;
      }

      skip(lexer);
    }

    if (lexer->eof(lexer)) {
      return handle_eof(lexer, scanner, valid_symbols);
    }

    if (lexer->lookahead == '\n') {
      skip(lexer);
      lexer->result_symbol = NEWLINE;
      scanner->depth = 0;
      return true;
    }
  } else if (valid_symbols[NEWLINE]) {
    // Handle backslash escaping for newlines
    bool escape = false;
    if (lexer->lookahead == '\\') {
      escape = true;
      skip(lexer);
    }

    bool eol_found = false;
    while (iswspace(lexer->lookahead)) {
      if (lexer->lookahead == '\n') {
        skip(lexer);
        eol_found = true;
        break;
      }
      skip(lexer);
    }

    if (eol_found && !escape) {
      lexer->result_symbol = NEWLINE;
      scanner->depth = 0;
      return true;
    }
  }

  if ((valid_symbols[INDENT] || valid_symbols[DEDENT]) && line_start) {
    while (!lexer->eof(lexer) && iswspace(lexer->lookahead)) {
      if (lexer->lookahead == '\n' && valid_symbols[INDENT]) {
        return false;
      }

      if (lexer->lookahead != '\n' && lexer->lookahead != '\t' &&
          lexer->lookahead != ' ') {
        return false;
      }

      skip(lexer);
    }

    if (lexer->eof(lexer)) {
      return handle_eof(lexer, scanner, valid_symbols);
    }

    uint32_t indent = lexer->get_column(lexer);

    if (valid_symbols[INDENT] && scanner->prev_indent == 0 && indent > 0) {
      lexer->result_symbol = INDENT;
      scanner->depth = 0;
      scanner->prev_indent = indent;
      return true;
    }
    if (valid_symbols[DEDENT] && scanner->prev_indent > 0 && indent == 0) {
      lexer->result_symbol = DEDENT;
      scanner->depth = 0;
      scanner->prev_indent = indent;
      return true;
    }
  }

  if (text_valid) {
    if (lexer->get_column(lexer) == scanner->prev_indent &&
        (lexer->lookahead == '\n' || lexer->lookahead == '@' ||
         lexer->lookahead == '-' || lexer->lookahead == '?')) {
      return false;
    }

    bool advanced_once = false;

    while (1) {
      if (lexer->eof(lexer)) {
        return handle_eof(lexer, scanner, valid_symbols);
      }

      while (!lexer->eof(lexer) && lexer->lookahead != '\n' &&
             lexer->lookahead != '\r' && lexer->lookahead != '{') {
        // Can't start with #!
        if (lexer->lookahead == '#' && !advanced_once) {
          advance(lexer);
          if (lexer->lookahead == '!') {
            return false;
          }

          advanced_once = true;
          continue;
        }

        advance(lexer);
        advanced_once = true;
      }

      if (lexer->lookahead == '\r') {
        lexer->mark_end(lexer);
        advance(lexer);

        if (lexer->lookahead == '\n') {
          lexer->result_symbol = TEXT;
          return advanced_once;
        }

        advanced_once = true;
      } else if (lexer->lookahead == '\n' || lexer->eof(lexer)) {
        lexer->mark_end(lexer);
        lexer->result_symbol = TEXT;
        if (advanced_once) {
          return true;
        }
        if (lexer->eof(lexer)) {
          return handle_eof(lexer, scanner, valid_symbols);
        }
        advance(lexer);
      } else if (lexer->lookahead == '{') {
        lexer->mark_end(lexer);

        uint32_t braces = 0;

        while (lexer->lookahead == '{') {
          advance(lexer);
          braces++;

          if (braces % 4 == 0 || (braces == 2 && !advanced_once)) {
            lexer->mark_end(lexer);
          }
        }

        if (!advanced_once && (braces == 2 || braces == 3) &&
            valid_symbols[OPEN_INTERPOLATION]) {
          lexer->result_symbol = OPEN_INTERPOLATION;
          scanner->depth++;
          return true;
        }

        if (braces % 4 >= 2) {
          lexer->result_symbol = TEXT;
          return advanced_once || braces >= 4;
        }

        advanced_once = true;
      }
    }
  }

  return false;
}
