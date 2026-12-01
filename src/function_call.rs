use super::*;

#[derive(Debug, PartialEq, Eq)]
pub struct FunctionCall {
  pub arguments: Vec<TextNode>,
  pub name: TextNode,
  pub range: lsp::Range,
}

impl FunctionCall {
  pub(crate) fn from_node(node: &Node, document: &Document) -> Option<Self> {
    let identifier_node = node.find("identifier")?;

    let arguments = node.find("sequence").map_or_default(|sequence| {
      sequence
        .find_all("^expression")
        .into_iter()
        .map(|argument_node| TextNode {
          range: document.get_range(&argument_node),
          value: document.get_node_text(&argument_node),
        })
        .collect::<Vec<_>>()
    });

    Some(Self {
      name: TextNode {
        range: document.get_range(&identifier_node),
        value: document.get_node_text(&identifier_node),
      },
      arguments,
      range: document.get_range(node),
    })
  }
}
