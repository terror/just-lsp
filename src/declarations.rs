use super::*;

#[derive(Debug)]
pub(crate) struct Declarations<T> {
  all: Vec<Located<T>>,
  resolved: BTreeMap<String, usize>,
}

impl<T: Declaration> Declarations<T> {
  pub(crate) fn all(&self) -> &[Located<T>] {
    &self.all
  }

  pub(crate) fn get(&self, name: &str) -> Option<&Located<T>> {
    self.resolved.get(name).map(|index| &self.all[*index])
  }

  pub(crate) fn new(
    documents: &[ScopeDocument<&Document>],
    declarations: impl Fn(&Document) -> Vec<T>,
  ) -> Self {
    let mut all = Vec::new();
    let mut keys = Vec::new();

    for (order, document) in documents.iter().enumerate() {
      for declaration in declarations(document.document) {
        keys.push((
          declaration.is_enabled(),
          Reverse(document.load_depth),
          order,
          declaration.range().start,
        ));

        all.push(Located::new(document.document.uri.clone(), declaration));
      }
    }

    let mut groups = BTreeMap::<String, Vec<usize>>::new();

    for (index, declaration) in all.iter().enumerate() {
      groups
        .entry(declaration.name().value.clone())
        .or_default()
        .push(index);
    }

    let resolved = groups
      .into_iter()
      .filter_map(|(name, indices)| {
        Some((name, indices.into_iter().max_by_key(|index| keys[*index])?))
      })
      .collect();

    Self { all, resolved }
  }

  pub(crate) fn resolved(&self) -> impl Iterator<Item = &Located<T>> {
    self.resolved.values().map(|index| &self.all[*index])
  }
}
