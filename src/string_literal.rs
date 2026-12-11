use super::*;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct StringLiteral {
  pub(crate) cooked: String,
  pub(crate) shell_expanded: bool,
}

impl StringLiteral {
  pub(crate) fn contents(text: &TextNode) -> Option<TextNode> {
    let (literal, kind) = Self::parse_with_kind(&text.value).ok()??;
    let width = u32::try_from(kind.delimiter().len()).ok()?;

    let mut range = text.range;
    range.start.character += width + u32::from(literal.shell_expanded);
    range.end.character -= width;

    Some(TextNode {
      range,
      value: literal.expand().ok()?,
    })
  }

  fn cook_string(text: &str) -> Option<String> {
    #[derive(PartialEq, Eq)]
    enum State {
      Backslash,
      BackslashCarriageReturn,
      Initial,
      Unicode,
      UnicodeValue { hex: String },
    }

    let mut cooked = String::new();

    let mut state = State::Initial;

    for c in text.chars() {
      match state {
        State::Initial => {
          if c == '\\' {
            state = State::Backslash;
          } else {
            cooked.push(c);
          }
        }
        State::Backslash if c == 'u' => {
          state = State::Unicode;
        }
        State::Backslash => {
          state = State::Initial;
          match c {
            'n' => cooked.push('\n'),
            'r' => cooked.push('\r'),
            't' => cooked.push('\t'),
            '\\' => cooked.push('\\'),
            '\n' => {}
            '\r' => state = State::BackslashCarriageReturn,
            '"' => cooked.push('"'),
            _ => return None,
          }
        }
        State::BackslashCarriageReturn => match c {
          '\n' => state = State::Initial,
          _ => return None,
        },
        State::Unicode => match c {
          '{' => {
            state = State::UnicodeValue { hex: String::new() };
          }
          _ => return None,
        },
        State::UnicodeValue { ref mut hex } => match c {
          '}' => {
            if hex.is_empty() {
              return None;
            }

            let codepoint = u32::from_str_radix(hex, 16).unwrap();

            cooked.push(char::from_u32(codepoint)?);

            state = State::Initial;
          }
          '0'..='9' | 'A'..='F' | 'a'..='f' => {
            hex.push(c);

            if hex.len() > 6 {
              return None;
            }
          }
          _ => return None,
        },
      }
    }

    match state {
      State::Initial => Some(cooked),
      _ => None,
    }
  }

  pub(crate) fn expand(self) -> Result<String> {
    Ok(if self.shell_expanded {
      shellexpand::full_with_context(
        &self.cooked,
        || env::home_dir()?.into_os_string().into_string().ok(),
        |name| env::var(name).map(Some),
      )?
      .into_owned()
    } else {
      self.cooked
    })
  }

  pub(crate) fn parse(source: &str) -> Result<Option<Self>> {
    Ok(Self::parse_with_kind(source)?.map(|(literal, _)| literal))
  }

  fn parse_with_kind(source: &str) -> Result<Option<(Self, StringKind)>> {
    let (shell_expanded, source) = source
      .strip_prefix('x')
      .map_or((false, source), |source| (true, source));

    let Some(kind) = StringKind::from_token_start(source) else {
      return Ok(None);
    };

    let delimiter = kind.delimiter();

    let Some(raw) = source
      .strip_prefix(delimiter)
      .and_then(|source| source.strip_suffix(delimiter))
    else {
      return Ok(None);
    };

    let uncooked = if kind.indented {
      Self::unindent(raw)
    } else {
      raw.to_owned()
    };

    let cooked = if kind.processes_escape_sequences() {
      Self::cook_string(&uncooked).ok_or(Error::InvalidStringEscape)?
    } else {
      uncooked
    };

    Ok(Some((
      Self {
        cooked,
        shell_expanded,
      },
      kind,
    )))
  }

  pub(crate) fn resolve_path(
    source: &str,
    base_uri: &lsp::Url,
  ) -> Result<Option<PathBuf>> {
    let Some(literal) = Self::parse(source)? else {
      return Ok(None);
    };

    let raw = literal.expand()?;

    if raw.is_empty() {
      return Err(Error::EmptyImportPath);
    }

    Ok(if let Some(rest) = raw.strip_prefix("~/") {
      env::home_dir().map(|home| home.join(rest))
    } else {
      base_uri
        .file_path()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join(raw)))
    })
  }

  fn unindent(source: &str) -> String {
    fn blank(line: &str) -> bool {
      line.trim_matches([' ', '\t', '\r', '\n']).is_empty()
    }

    fn common<'a>(left: &'a str, right: &str) -> &'a str {
      let length = left
        .bytes()
        .zip(right.bytes())
        .take_while(|(left, right)| left == right)
        .count();

      &left[..length]
    }

    fn indentation(line: &str) -> &str {
      &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
    }

    let lines = source.split_inclusive('\n').collect::<Vec<_>>();

    let common_indentation = lines
      .iter()
      .filter(|line| !blank(line))
      .copied()
      .map(indentation)
      .reduce(common)
      .unwrap_or("");

    let mut result = String::new();

    for (index, line) in lines.iter().enumerate() {
      let replacement =
        match (blank(line), index == 0, index == lines.len() - 1) {
          (true, false, false) if line.ends_with("\r\n") => "\r\n",
          (true, false, false) => "\n",
          (true, _, _) => "",
          (false, _, _) => &line[common_indentation.len()..],
        };

      result.push_str(replacement);
    }

    result
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn contents() {
    let text = TextNode {
      value: r#"x"""\u{66}oo""""#.into(),
      range: lsp::Range::at(0, 0, 0, 15),
    };

    assert_eq!(
      StringLiteral::contents(&text),
      Some(TextNode {
        value: "foo".into(),
        range: lsp::Range::at(0, 4, 0, 12),
      }),
    );
  }

  #[test]
  fn cook_string() {
    #[track_caller]
    fn case(source: &str, expected: Option<&str>) {
      assert_eq!(StringLiteral::cook_string(source).as_deref(), expected);
    }

    case("", Some(""));
    case(r#"foo\n\r\t\\\"bar"#, Some("foo\n\r\t\\\"bar"));
    case("foo\\\n  bar", Some("foo  bar"));
    case("foo\\\r\nbar", Some("foobar"));
    case(r"\q", None);
    case("\\\rfoo", None);
    case("\\", None);
    case("\\\r", None);
    case(r"\u", None);
    case(r"\u{000066}oo", Some("foo"));
    case(r"\u{0000066}", None);
    case(r"\u{+66}", None);
    case(r"\u{D800}", None);
    case(r"\u{66", None);
    case(r"\u66", None);
    case(r"\u{}", None);
  }

  #[test]
  fn parse() {
    #[track_caller]
    fn case(source: &str, expected: Option<&str>) {
      assert_eq!(
        StringLiteral::parse(source)
          .unwrap()
          .map(|StringLiteral { cooked, .. }| cooked)
          .as_deref(),
        expected,
      );
    }

    case("''", Some(""));
    case("'''foo'''", Some("foo"));
    case("'''  foo'''", Some("foo"));
    case("'''foo\n  bar'''", Some("foo\n  bar"));
    case("'''\u{2003}foo'''", Some("\u{2003}foo"));
    case("\"\"\"\n  foo\n  bar\n\"\"\"", Some("foo\nbar\n"));
    case("\"\"\"\n  foo\\\n  bar\n\"\"\"", Some("foobar\n"));
    case("'''\n  foo\\t\n  bar\n'''", Some("foo\\t\nbar\n"));
    case("''''''", Some(""));
    case("''' \n\t'''", Some(""));
    case("'''\n  foo\n \n  bar\n  '''", Some("foo\n\nbar\n"));
    case(
      "'''\n  foo\r\n \t\r\n  bar\r\n  '''",
      Some("foo\r\n\r\nbar\r\n"),
    );
    case("'''\n \tfoo\n  bar\n'''", Some("\tfoo\n bar\n"));
    case("", None);
    case("'", None);
    case("'foo\"", None);
    case("''''", None);
    case(r#""foo\"""#, Some("foo\""));
    case(r#""""foo"bar""""#, Some("foo\"bar"));
    case("'''foo'bar'''", Some("foo'bar"));
  }

  #[test]
  fn parses_shell_expanded_strings() {
    let literal = StringLiteral::parse("x'foo'").unwrap().unwrap();

    assert!(literal.shell_expanded);

    assert_eq!(literal.cooked, "foo");
  }
}
