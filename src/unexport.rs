use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unexport {
  pub attributes: Vec<Attribute>,
  pub name: TextNode,
  pub range: lsp::Range,
}

impl Unexport {
  pub(crate) fn from_node(node: &Node, document: &Document) -> Option<Self> {
    let name_node = node.child_by_field_name("name")?;

    Some(Self {
      attributes: document.get_attributes(node),
      name: TextNode {
        range: document.get_range(&name_node),
        value: document.get_node_text(&name_node),
      },
      range: document.get_range(node),
    })
  }
}
