use super::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
  pub attributes: Vec<Attribute>,
  pub body: Vec<TextNode>,
  pub content: String,
  pub dependencies: Vec<Dependency>,
  pub name: TextNode,
  pub parameters: Vec<Parameter>,
  pub range: lsp::Range,
  pub shebang: Option<TextNode>,
}

impl Recipe {
  pub(crate) fn body_lines(&self) -> impl Iterator<Item = RecipeLine<'_>> {
    self.body.iter().filter_map(RecipeLine::parse)
  }

  pub(crate) fn completion_item(&self) -> lsp::CompletionItem {
    lsp::CompletionItem {
      label: self.name.value.clone(),
      kind: Some(lsp::CompletionItemKind::FUNCTION),
      documentation: Some(lsp::Documentation::MarkupContent(
        lsp::MarkupContent {
          kind: lsp::MarkupKind::PlainText,
          value: self.content.clone(),
        },
      )),
      insert_text: Some(self.name.value.clone()),
      insert_text_format: Some(lsp::InsertTextFormat::PLAIN_TEXT),
      ..Default::default()
    }
  }

  pub(crate) fn from_node(node: &Node, document: &Document) -> Option<Self> {
    let name_node = node.find("recipe_header > identifier")?;

    let dependencies = node.find("recipe_header > dependencies").map_or_else(
      Vec::new,
      |dependencies_node| {
        let mut cursor = dependencies_node.walk();

        dependencies_node
          .children(&mut cursor)
          .scan(DependencyPhase::Prior, |phase, node| {
            if node.kind() == "&&" {
              *phase = DependencyPhase::Subsequent;
            }

            Some((node, *phase))
          })
          .filter(|(node, _)| node.kind() == "dependency")
          .filter_map(|(node, phase)| {
            Dependency::from_node(&node, document, phase)
          })
          .collect()
      },
    );

    let parameters = node.find("recipe_header > parameters").map_or_else(
      Vec::new,
      |parameters_node| {
        parameters_node
          .find_all("^parameter, ^variadic_parameter")
          .iter()
          .filter_map(|parameter_node| {
            Parameter::from_node(parameter_node, document)
          })
          .collect()
      },
    );

    let shebang =
      node
        .find("recipe_body > shebang")
        .map(|shebang_node| TextNode {
          range: document.get_range(&shebang_node),
          value: document.get_node_text(&shebang_node),
        });

    Some(Self {
      name: TextNode {
        range: document.get_range(&name_node),
        value: document.get_node_text(&name_node),
      },
      attributes: document.get_attributes(node),
      body: Self::parse_body(node, document),
      dependencies,
      content: document.get_node_text(node).trim().to_string(),
      parameters,
      range: document.get_range(node),
      shebang,
    })
  }

  fn has_required_parameters(&self) -> bool {
    self
      .parameters
      .iter()
      .any(|parameter| self.is_required(parameter))
  }

  pub(crate) fn is_option(&self, parameter: &str) -> bool {
    self
      .attributes
      .iter()
      .filter(|attribute| {
        attribute.arg_parameter().as_deref() == Some(parameter)
      })
      .any(|attribute| {
        attribute.keyword_argument("long").is_some()
          || attribute.keyword_argument("short").is_some()
      })
  }

  pub(crate) fn is_required(&self, parameter: &Parameter) -> bool {
    let attribute = self.attributes.iter().find(|attribute| {
      attribute.arg_parameter().as_deref() == Some(parameter.name.as_str())
    });

    let keyword =
      |name| attribute.and_then(|attribute| attribute.keyword_argument(name));

    let min = keyword("min")
      .and_then(AttributeArgument::literal)
      .and_then(|min| min.parse::<usize>().ok())
      .unwrap_or_default();

    let optional_variadic =
      parameter.kind == ParameterKind::Variadic(VariadicType::ZeroOrMore);

    parameter.default_value.is_none()
      && keyword("flag").is_none()
      && (!optional_variadic || min > 0)
  }

  /// Returns the nonblank body entries of `recipe` in source order.
  ///
  /// Entries split at `\n` outside interpolations, including escaped newlines.
  /// The separating `\n` is omitted; indentation, comments, shebangs, and
  /// newlines inside interpolations are preserved. Each entry includes its
  /// source range.
  ///
  /// Returns an empty vector if `recipe` has no body node.
  ///
  /// # Example
  ///
  /// ```
  /// use just_lsp::Document;
  ///
  /// let document = Document::from("foo:\n  {{'\nbar\n'}}\n\n  baz\n");
  ///
  /// let recipes = document.recipes();
  ///
  /// assert_eq!(
  ///   recipes[0]
  ///     .body
  ///     .iter()
  ///     .map(|line| line.value.as_str())
  ///     .collect::<Vec<_>>(),
  ///   ["  {{'\nbar\n'}}", "  baz"],
  /// );
  /// ```
  fn parse_body(recipe: &Node, document: &Document) -> Vec<TextNode> {
    let Some(node) = recipe.find("^recipe_body") else {
      return Vec::new();
    };

    let interpolations = node.find_all("interpolation");

    let offset = node.start_byte() - node.start_position().column;

    let ends = document
      .content
      .byte_slice(offset..node.end_byte())
      .bytes()
      .enumerate()
      .filter_map(|(index, byte)| (byte == b'\n').then_some(offset + index))
      .chain(once(node.end_byte()));

    let mut start = offset;

    let mut body = Vec::new();

    for end in ends {
      if interpolations
        .iter()
        .any(|node| node.byte_range().contains(&end))
      {
        continue;
      }

      let range = start..end;

      start = end + 1;

      let value = document.content.byte_slice(range.clone()).to_string();

      if value.trim().is_empty() {
        continue;
      }

      body.push(TextNode {
        value,
        range: lsp::Range {
          start: document.content.byte_to_lsp_position(range.start),
          end: document.content.byte_to_lsp_position(range.end),
        },
      });
    }

    body
  }

  #[must_use]
  pub fn run_arguments(
    &self,
    justfile: &lsp::Url,
    modules: &[String],
  ) -> Vec<Value> {
    let path = modules
      .iter()
      .map(String::as_str)
      .chain([self.name.value.as_str()])
      .collect::<Vec<_>>()
      .join("::");

    vec![
      Value::String(path),
      Value::String(justfile.to_string()),
      Value::Bool(self.has_required_parameters()),
    ]
  }

  #[must_use]
  pub fn runs_as_script(&self, default_script: bool) -> bool {
    if self.has_attribute("shell") {
      return false;
    }

    self.has_attribute("script") || self.shebang.is_some() || default_script
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn body_lines() {
    let recipe = Recipe {
      attributes: Vec::new(),
      body: vec![
        TextNode {
          value: "  foo \\".into(),
          range: lsp::Range::at(1, 0, 1, 7),
        },
        TextNode {
          value: " \t".into(),
          range: lsp::Range::at(2, 0, 2, 2),
        },
        TextNode {
          value: "\tbar".into(),
          range: lsp::Range::at(3, 0, 3, 4),
        },
      ],
      content: String::new(),
      dependencies: Vec::new(),
      name: TextNode::default(),
      parameters: Vec::new(),
      range: lsp::Range::default(),
      shebang: None,
    };

    assert_eq!(
      recipe
        .body_lines()
        .map(|line| (line.number, line.indent, line.kind, line.continues))
        .collect::<Vec<_>>(),
      [
        (1, "  ", IndentKind::Spaces, true),
        (3, "\t", IndentKind::Tabs, false),
      ],
    );
  }

  #[test]
  fn has_required_parameters() {
    #[track_caller]
    fn case(source: &str, expected: bool) {
      assert_eq!(
        Document::from(source).recipes()[0].has_required_parameters(),
        expected,
      );
    }

    case("foo bar:", true);
    case("foo bar='baz':", false);
    case("foo +bar:", true);
    case("foo *bar:", false);
    case("[arg('bar', long, flag)]\nfoo bar:", false);
    case("[arg('bar', long, min='1')]\nfoo *bar:", true);
  }

  #[test]
  fn runs_as_script() {
    #[track_caller]
    fn case(attributes: &[&str], shebang: bool, expected: [bool; 2]) {
      let recipe = Recipe {
        attributes: attributes
          .iter()
          .map(|name| Attribute {
            name: TextNode {
              value: (*name).into(),
              ..Default::default()
            },
            ..Default::default()
          })
          .collect(),
        body: Vec::new(),
        content: String::new(),
        dependencies: Vec::new(),
        name: TextNode::default(),
        parameters: Vec::new(),
        range: lsp::Range::default(),
        shebang: shebang.then(TextNode::default),
      };

      assert_eq!(
        [recipe.runs_as_script(false), recipe.runs_as_script(true)],
        expected,
      );
    }

    case(&[], false, [false, true]);
    case(&["script"], false, [true, true]);
    case(&[], true, [true, true]);
    case(&["shell"], false, [false, false]);
    case(&["shell", "script"], false, [false, false]);
    case(&["shell"], true, [false, false]);
  }
}
