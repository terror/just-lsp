use super::*;

#[derive(Debug)]
pub(crate) struct SymbolTable {
  pub(crate) aliases: Vec<Located<Alias>>,
  pub(crate) functions: Declarations<Function>,
  pub(crate) modules: Vec<Located<ModuleDeclaration>>,
  pub(crate) recipes: Declarations<Recipe>,
  pub(crate) settings: Vec<Located<Setting>>,
  pub(crate) unexports: Vec<Located<Unexport>>,
  pub(crate) variables: Declarations<Variable>,
}

impl SymbolTable {
  fn declarations<T>(
    documents: &[ScopeDocument<&Document>],
    declarations: impl Fn(&Document) -> Vec<T>,
  ) -> Vec<Located<T>> {
    documents
      .iter()
      .flat_map(|document| {
        declarations(document.document)
          .into_iter()
          .map(|declaration| {
            Located::new(document.document.uri.clone(), declaration)
          })
      })
      .collect()
  }

  pub(crate) fn new(documents: &[ScopeDocument<&Document>]) -> Self {
    Self {
      aliases: Self::declarations(documents, Document::aliases),
      functions: Declarations::new(documents, Document::functions),
      modules: Self::declarations(documents, Document::modules),
      recipes: Declarations::new(documents, Document::recipes),
      settings: Self::declarations(documents, Document::settings),
      unexports: Self::declarations(documents, Document::unexports),
      variables: Declarations::new(documents, Document::variables),
    }
  }
}
