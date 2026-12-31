#[derive(Clone, Debug, PartialEq)]
pub(crate) enum GlobFragment {
  Literal(String),
  Star,
}
