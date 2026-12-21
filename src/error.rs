use super::*;

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("failed to parse configuration `{}`", path.display())]
  ConfigParse {
    path: PathBuf,
    source: toml::de::Error,
  },
  #[error("failed to read configuration `{}`", path.display())]
  ConfigRead { path: PathBuf, source: io::Error },
  #[error("Import path is empty")]
  EmptyImportPath,
  #[error("{0}")]
  Format(String),
  #[error("Failed to parse glob: {0}")]
  GlobParse(#[from] GlobError),
  #[error("Glob patterns cannot be shell-expanded strings")]
  GlobShellExpanded,
  #[error("document URI `{0}` is not a file URI")]
  InvalidDocumentUri(lsp::Url),
  #[error("Invalid escape sequence in string literal")]
  InvalidStringEscape,
  #[error(transparent)]
  Io(#[from] std::io::Error),
  #[error(transparent)]
  LanguageError(#[from] tree_sitter::LanguageError),
  #[error("tree-sitter failed to parse document")]
  Parse,
  #[error("Shell expansion failed: {0}")]
  ShellExpansion(#[from] shellexpand::LookupError<std::env::VarError>),
}
