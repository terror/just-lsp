/**
 * @file Justfile grammar for tree-sitter
 * @author Anshuman Medhi <amedhi@connect.ust.uk>
 * @author Trevor Gross <tmgross@umich.edu>
 * @author Amaan Qureshi <amaanq12@gmail.com>
 * @license Apache-2.0
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

const ESCAPE_SEQUENCE = token(/\\([nrt"\\]|(\r?\n)|u\{[0-9a-fA-F]{1,6}\})/);
// Flags to `/usr/bin/env`, anything that starts with a dash
const SHEBANG_ENV_FLAG = token(/-\S*/);

/**
 * Creates a rule to match one or more of the rules separated by a comma
 *
 * @param {RuleOrLiteral} rule
 *
 * @return {SeqRule}
 */
function comma_sep1(rule) {
  return seq(rule, repeat(seq(",", rule)));
}

function attributes($) {
  return repeat(seq($.attribute, repeat($._newline)));
}

function arrangements(items, length) {
  if (length === 0) {
    return [""];
  }

  return items.flatMap((item) =>
    arrangements(
      items.filter((other) => other !== item),
      length - 1,
    ).map((rest) => item + rest),
  );
}

module.exports = grammar({
  name: "just",

  externals: ($) => [
    $._indent,
    $._dedent,
    $._newline,
    $.text,
    $.error_recovery,
    $._unpaired_carriage_return,
    $._delimited_newline,
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "{{",
    "}}",
  ],

  // Allow comments, backslash-escaped newlines (with optional trailing whitespace),
  // and whitespace anywhere
  extras: ($) => [$.comment, /\\\r?\n/, /[ \t]/, $._delimited_newline],

  inline: ($) => [
    $._string,
    $._string_indented,
    $._raw_string_indented,
    $._shell_expanded_string,
    $._shell_expanded_string_indented,
    $._shell_expanded_raw_string_indented,
    $._format_string,
    $._format_string_indented,
    $._format_raw_string,
    $._format_raw_string_indented,
  ],
  word: ($) => $.identifier,

  conflicts: ($) => [
    [$.value, $.attribute_named_param],
    [$._name, $.alias],
    [$._name, $.eager],
    [$._name, $.export],
    [$._name, $.module],
    [$._name, $.setting],
    [$._name, $.unexport],
  ],

  rules: {
    // justfile      : item* EOF
    source_file: ($) =>
      seq(
        optional(seq($.shebang, $._newline)),
        repeat(choice($._item, $._newline)),
      ),

    // item          : recipe
    //               | alias
    //               | assignment
    //               | export
    //               | unexport
    //               | import
    //               | module
    //               | setting
    _item: ($) =>
      choice(
        $.recipe,
        seq($.alias, $._newline),
        $.assignment,
        $.eager,
        $.export,
        $.unexport,
        $.function_definition,
        seq($.import, $._newline),
        seq($.module, $._newline),
        $.setting,
      ),

    // function      : NAME '(' parameters? ')' ':=' expression
    function_definition: ($) =>
      seq(
        attributes($),
        field("name", $._name),
        "(",
        optional(field("parameters", $.function_parameters)),
        ")",
        ":=",
        field("body", $.expression),
        $._newline,
      ),

    function_parameters: ($) =>
      seq(
        comma_sep1(field("parameter", $.identifier)),
        optional(","),
      ),

    // alias         : 'alias' NAME ':=' NAME
    //               | 'alias' NAME ':=' module_path
    alias: ($) =>
      seq(
        attributes($),
        "alias",
        field("left", $.identifier),
        ":=",
        field("right", choice($.module_path, $.identifier)),
      ),

    // module_path   : NAME '::' NAME ('::' NAME)*
    module_path: ($) =>
      seq($.identifier, repeat1(seq("::", $.identifier))),
    _name: ($) =>
      choice(
        $.identifier,
        alias("alias", $.identifier),
        alias("eager", $.identifier),
        alias("export", $.identifier),
        alias("import", $.identifier),
        alias("mod", $.identifier),
        alias("set", $.identifier),
        alias("unexport", $.identifier),
      ),

    // assignment    : attribute* NAME ':=' expression _eol
    assignment: ($) => seq(attributes($), $._assignment),

    _assignment: ($) =>
      seq(
        field("left", $._name),
        ":=",
        field("right", $.expression),
        $._newline,
      ),

    // eager         : attribute* 'eager' assignment
    eager: ($) =>
      seq(attributes($), "eager", alias($._assignment, $.assignment)),

    // export        : attribute* 'export' assignment
    export: ($) =>
      seq(attributes($), "export", alias($._assignment, $.assignment)),

    // unexport      : 'unexport' NAME _eol
    unexport: ($) =>
      prec.dynamic(
        1,
        seq(
          attributes($),
          "unexport",
          field("name", $._name),
          $._newline,
        ),
      ),

    // import        : 'import' '?'? string?
    import: ($) => seq(attributes($), "import", optional("?"), $.string),

    // module        : attribute* 'mod' '?'? string?
    module: ($) =>
      prec.dynamic(
        1,
        seq(
          attributes($),
          "mod",
          optional("?"),
          field("name", $.identifier),
          optional($.string),
        ),
      ),

    // setting       : 'set' identifier (':=' (boolean | string | expression))?
    setting: ($) =>
      prec.dynamic(
        1,
        seq(
          attributes($),
          "set",
          field("left", $.identifier),
          field(
            "right",
            optional(
              seq(
                ":=",
                choice($.boolean, $.string, $.expression),
              ),
            ),
          ),
          $._newline,
        ),
      ),

    // boolean       : ':=' ('true' | 'false')
    boolean: (_) => choice("true", "false"),

    // expression    : 'if' condition '{' expression '}' 'else' '{' expression '}'
    //               | expression '++' expression
    //               | expression '/' expression
    //               | expression '+' expression
    //               | expression '==' expression
    //               | expression '!=' expression
    //               | expression '=~' expression
    //               | expression '!~' expression
    //               | expression '&&' expression
    //               | expression '||' expression
    //               | value
    expression: ($) => $._expression_inner,

    _expression_inner: ($) =>
      choice(
        seq(
          alias($._disjunct, "expression"),
          "||",
          alias($._expression_inner, "expression"),
        ),
        $._disjunct,
      ),

    _disjunct: ($) =>
      choice(
        seq(
          alias($._comparison, "expression"),
          "&&",
          alias($._disjunct, "expression"),
        ),
        $._comparison,
      ),

    _comparison: ($) =>
      choice(
        seq(
          alias($._conjunct, "expression"),
          choice("==", "!="),
          alias($._conjunct, "expression"),
        ),
        seq(
          alias($._conjunct, "expression"),
          choice("=~", "!~"),
          $.regex_literal,
        ),
        $._conjunct,
      ),

    _conjunct: ($) =>
      choice(
        $.if_expression,
        seq("/", alias($._conjunct, "expression")),
        seq(
          alias($._operand, "expression"),
          choice("/", "++", "+"),
          alias($._conjunct, "expression"),
        ),
        $.value,
      ),

    _operand: ($) => prec(1, choice($.value, $.if_expression)),

    if_expression: ($) =>
      seq(
        "if",
        $.condition,
        field("consequence", $._braced_expr),
        repeat(field("alternative", $.else_if_clause)),
        optional(field("alternative", $.else_clause)),
      ),

    else_if_clause: ($) => seq("else", "if", $.condition, $._braced_expr),

    else_clause: ($) => seq("else", $._braced_expr),

    _braced_expr: ($) => seq("{", field("body", $.expression), "}"),

    // condition     : expression
    condition: ($) => $.expression,

    // Capture this special for injections
    regex_literal: ($) => alias($._conjunct, $.expression),

    // value         : NAME '(' sequence? ')'
    //               | BACKTICK
    //               | INDENTED_BACKTICK
    //               | NAME
    //               | list
    //               | string
    //               | '(' expression ')'
    value: ($) =>
      prec.left(
        choice(
          $.assert_expression,
          $.function_call,
          $.external_command,
          $.not_expression,
          $.identifier,
          $.list_literal,
          $.string,
          $.numeric_error,
          seq("(", $.expression, ")"),
        ),
      ),

    not_expression: ($) => seq("!", $.value),

    list_literal: ($) =>
      seq("[", optional(field("elements", $.list_elements)), "]"),

    list_elements: ($) =>
      seq(comma_sep1($.expression), optional(",")),

    assert_expression: ($) =>
      seq(
        field("name", alias("assert", $.identifier)),
        "(",
        field("condition", $.condition),
        optional(seq(",", field("message", $.expression))),
        ")",
      ),

    function_call: ($) =>
      prec(
        1,
        seq(
          field("name", $.identifier),
          "(",
          optional(field("arguments", $.sequence)),
          ")",
        ),
      ),

    external_command: ($) => choice($._backticked, $._indented_backticked),

    // sequence      : expression ',' sequence
    //               | expression ','?
    sequence: ($) => seq(comma_sep1($.expression), optional(",")),

    attribute: ($) =>
      seq(
        "[",
        comma_sep1(
          choice(
            $.identifier,
            seq(
              $.identifier,
              "(",
              optional(
                seq(
                  field(
                    "argument",
                    comma_sep1(choice($.expression, $.attribute_named_param)),
                  ),
                  optional(","),
                ),
              ),
              ")",
            ),
            seq($.identifier, ":", field("argument", $.expression)),
          ),
        ),
        "]",
        $._newline,
      ),

    attribute_named_param: ($) =>
      seq(
        field("name", $.identifier),
        optional(seq("=", field("value", $.expression))),
      ),

    // A complete recipe
    // recipe        : attribute? '@'? NAME parameter* variadic_parameters? ':' dependency* body?
    recipe: ($) =>
      seq(
        attributes($),
        $.recipe_header,
        $._newline,
        optional($.recipe_body),
      ),

    recipe_header: ($) =>
      seq(
        optional("@"),
        field("name", $._name),
        optional($.parameters),
        ":",
        optional($.dependencies),
      ),

    parameters: ($) =>
      seq(repeat($.parameter), choice($.parameter, $.variadic_parameter)),

    // FIXME: do we really have leading `$`s here?`
    // parameter     : '$'? NAME
    //               | '$'? NAME '=' value
    parameter: ($) =>
      seq(
        optional("$"),
        field("name", $.identifier),
        optional(seq("=", field("default", $.value))),
      ),

    // variadic_parameters      : '*' parameter
    //               | '+' parameter
    variadic_parameter: ($) =>
      seq(field("kleene", choice("*", "+")), $.parameter),

    dependencies: ($) =>
      choice(
        seq(repeat1($.dependency), optional(seq("&&", repeat($.dependency)))),
        seq("&&", repeat($.dependency)),
      ),

    dependency: ($) =>
      choice(
        field("name", choice($.module_path, $.identifier)),
        $.dependency_expression,
      ),

    dependency_expression: ($) =>
      seq(
        optional(field("map", "*")),
        "(",
        field("name", choice($.module_path, $.identifier)),
        repeat(choice($.expression, $.starred_dependency_argument)),
        ")",
      ),

    starred_dependency_argument: ($) =>
      seq(field("star", "*"), field("argument", $.value)),

    // body          : INDENT line+ DEDENT
    recipe_body: ($) =>
      seq(
        $._indent,
        optional(seq(field("shebang", $.shebang), $._newline)),
        repeat(choice(seq($.recipe_line, $._newline), $._newline)),
        $._dedent,
      ),

    recipe_line: ($) =>
      choice(
        seq($.recipe_line_prefix, repeat(choice($.text, $.interpolation))),
        repeat1(choice($.text, $.interpolation)),
      ),

    recipe_line_prefix: (_) =>
      choice(
        ...[3, 2, 1].flatMap((length) => arrangements(["@", "-", "?"], length)),
      ),

    // Any shebang. Needs a named field to apply injection queries correctly.
    shebang: ($) =>
      seq(
        /#![ \t]*/,
        optional(choice($._shebang_with_lang, $._opaque_shebang)),
      ),

    // Shebang with a nested `language` token that we can extract
    _shebang_with_lang: ($) =>
      seq(
        /\S*\//,
        optional(seq("env", repeat(SHEBANG_ENV_FLAG))),
        optional(choice(alias($.identifier, $.language), $.interpolation)),
        optional(token(prec(-1, /[^\r\n]+/))),
      ),

    // Fallback shebang, any string
    _opaque_shebang: (_) => seq(/[^/\r\n]+/, optional(/\/[^\r\n]*/)),

    // string        : STRING
    //               | INDENTED_STRING
    //               | RAW_STRING
    //               | INDENTED_RAW_STRING
    //               | FORMAT_STRING
    //               | FORMAT_INDENTED_STRING
    //               | FORMAT_RAW_STRING
    //               | FORMAT_INDENTED_RAW_STRING
    //               | SHELL_EXPANDED_STRING
    //               | SHELL_EXPANDED_INDENTED_STRING
    //               | SHELL_EXPANDED_RAW_STRING
    //               | SHELL_EXPANDED_INDENTED_RAW_STRING
    string: ($) =>
      choice(
        $._shell_expanded_string_indented,
        $._shell_expanded_raw_string_indented,
        $._shell_expanded_string,
        // _shell_expanded_raw_string, can't be written as a separate inline
        /x'[^']*'/,
        $._string_indented,
        $._raw_string_indented,
        $._string,
        // _raw_string, can't be written as a separate inline for osm reason
        /'[^']*'/,
        $.format_string,
      ),

    format_string: ($) =>
      choice(
        $._format_string,
        $._format_string_indented,
        $._format_raw_string,
        $._format_raw_string_indented,
      ),

    _format_string: ($) =>
      seq(
        'f"',
        repeat(
          choice("{{{{", $.interpolation, $.escape_sequence, /[^\\"{]+/, /\{/),
        ),
        '"',
      ),

    _format_string_indented: ($) =>
      seq(
        'f"""',
        repeat(
          choice(
            "{{{{",
            $.interpolation,
            $.escape_sequence,
            /[^\\"{]+/,
            /\{/,
            '"',
          ),
        ),
        '"""',
      ),

    _format_raw_string: ($) =>
      seq(
        "f'",
        repeat(choice("{{{{", $.interpolation, /[^'{]+/, /\{/)),
        "'",
      ),

    _format_raw_string_indented: ($) =>
      seq(
        "f'''",
        repeat(choice("{{{{", $.interpolation, /[^'{]+/, /\{/, "'")),
        "'''",
      ),

    _raw_string_indented: (_) => seq("'''", repeat(/.|\r?\n/), "'''"),
    _string: ($) => seq('"', repeat(choice($.escape_sequence, /[^\\"]+/)), '"'),
    _shell_expanded_string: ($) =>
      seq('x"', repeat(choice($.escape_sequence, /[^\\"]+/)), '"'),
    _shell_expanded_string_indented: ($) =>
      seq('x"""', repeat(choice($.escape_sequence, /[^\\"]+/, '"')), '"""'),
    _shell_expanded_raw_string_indented: (_) =>
      seq("x'''", repeat(/.|\r?\n/), "'''"),
    // We need try two separate munches so neither escape sequences nor
    // potential closing quotes get eaten.
    _string_indented: ($) =>
      seq('"""', repeat(choice($.escape_sequence, /[^\\"]+/, '"')), '"""'),

    escape_sequence: (_) => ESCAPE_SEQUENCE,

    _backticked: ($) => seq("`", optional($.command_body), "`"),
    _indented_backticked: ($) => seq("```", optional($.command_body), "```"),

    command_body: (_) => repeat1(/.|\r?\n/),

    // interpolation : '{{' expression '}}'
    interpolation: ($) => seq("{{", $.expression, "}}"),

    identifier: (_) => /[a-zA-Z_][a-zA-Z0-9_-]*/,

    // Numbers aren't allowed as values, but we capture them anyway as errors so
    // they don't mess up the whole syntax
    numeric_error: (_) => /\d+(\.\d*)?/,

    // `# ...` comment
    comment: (_) => token(prec(-1, /#([^\r\n]|\r+[^\r\n])*/)),
  },
});
