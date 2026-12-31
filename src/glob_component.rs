use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct GlobComponent(Vec<GlobFragment>);

impl GlobComponent {
  pub(crate) fn is_match(&self, name: &str) -> bool {
    if name.starts_with('.')
      && matches!(self.0.first(), Some(GlobFragment::Star))
    {
      return false;
    }

    let mut rest = name;
    let mut star = false;

    for (i, fragment) in self.0.iter().enumerate() {
      match fragment {
        GlobFragment::Literal(literal) => {
          let last = i == self.0.len() - 1;

          if star && last {
            return rest.ends_with(literal.as_str());
          } else if star {
            let Some(index) = rest.find(literal.as_str()) else {
              return false;
            };

            rest = &rest[index + literal.len()..];
          } else {
            let Some(suffix) = rest.strip_prefix(literal.as_str()) else {
              return false;
            };

            rest = suffix;
          }

          star = false;
        }
        GlobFragment::Star => star = true,
      }
    }

    rest.is_empty() || star
  }

  pub(crate) fn literal(&self) -> Option<&str> {
    match self.0.as_slice() {
      [] => Some(""),
      [GlobFragment::Literal(literal)] => Some(literal),
      _ => None,
    }
  }

  pub(crate) fn parse(text: &str) -> Result<Self, GlobError> {
    let mut fragments = Vec::new();

    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
      match c {
        '*' if chars.peek() == Some(&'*') => return Err(GlobError::Recursive),
        '*' => fragments.push(GlobFragment::Star),
        '\\' => return Err(GlobError::Backslash),
        '?' | '[' | ']' | '{' | '}' => {
          return Err(GlobError::Reserved { character: c });
        }
        _ => {
          if let Some(GlobFragment::Literal(literal)) = fragments.last_mut() {
            literal.push(c);
          } else {
            fragments.push(GlobFragment::Literal(c.into()));
          }
        }
      }
    }

    Ok(Self(fragments))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn is_match() {
    #[track_caller]
    fn case(pattern: &str, name: &str, expected: bool) {
      assert_eq!(
        GlobComponent::parse(pattern).unwrap().is_match(name),
        expected,
      );
    }

    case("", "", true);
    case("", "foo", false);
    case("foo", "foo", true);
    case("foo", "foobar", false);
    case("*", "", true);
    case("*", "foo", true);
    case("*", ".foo", false);
    case("*.just", "foo.just", true);
    case("*.just", ".just", false);
    case("*.just", "foo.justfile", false);
    case(".*.just", ".foo.just", true);
    case("foo*", "foo", true);
    case("foo*", "foobar", true);
    case("foo*", "barfoo", false);
    case("foo*bar", "foobar", true);
    case("foo*bar", "foo.bar", true);
    case("foo*bar", "foobarbaz", false);
    case("a*a", "a", false);
    case("a*a", "aa", true);
    case("a*b*c", "abc", true);
    case("a*b*c", "a.b.b.c", true);
    case("a*b*c", "a.c", false);
    case("a*b*", "a.b.c", true);
    case("*b*", "abc", true);
    case("*b*", "ac", false);
  }
}
