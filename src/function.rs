use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
  pub attributes: Vec<Attribute>,
  pub body: String,
  pub content: String,
  pub name: TextNode,
  pub parameters: Vec<TextNode>,
  pub range: lsp::Range,
}

impl Function {
  pub(crate) fn completion_item(&self) -> lsp::CompletionItem {
    let parameters = self
      .parameters
      .iter()
      .map(|parameter| parameter.value.as_str())
      .collect::<Vec<_>>()
      .join(", ");

    lsp::CompletionItem {
      label: format!("{}({})", self.name.value, parameters),
      kind: Some(lsp::CompletionItemKind::FUNCTION),
      documentation: Some(lsp::Documentation::MarkupContent(
        lsp::MarkupContent {
          kind: lsp::MarkupKind::PlainText,
          value: self.content.clone(),
        },
      )),
      filter_text: Some(self.name.value.clone()),
      insert_text: Some(self.name.value.clone()),
      insert_text_format: Some(lsp::InsertTextFormat::PLAIN_TEXT),
      ..Default::default()
    }
  }

  pub(crate) fn from_node(node: &Node, document: &Document) -> Option<Self> {
    let name_node = node.child_by_field_name("name")?;

    let parameters = node.child_by_field_name("parameters").map_or_default(
      |parameters_node| {
        parameters_node
          .find_all("^identifier")
          .iter()
          .map(|parameter_node| TextNode {
            range: document.get_range(parameter_node),
            value: document.get_node_text(parameter_node),
          })
          .collect::<Vec<_>>()
      },
    );

    let body = node
      .child_by_field_name("body")
      .map_or_default(|body_node| document.get_node_text(&body_node));

    Some(Self {
      attributes: document.get_attributes(node),
      name: TextNode {
        range: document.get_range(&name_node),
        value: document.get_node_text(&name_node),
      },
      parameters,
      body,
      content: document.get_node_text(node).trim().to_string(),
      range: document.get_range(node),
    })
  }
}
