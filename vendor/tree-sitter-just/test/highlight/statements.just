#!/usr/bin/env just
# <- keyword.directive

foo := "abc"
# <- variable
#   ^^ operator
#      ^^^^^ string

bar := "abc" + 'def' + foo
# <- variable
#   ^^ operator
#      ^^^^^ string
#            ^ operator
#              ^^^^^ string
#                    ^ operator
#                      ^ variable

negated := !foo
# <- variable
#       ^^ operator
#          ^ operator
#           ^^^ variable

relative := "abc" / "def"
# <- variable
#        ^^ operator
#           ^^^^^ string
#                 ^ operator
#                   ^^^^^ string


absolute := / "abc"
# <- variable
#        ^^ operator
#           ^ operator
#             ^^^^^ string

combined := "foo" / os() / bar
# <- variable
#        ^^ operator
#           ^^^^^ string
#                 ^ operator
#                   ^^ function.call
#                      ^^ punctuation.bracket
#                        ^ operator
#                          ^^^ variable


# We can't really test multiline strings completely since check comments only
# apply to one line above, but should be okay here

foo0 := "a"
# <- variable
#    ^^ operator
#       ^^^ string

bar0 := "b
  c
"
# <- string

baz0 := "a\"\t"
# <- variable
#    ^ operator
#       ^^ string
#         ^^^^ string.escape
#             ^ string

foo1 := """a"""
# <- variable
#    ^^ operator
#       ^^^^^^^ string

bar1:= """b
  c
"""
# <- string

baz1 := """
abc \t
def \"
\""""
# <-  string.escape
# ^^^ string

foo2 := 'a'
# <- variable
#    ^^ operator
#       ^^^ string

bar2 := 'b
  c
'
# <- string

baz2 := 'a\"\t'
# <- variable
#    ^^ operator
#       ^^^ string

foo3 := '''a'''
# <- variable
#    ^^ operator
#       ^^^^^^^ string

bar3 := '''b
  c
'''
# <- string

baz3 := '''
  abc \t
  def \"
'''
# <- string

x1 := x"~/$FOO/${BAR}"
# <- variable
#  ^^ operator
#     ^^^^^^^^^^^^^^^^ string

x2 := x'~/foo'
# <- variable
#  ^^ operator
#     ^^^^^^^^ string

foo4 := `echo hi`
bar4 := `echo hi
  echo bye
`

foo5 := ```echo hi```
# <- variable
#    ^^ operator

# FIXME
#       $$$ punctuation.special
#                 $$$ punctuation.special

bar5 := ```
echo bye  
```
# FIXME
# <$ punctuation.special

foo_if := if foo == "x" { "val" } else if "1" != "2" { env("val") } else { bar }
# <- variable
#      ^^ operator
#         ^^ keyword.conditional
#            ^^^ variable
#                ^^ operator
#                   ^^^ string
#                       ^ punctuation.bracket
#                         ^^^^^ string
#                               ^ punctuation.bracket
#                                 ^^^^ keyword.conditional
#                                      ^^ keyword.conditional
#                                         ^^^ string
#                                             ^^ operator
#                                                ^^^ string
#                                                    ^ punctuation.bracket
#                                                      ^^^ function.call
#                                                         ^ punctuation.bracket
#                                                           ^^^^^ string
#                                                                 ^ punctuation.bracket
#                                                                    ^^^^ keyword.conditional
#                                                                          ^^^ variable

foo_fn := env("abc", foo)
# <- variable
#      ^^ operator
#         ^^^ function.call
#            ^ punctuation.bracket
#             ^^^^ string
#                  ^ punctuation.delimiter
#                    ^^^ variable
#                       ^ punctuation.bracket

export fooexp := "abc"
# <- keyword.import
#      ^^^^^^ variable
#             ^^ operator
#                 ^^^^ string

import? 'baz.just'
# <- keyword.import
#     ^ operator
#       ^^^^^^^^^^ string

mod? foomod
# <- module
#  ^ operator
#    ^^^^^^ module

mod barmod 'recipes.just'
# <- module
#   ^^^^^^ module
#           ^^^^^ string

mod? qux "PATH"
# <- module
#  ^ operator
#    ^^^ module
#        ^^^^^ string

set dotenv-load
set fallback := false
set tempdir := "/tmp/just"
set shell := ["powershell.exe", "-c"]

# comment
# <- comment

foo_cmt := bar # + baz
# <- variable
#              ^ comment

# FIXME: the RHS string should parse as an injection, if we ever have a way to test that
foo_re := if ".JUSTFILE" =~ '(?i)\.?just(?:file)?' { "match" } else { "mismatch" }
# <- variable
#      ^^ operator
#         ^^ keyword.conditional
#            ^^^^^^^^^^^ string
#                        ^^ operator
#                           ^^^^^^^^^^^^^^^^^^^^^^ string
#                                                  ^ punctuation.bracket
#                                                            ^ punctuation.bracket
#                                                              ^^^^ keyword.conditional
#                                                                   ^ punctuation.bracket
#                                                                     ^^^^^^^^^ string
#                                                                                ^ punctuation.bracket

foo_not_re := if ".JUSTFILE" !~ '^makefile$' { "mismatch" } else { "match" }
# <- variable
#          ^^ operator
#             ^^ keyword.conditional
#                ^^^^^^^^^^^ string
#                            ^^ operator
#                               ^^^^^^^^^^^^^ string
