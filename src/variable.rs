use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variable {
  pub attributes: Vec<Attribute>,
  pub content: String,
  pub eager: bool,
  pub export: bool,
  pub name: TextNode,
  pub range: lsp::Range,
}

impl Variable {
  pub(crate) fn completion_item(&self) -> lsp::CompletionItem {
    lsp::CompletionItem {
      label: self.name.value.clone(),
      kind: Some(lsp::CompletionItemKind::VARIABLE),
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
    let identifier_node = node.child_by_field_name("left")?;

    let attribute_node = node
      .parent()
      .filter(|parent| matches!(parent.kind(), "eager" | "export"))
      .unwrap_or(*node);

    Some(Self {
      attributes: document.get_attributes(&attribute_node),
      name: TextNode {
        range: document.get_range(&identifier_node),
        value: document.get_node_text(&identifier_node),
      },
      eager: identifier_node.get_parent("eager").is_some(),
      export: identifier_node.get_parent("export").is_some(),
      content: document.get_node_text(node).trim().to_string(),
      range: document.get_range(node),
    })
  }
}
