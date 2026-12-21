#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum GlobError {
  #[error("`\\` is reserved, use `/` to separate path components")]
  Backslash,
  #[error("`.` after `*`")]
  CurrentDirectory,
  #[error("empty path component after `*/`")]
  EmptyComponent,
  #[error("`..` after `*`")]
  ParentDirectory,
  #[error("`**` is reserved")]
  Recursive,
  #[error("`{character}` is reserved")]
  Reserved { character: char },
}
