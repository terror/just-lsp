use super::*;

#[derive(Debug, PartialEq)]
pub struct Alias {
  pub attributes: Vec<Attribute>,
  pub name: TextNode,
  pub range: lsp::Range,
  pub value: Namepath,
}

impl Alias {
  pub(crate) fn from_node(node: &Node, document: &Document) -> Option<Self> {
    let (name_node, value_node) = (
      node.child_by_field_name("left")?,
      node.child_by_field_name("right")?,
    );

    Some(Self {
      attributes: document.get_attributes(node),
      name: TextNode {
        range: document.get_range(&name_node),
        value: document.get_node_text(&name_node),
      },
      value: Namepath::from_node(&value_node, document),
      range: document.get_range(node),
    })
  }
}
