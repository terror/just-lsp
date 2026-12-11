use super::*;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attribute {
  pub arguments: Vec<AttributeArgument>,
  pub name: TextNode,
  pub range: lsp::Range,
  pub target: Option<AttributeTarget>,
}

impl Attribute {
  pub(crate) fn arg_parameter(&self) -> Option<String> {
    if self.name.value != "arg" {
      return None;
    }

    self.positional_arguments().next()?.string_value()
  }

  pub(crate) fn arg_parameter_reference(&self) -> Option<TextNode> {
    let value = self.arg_parameter()?;
    let argument = &self.positional_arguments().next()?.text;
    let source = &argument.value;
    let literal = source.strip_prefix('x').unwrap_or(source);
    let delimiter = StringKind::from_token_start(literal)?.delimiter();
    let width = u32::try_from(delimiter.len()).ok()?;

    let mut range = argument.range;
    range.start.character += width + u32::from(source.starts_with('x'));
    range.end.character -= width;

    Some(TextNode { range, value })
  }

  pub(crate) fn condition(&self) -> Option<bool> {
    match self.name.value.as_str() {
      "android" | "dragonfly" | "freebsd" | "linux" | "macos" | "netbsd"
      | "openbsd" | "windows" => Some(self.name.value == env::consts::OS),
      "unix" => Some(cfg!(unix)),
      _ => None,
    }
  }

  pub(crate) fn is_enabled(attributes: &[Self]) -> bool {
    attributes
      .iter()
      .filter_map(Self::condition)
      .reduce(|left, right| left || right)
      .unwrap_or(true)
  }

  pub(crate) fn keyword_argument(
    &self,
    name: &str,
  ) -> Option<&AttributeArgument> {
    self.arguments.iter().find(|argument| {
      matches!(argument, AttributeArgument::Keyword { name: keyword, .. } if keyword.value == name)
    })
  }

  pub(crate) fn positional_arguments(
    &self,
  ) -> impl Iterator<Item = &AttributeExpression> {
    self.arguments.iter().filter_map(|argument| match argument {
      AttributeArgument::Positional(expression) => Some(expression),
      AttributeArgument::Keyword { .. } => None,
    })
  }

  pub(crate) fn scope(&self, range: lsp::Range) -> Option<AttributeScope> {
    let Some(Builtin::Attribute { signature, .. }) =
      Builtin::attribute(&self.name.value)
    else {
      return None;
    };

    match self
      .arguments
      .iter()
      .find(|argument| argument.range().overlaps(range))?
    {
      AttributeArgument::Keyword { name, .. } => signature
        .keywords
        .iter()
        .find(|keyword| keyword.name == name.value)
        .map(|keyword| keyword.scope),
      AttributeArgument::Positional(_) => Some(signature.scope),
    }
  }
}
