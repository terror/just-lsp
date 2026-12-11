use super::*;

#[derive(Debug, Default)]
pub struct Workspace {
  config: Config,
  documents: DocumentStore,
  project_configs: HashMap<lsp::Url, Option<Config>>,
  projects: HashMap<lsp::Url, Project>,
  settings: Config,
}

impl Workspace {
  #[must_use]
  fn affected_roots(&self, uri: &lsp::Url) -> HashSet<lsp::Url> {
    self
      .projects
      .iter()
      .filter(|(_, project)| project.contains(uri))
      .map(|(root, _)| root.clone())
      .collect()
  }

  fn analyze(
    &self,
    document: &Document,
    projects: &[&Project],
  ) -> Vec<Diagnostic> {
    Diagnostic::merge(
      Self::contexts(projects, &document.uri)
        .into_iter()
        .map(|(project, module)| {
          let Some(config) = self
            .project_configs
            .get(&project.root)
            .and_then(Option::as_ref)
          else {
            return Vec::new();
          };

          let analyzer = Analyzer {
            config: Some(&self.config().merge(config)),
            view: ModuleView::new(
              document,
              ModuleContext {
                documents: &self.documents,
                module,
                project,
              },
            ),
          };

          analyzer.analyze()
        })
        .collect(),
    )
  }

  /// Applies the client's changes to an open document and rebuilds the
  /// projects that contain it.
  ///
  /// Changes are applied as described in [`Document::apply_change`]. Each
  /// project that loads the document, or would load it as an import or module
  /// file, is then rebuilt so its imports and modules reflect the new
  /// contents. Projects with no open documents are dropped, and closed
  /// documents that no remaining project loads are evicted.
  ///
  /// Each rebuilt project's `just-lsp.toml` is read again. If it cannot be read
  /// or parsed, the error is returned after every project has been rebuilt,
  /// and that project produces no diagnostics until its configuration is
  /// fixed.
  ///
  /// Returns `false`, without making changes, if the document is not open.
  ///
  /// # Errors
  ///
  /// Returns an [`Error`] if the changes cannot be applied, or if a rebuilt
  /// project's root document cannot be loaded or its `just-lsp.toml` cannot
  /// be read or parsed.
  ///
  /// # Panics
  ///
  /// Panics if a change's start position is after its end position after
  /// conversion to character offsets.
  ///
  /// # Example
  ///
  /// ```
  /// use {
  ///   just_lsp::Workspace,
  ///   tower_lsp::lsp_types::{
  ///     DidChangeTextDocumentParams, DidOpenTextDocumentParams,
  ///     TextDocumentContentChangeEvent, TextDocumentItem, Url,
  ///     VersionedTextDocumentIdentifier,
  ///   },
  /// };
  ///
  /// let directory = tempfile::tempdir().unwrap();
  ///
  /// let uri = Url::from_file_path(directory.path().join("justfile")).unwrap();
  ///
  /// let mut workspace = Workspace::default();
  ///
  /// workspace
  ///   .open(DidOpenTextDocumentParams {
  ///     text_document: TextDocumentItem::new(
  ///       uri.clone(),
  ///       "just".into(),
  ///       1,
  ///       "foo:\n".into(),
  ///     ),
  ///   })
  ///   .unwrap();
  ///
  /// let changed = workspace
  ///   .change(DidChangeTextDocumentParams {
  ///     text_document: VersionedTextDocumentIdentifier::new(uri.clone(), 2),
  ///     content_changes: vec![TextDocumentContentChangeEvent {
  ///       range: None,
  ///       range_length: None,
  ///       text: "foo: bar\n".into(),
  ///     }],
  ///   })
  ///   .unwrap();
  ///
  /// assert!(changed);
  ///
  /// assert_eq!(
  ///   workspace.document_diagnostics(&uri)[0].message,
  ///   "Recipe `bar` not found",
  /// );
  /// ```
  pub fn change(
    &mut self,
    params: lsp::DidChangeTextDocumentParams,
  ) -> Result<bool> {
    let uri = &params.text_document.uri;

    if !self.documents.is_open(uri) {
      return Ok(false);
    }

    let roots = self.affected_roots(uri);

    self.documents.change(params)?;

    self.load_projects(roots, false)?;

    Ok(true)
  }

  /// Closes a document and rebuilds the projects that contain it.
  ///
  /// The document's contents are read from disk again, discarding unsaved
  /// changes. If the file cannot be read, the document is removed along with
  /// the project rooted at it. The projects that contain the document are then
  /// rebuilt as described in [`Workspace::change`], so the document is evicted
  /// if no project with open documents still loads it.
  ///
  /// Returns `false`, without making changes, if the document is not open.
  ///
  /// # Errors
  ///
  /// Returns an [`Error`] if a rebuilt project's root document cannot be
  /// loaded or its `just-lsp.toml` cannot be read or parsed.
  ///
  /// # Example
  ///
  /// ```
  /// use {
  ///   just_lsp::Workspace,
  ///   tower_lsp::lsp_types::{
  ///     DidCloseTextDocumentParams, DidOpenTextDocumentParams,
  ///     TextDocumentIdentifier, TextDocumentItem, Url,
  ///   },
  /// };
  ///
  /// let directory = tempfile::tempdir().unwrap();
  ///
  /// let uri = Url::from_file_path(directory.path().join("justfile")).unwrap();
  ///
  /// let mut workspace = Workspace::default();
  ///
  /// workspace
  ///   .open(DidOpenTextDocumentParams {
  ///     text_document: TextDocumentItem::new(
  ///       uri.clone(),
  ///       "just".into(),
  ///       1,
  ///       "foo:\n".into(),
  ///     ),
  ///   })
  ///   .unwrap();
  ///
  /// let params = DidCloseTextDocumentParams {
  ///   text_document: TextDocumentIdentifier::new(uri.clone()),
  /// };
  ///
  /// assert!(workspace.close(&params).unwrap());
  /// assert!(workspace.open_document(&uri).is_none());
  /// assert!(!workspace.close(&params).unwrap());
  /// ```
  pub fn close(
    &mut self,
    params: &lsp::DidCloseTextDocumentParams,
  ) -> Result<bool> {
    let uri = &params.text_document.uri;

    let mut roots = self.affected_roots(uri);

    if !self.documents.close(params) {
      return Ok(false);
    }

    if self.documents.get(uri).is_none() {
      self.projects.remove(uri);
      roots.remove(uri);
    }

    self.load_projects(roots, false)?;

    Ok(true)
  }

  #[must_use]
  pub fn completions(
    &self,
    uri: &lsp::Url,
  ) -> Option<Vec<lsp::CompletionItem>> {
    let mut completion_items =
      Self::union(self.views(uri).iter().map(ModuleView::completion_items))?;

    completion_items
      .extend(BUILTINS.iter().flat_map(Builtin::completion_items));

    Some(completion_items)
  }

  fn config(&self) -> Config {
    self.config.merge(&self.settings)
  }

  fn contexts<'a>(
    projects: &[&'a Project],
    uri: &lsp::Url,
  ) -> Vec<(&'a Project, &'a Module)> {
    projects
      .iter()
      .flat_map(|project| {
        project
          .modules_containing(uri)
          .into_iter()
          .map(move |module| (*project, module))
      })
      .collect()
  }

  #[must_use]
  pub fn definition(
    &self,
    uri: &lsp::Url,
    position: lsp::Position,
  ) -> Option<lsp::Location> {
    if let Some(target) = self
      .projects
      .get(uri)
      .and_then(|project| project.target(project.dependency_at(uri, position)?))
    {
      return Some(lsp::Location::new(target.clone(), lsp::Range::default()));
    }

    let identifier = self.identifier(uri, position)?;

    self
      .resolvers(uri)
      .find_map(|resolver| resolver.resolve_identifier_definition(&identifier))
  }

  #[must_use]
  pub fn diagnostics(&self) -> BTreeMap<lsp::Url, Vec<Diagnostic>> {
    let projects = self.root_projects();

    projects
      .iter()
      .filter(|project| {
        self
          .project_configs
          .get(&project.root)
          .is_some_and(Option::is_some)
      })
      .flat_map(|project| project.modules.values())
      .flat_map(|module| module.import_scope.documents())
      .map(|document| &document.document)
      .collect::<BTreeSet<_>>()
      .into_iter()
      .filter_map(|uri| self.documents.get(uri))
      .map(|document| (document.uri.clone(), self.analyze(document, &projects)))
      .collect()
  }

  #[must_use]
  pub fn document(&self, uri: &lsp::Url) -> Option<&Document> {
    self.documents.get(uri)
  }

  #[must_use]
  pub fn document_config(&self, uri: &lsp::Url) -> Option<Config> {
    Self::contexts(&self.root_projects(), uri)
      .first()
      .map_or_else(
        || Some(self.config()),
        |(project, _)| {
          self
            .project_configs
            .get(&project.root)
            .and_then(Option::as_ref)
            .map(|config| self.config().merge(config))
        },
      )
  }

  #[must_use]
  pub fn document_diagnostics(&self, uri: &lsp::Url) -> Vec<Diagnostic> {
    self.documents.get(uri).map_or_else(Vec::new, |document| {
      self.analyze(document, &self.root_projects())
    })
  }

  #[must_use]
  pub fn document_symbols(
    &self,
    uri: &lsp::Url,
  ) -> Option<Vec<lsp::DocumentSymbol>> {
    let document = self.documents.get(uri)?;

    let mut symbols = Vec::new();

    for recipe in document.recipes() {
      #[allow(deprecated)]
      symbols.push(lsp::DocumentSymbol {
        name: recipe.name.value,
        detail: None,
        kind: lsp::SymbolKind::FUNCTION,
        tags: None,
        deprecated: None,
        range: recipe.range,
        selection_range: recipe.name.range,
        children: None,
      });
    }

    for alias in document.aliases() {
      #[allow(deprecated)]
      symbols.push(lsp::DocumentSymbol {
        name: alias.name.value,
        detail: Some(format!("alias for {}", alias.value)),
        kind: lsp::SymbolKind::FUNCTION,
        tags: None,
        deprecated: None,
        range: alias.range,
        selection_range: alias.name.range,
        children: None,
      });
    }

    for variable in document.variables() {
      #[allow(deprecated)]
      symbols.push(lsp::DocumentSymbol {
        name: variable.name.value,
        detail: None,
        kind: lsp::SymbolKind::VARIABLE,
        tags: None,
        deprecated: None,
        range: variable.range,
        selection_range: variable.name.range,
        children: None,
      });
    }

    for function in document.functions() {
      let parameters = function
        .parameters
        .iter()
        .map(|parameter| parameter.value.as_str())
        .collect::<Vec<_>>()
        .join(", ");

      #[allow(deprecated)]
      symbols.push(lsp::DocumentSymbol {
        name: function.name.value,
        detail: Some(format!("({parameters})")),
        kind: lsp::SymbolKind::FUNCTION,
        tags: None,
        deprecated: None,
        range: function.range,
        selection_range: function.name.range,
        children: None,
      });
    }

    for setting in document.settings() {
      #[allow(deprecated)]
      symbols.push(lsp::DocumentSymbol {
        name: setting.name.value,
        detail: Some(setting.kind.to_string()),
        kind: lsp::SymbolKind::PROPERTY,
        tags: None,
        deprecated: None,
        range: setting.range,
        selection_range: setting.range,
        children: None,
      });
    }

    symbols.sort_by_key(|s| s.range.start);

    Some(symbols)
  }

  #[must_use]
  pub fn folding_ranges(
    &self,
    uri: &lsp::Url,
  ) -> Option<Vec<lsp::FoldingRange>> {
    let document = self.documents.get_open(uri)?;

    Some(
      document
        .recipes()
        .into_iter()
        .map(|recipe| lsp::FoldingRange {
          start_line: recipe.range.start.line,
          end_line: recipe
            .range
            .end
            .line
            .saturating_sub(1)
            .max(recipe.range.start.line),
          kind: Some(lsp::FoldingRangeKind::Region),
          ..Default::default()
        })
        .collect(),
    )
  }

  #[must_use]
  pub fn highlights(
    &self,
    uri: &lsp::Url,
    position: lsp::Position,
  ) -> Option<Vec<lsp::DocumentHighlight>> {
    Some(
      self
        .references(uri, position, true)?
        .into_iter()
        .filter(|location| location.uri == *uri)
        .map(|location| lsp::DocumentHighlight {
          range: location.range,
          kind: Some(lsp::DocumentHighlightKind::TEXT),
        })
        .collect(),
    )
  }

  #[must_use]
  pub fn hover(
    &self,
    uri: &lsp::Url,
    position: lsp::Position,
  ) -> Option<lsp::Hover> {
    let identifier = self.identifier(uri, position)?;

    self
      .resolvers(uri)
      .find_map(|resolver| resolver.resolve_identifier_hover(&identifier))
  }

  fn identifier(
    &self,
    uri: &lsp::Url,
    position: lsp::Position,
  ) -> Option<Node<'_>> {
    self
      .documents
      .get_open(uri)?
      .node_at_position(position)
      .filter(|node| node.kind() == "identifier")
  }

  #[must_use]
  pub fn links(&self, uri: &lsp::Url) -> Option<Vec<lsp::DocumentLink>> {
    self.documents.get_open(uri)?;

    Some(
      self
        .projects
        .get(uri)
        .into_iter()
        .flat_map(|project| {
          project.dependencies(uri).filter_map(|dependency| {
            let target = project.target(dependency)?;

            Some(lsp::DocumentLink {
              range: dependency.location,
              target: Some(target.clone()),
              tooltip: target
                .file_path()
                .ok()
                .map(|path| path.display().to_string()),
              data: None,
            })
          })
        })
        .collect(),
    )
  }

  /// Loads the project rooted at `root`, along with its imports and modules.
  ///
  /// Documents that are already loaded are reused, and the rest are read from
  /// disk. Unlike projects loaded by [`Workspace::open`], the project is
  /// retained even if none of its documents are open, so its documents are
  /// included in [`Workspace::diagnostics`]. It is dropped the next time
  /// projects are rebuilt if it still has no open documents.
  ///
  /// The project's `just-lsp.toml` is read from the nearest ancestor
  /// directory of `root`. If it cannot be read or parsed, the error is
  /// returned after the project has been loaded, and the project produces no
  /// diagnostics until its configuration is fixed.
  ///
  /// # Errors
  ///
  /// Returns an [`Error`] if `root` is not a `file` URL, its document cannot
  /// be read or parsed, or its `just-lsp.toml` cannot be read or parsed.
  ///
  /// # Example
  ///
  /// ```
  /// use {just_lsp::Workspace, tower_lsp::lsp_types::Url};
  ///
  /// let directory = tempfile::tempdir().unwrap();
  ///
  /// let path = directory.path().join("justfile");
  ///
  /// std::fs::write(&path, "foo: bar\n").unwrap();
  ///
  /// let uri = Url::from_file_path(path).unwrap();
  ///
  /// let mut workspace = Workspace::default();
  ///
  /// workspace.load_project(uri.clone()).unwrap();
  ///
  /// assert_eq!(
  ///   workspace.diagnostics()[&uri][0].message,
  ///   "Recipe `bar` not found",
  /// );
  /// ```
  pub fn load_project(&mut self, root: lsp::Url) -> Result {
    self.load_projects([root], true)
  }

  /// # Errors
  ///
  /// Returns an [`Error`] if a project root cannot be loaded.
  fn load_projects(
    &mut self,
    roots: impl IntoIterator<Item = lsp::Url>,
    retain_closed: bool,
  ) -> Result {
    let roots = roots.into_iter().collect::<HashSet<_>>();

    let projects = roots
      .iter()
      .map(|root| {
        let project = ProjectLoader::load(&mut self.documents, root)?;

        Ok((root.clone(), project))
      })
      .collect::<Result<HashMap<_, _>>>()?;

    self.projects.extend(projects);

    if !retain_closed {
      self.projects.retain(|_, project| {
        project.modules.values().any(|module| {
          module
            .import_scope
            .documents()
            .iter()
            .any(|document| self.documents.is_open(&document.document))
        })
      });

      self.documents.retain_closed(|uri| {
        self.projects.values().any(|project| project.loads(uri))
      });
    }

    let active = self
      .root_projects()
      .into_iter()
      .map(|project| project.root.clone())
      .collect::<BTreeSet<_>>();

    self.project_configs.retain(|root, _| active.contains(root));

    let errors = active
      .into_iter()
      .filter_map(|root| {
        if !roots.contains(&root) && self.project_configs.contains_key(&root) {
          return None;
        }

        let config = if let Ok(path) = root.file_path() {
          Config::find(&path)
        } else {
          Ok(Config::default())
        };

        let (config, error) = match config {
          Ok(config) => (Some(config), None),
          Err(error) => (None, Some(error)),
        };

        self.project_configs.insert(root, config);

        error
      })
      .collect::<Vec<_>>();

    errors.into_iter().next().map_or(Ok(()), Err)
  }

  /// Opens a document and rebuilds the projects that contain it.
  ///
  /// The document replaces any document already loaded with the same URI, and
  /// becomes the root of its own project. If no loaded project contains the
  /// document, its directory and then each ancestor directory are searched for
  /// a justfile whose project imports the document or loads it as a module,
  /// and the nearest such project is loaded too, so the document is analyzed
  /// in the context of the justfile that uses it. Projects are then rebuilt as
  /// described in [`Workspace::change`].
  ///
  /// # Errors
  ///
  /// Returns an [`Error`] if the document cannot be parsed, or if a rebuilt
  /// project's root document cannot be loaded or its `just-lsp.toml` cannot
  /// be read or parsed.
  ///
  /// # Example
  ///
  /// ```
  /// use {
  ///   just_lsp::Workspace,
  ///   tower_lsp::lsp_types::{
  ///     DidOpenTextDocumentParams, TextDocumentItem, Url,
  ///   },
  /// };
  ///
  /// let directory = tempfile::tempdir().unwrap();
  ///
  /// let uri = Url::from_file_path(directory.path().join("justfile")).unwrap();
  ///
  /// let mut workspace = Workspace::default();
  ///
  /// workspace
  ///   .open(DidOpenTextDocumentParams {
  ///     text_document: TextDocumentItem::new(
  ///       uri.clone(),
  ///       "just".into(),
  ///       1,
  ///       "foo: bar\n".into(),
  ///     ),
  ///   })
  ///   .unwrap();
  ///
  /// assert_eq!(
  ///   workspace.document_diagnostics(&uri)[0].message,
  ///   "Recipe `bar` not found",
  /// );
  /// ```
  pub fn open(&mut self, params: lsp::DidOpenTextDocumentParams) -> Result {
    let uri = params.text_document.uri.clone();

    let mut roots = self.affected_roots(&uri);

    self.documents.open(params)?;

    if roots.is_empty() {
      roots.extend(self.parent_root(&uri));
    }

    roots.insert(uri);

    self.load_projects(roots, false)
  }

  #[must_use]
  pub fn open_document(&self, uri: &lsp::Url) -> Option<&Document> {
    self.documents.get_open(uri)
  }

  fn parent_root(&mut self, uri: &lsp::Url) -> Option<lsp::Url> {
    let path = uri.file_path().ok()?;

    for directory in path.ancestors().skip(1) {
      for justfile in self.documents.filesystem().justfiles(directory) {
        if justfile == path {
          continue;
        }

        let Some(root) = lsp::Url::from_path(&justfile) else {
          continue;
        };

        if ProjectLoader::load(&mut self.documents, &root)
          .is_ok_and(|project| project.loads(uri))
        {
          return Some(root);
        }
      }
    }

    None
  }

  #[must_use]
  pub fn prepare_rename(
    &self,
    uri: &lsp::Url,
    position: lsp::Position,
  ) -> Option<lsp::PrepareRenameResponse> {
    let document = self.documents.get_open(uri)?;

    let identifier = self.identifier(uri, position)?;

    self
      .resolvers(uri)
      .any(|resolver| {
        resolver
          .resolve_symbol(&identifier)
          .is_some_and(|symbol| symbol.is_renameable())
      })
      .then(|| lsp::PrepareRenameResponse::RangeWithPlaceholder {
        range: document.get_range(&identifier),
        placeholder: document.get_node_text(&identifier),
      })
  }

  #[must_use]
  pub fn references(
    &self,
    uri: &lsp::Url,
    position: lsp::Position,
    include_declaration: bool,
  ) -> Option<Vec<lsp::Location>> {
    let document = self.open_document(uri)?;
    let identifier = self.identifier(uri, position)?;
    let projects = self.root_projects();

    let definition = |resolver: &Resolver, node: &Node| {
      resolver.resolve_symbol(node)?.definition()
    };

    let mut imports = Vec::new();
    let mut targets = Vec::new();

    for view in self.views_for(document, &projects) {
      let resolver = Resolver::new(view);

      match definition(&resolver, &identifier) {
        Some(location) if location.uri != *uri => {
          if !identifier.is_declaration() && !imports.contains(&location) {
            imports.push(location);
          }
        }
        _ => targets.push((resolver, identifier)),
      }
    }

    for location in imports {
      let Some(document) = self.document(&location.uri) else {
        continue;
      };

      let Some(declaration) = document.node_at_position(location.range.start)
      else {
        continue;
      };

      for view in self.views_for(document, &projects) {
        let resolver = Resolver::new(view);

        if definition(&resolver, &declaration).as_ref() == Some(&location) {
          targets.push((resolver, declaration));
        }
      }
    }

    Self::union(targets.into_iter().map(|(resolver, target)| {
      resolver.resolve_identifier_references(&target, include_declaration)
    }))
  }

  /// Reloads documents that changed on disk and rebuilds the projects that
  /// contain them.
  ///
  /// Closed documents in `uris` are evicted and read from disk again when a
  /// project loads them, while open documents keep their editor contents.
  /// Each project that contains one of `uris` is rebuilt as described in
  /// [`Workspace::change`], and a project whose root document can no longer
  /// be loaded is removed. If any of `uris` is a `just-lsp.toml` file, the
  /// configuration of every project is read again.
  ///
  /// Returns `false`, without making changes, if no project contains any of
  /// `uris` and none of them is a `just-lsp.toml` file.
  ///
  /// # Errors
  ///
  /// Returns an [`Error`] if a rebuilt project's `just-lsp.toml` cannot be
  /// read or parsed.
  ///
  /// # Example
  ///
  /// ```
  /// use {
  ///   just_lsp::Workspace,
  ///   tower_lsp::lsp_types::{
  ///     DidOpenTextDocumentParams, TextDocumentItem, Url,
  ///   },
  /// };
  ///
  /// let directory = tempfile::tempdir().unwrap();
  ///
  /// let path = directory.path().join("foo.just");
  ///
  /// std::fs::write(&path, "bar:\n").unwrap();
  ///
  /// let uri = Url::from_file_path(directory.path().join("justfile")).unwrap();
  ///
  /// let mut workspace = Workspace::default();
  ///
  /// workspace
  ///   .open(DidOpenTextDocumentParams {
  ///     text_document: TextDocumentItem::new(
  ///       uri.clone(),
  ///       "just".into(),
  ///       1,
  ///       "import 'foo.just'\n\nfoo: bar\n".into(),
  ///     ),
  ///   })
  ///   .unwrap();
  ///
  /// assert!(workspace.document_diagnostics(&uri).is_empty());
  ///
  /// std::fs::write(&path, "qux:\n").unwrap();
  ///
  /// let changed = workspace
  ///   .reload(&[Url::from_file_path(&path).unwrap()])
  ///   .unwrap();
  ///
  /// assert!(changed);
  ///
  /// assert_eq!(
  ///   workspace.document_diagnostics(&uri)[0].message,
  ///   "Recipe `bar` not found",
  /// );
  /// ```
  pub fn reload(&mut self, uris: &[lsp::Url]) -> Result<bool> {
    let configs = uris.iter().any(|uri| {
      uri
        .file_path()
        .is_ok_and(|path| path.ends_with("just-lsp.toml"))
    });

    let roots = uris
      .iter()
      .flat_map(|uri| self.affected_roots(uri))
      .collect::<HashSet<_>>();

    if !configs && roots.is_empty() {
      return Ok(false);
    }

    if configs {
      self.project_configs.clear();
    }

    for uri in uris {
      self.documents.evict(uri);
    }

    let (roots, missing) = roots
      .into_iter()
      .partition::<HashSet<_>, _>(|root| self.documents.load(root).is_ok());

    for root in missing {
      self.projects.remove(&root);
    }

    self.load_projects(roots, false)?;

    Ok(true)
  }

  #[must_use]
  pub fn rename(
    &self,
    uri: &lsp::Url,
    position: lsp::Position,
    new_name: &str,
  ) -> Option<lsp::WorkspaceEdit> {
    self.prepare_rename(uri, position)?;

    let mut changes = HashMap::<lsp::Url, Vec<lsp::TextEdit>>::new();

    for location in self.references(uri, position, true)? {
      changes
        .entry(location.uri)
        .or_default()
        .push(lsp::TextEdit {
          range: location.range,
          new_text: new_name.to_owned(),
        });
    }

    Some(lsp::WorkspaceEdit {
      changes: Some(changes),
      ..Default::default()
    })
  }

  fn resolvers(&self, uri: &lsp::Url) -> impl Iterator<Item = Resolver<'_>> {
    self.views(uri).into_iter().map(Resolver::new)
  }

  fn root_projects(&self) -> Vec<&Project> {
    let mut projects = self
      .projects
      .values()
      .filter(|project| {
        !self.projects.values().any(|other| {
          other.root != project.root
            && !other.modules_containing(&project.root).is_empty()
            && (project.modules_containing(&other.root).is_empty()
              || other.root < project.root)
        })
      })
      .collect::<Vec<_>>();

    projects.sort_by_key(|project| &project.root);

    projects
  }

  #[must_use]
  pub fn run_context(&self, uri: &lsp::Url) -> (lsp::Url, Vec<String>) {
    let contexts = Self::contexts(&self.root_projects(), uri);

    contexts
      .iter()
      .find(|(project, module)| {
        project
          .modules
          .get(uri)
          .is_some_and(|root| ptr::eq(root, *module))
      })
      .or(contexts.first())
      .and_then(|(project, module)| {
        Some((project.root.clone(), project.module_path(module)?))
      })
      .unwrap_or_else(|| (uri.clone(), Vec::new()))
  }

  #[must_use]
  pub fn selection_ranges(
    &self,
    uri: &lsp::Url,
    positions: &[lsp::Position],
  ) -> Option<Vec<lsp::SelectionRange>> {
    let document = self.documents.get_open(uri)?;

    positions
      .iter()
      .map(|position| {
        successors(document.node_at_position(*position), Node::parent)
          .map(|node| document.get_range(&node))
          .fold(Vec::new(), |mut ranges, range| {
            if ranges.last() != Some(&range) {
              ranges.push(range);
            }

            ranges
          })
          .into_iter()
          .rev()
          .fold(None, |parent, range| {
            Some(lsp::SelectionRange {
              range,
              parent: parent.map(Box::new),
            })
          })
      })
      .collect()
  }

  pub fn set_config(&mut self, config: Config) {
    self.config = config;
  }

  pub fn set_settings(&mut self, settings: Config) {
    self.settings = settings;
  }

  fn union<T: PartialEq>(
    results: impl IntoIterator<Item = Vec<T>>,
  ) -> Option<Vec<T>> {
    results.into_iter().reduce(|mut union, items| {
      for item in items {
        if !union.contains(&item) {
          union.push(item);
        }
      }

      union
    })
  }

  #[must_use]
  pub fn views(&self, uri: &lsp::Url) -> Vec<ModuleView<'_>> {
    let Some(document) = self.documents.get_open(uri) else {
      return Vec::new();
    };

    self.views_for(document, &self.root_projects())
  }

  fn views_for<'a>(
    &'a self,
    document: &'a Document,
    projects: &[&'a Project],
  ) -> Vec<ModuleView<'a>> {
    let contexts = Self::contexts(projects, &document.uri);

    if contexts.is_empty() {
      return vec![ModuleView::from(document)];
    }

    contexts
      .into_iter()
      .map(|(project, module)| {
        ModuleView::new(
          document,
          ModuleContext {
            documents: &self.documents,
            module,
            project,
          },
        )
      })
      .collect()
  }

  #[must_use]
  #[allow(deprecated)]
  pub fn workspace_symbols(&self, query: &str) -> Vec<lsp::SymbolInformation> {
    let query = query.to_lowercase();

    let mut uris = self.documents.uris().collect::<Vec<_>>();

    uris.sort();

    uris
      .into_iter()
      .flat_map(|uri| {
        self
          .document_symbols(uri)
          .into_iter()
          .flatten()
          .filter(|symbol| {
            let mut name = symbol.name.chars().flat_map(char::to_lowercase);
            query.chars().all(|c| name.any(|n| n == c))
          })
          .map(|symbol| lsp::SymbolInformation {
            name: symbol.name,
            kind: symbol.kind,
            tags: None,
            deprecated: None,
            location: lsp::Location::new(uri.clone(), symbol.selection_range),
            container_name: None,
          })
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, pretty_assertions::assert_eq};

  #[test]
  fn change_ignores_closed_document() {
    let tempdir = tempfile::tempdir().unwrap();

    let root = tempdir.path().join("justfile");

    fs::write(&root, "foo:").unwrap();

    let root = lsp::Url::from_file_path(root).unwrap();

    let mut workspace = Workspace::default();

    workspace.load_project(root.clone()).unwrap();

    assert!(
      !workspace
        .change(lsp::DidChangeTextDocumentParams {
          text_document: lsp::VersionedTextDocumentIdentifier {
            uri: root.clone(),
            version: 1,
          },
          content_changes: vec![lsp::TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: "bar:".into(),
          }],
        })
        .unwrap()
    );

    assert_eq!(
      workspace.document(&root).unwrap().content.to_string(),
      "foo:",
    );

    assert!(workspace.open_document(&root).is_none());

    assert_eq!(
      workspace.projects.keys().collect::<HashSet<_>>(),
      HashSet::from([&root]),
    );
  }

  #[test]
  fn change_ignores_unknown_document() {
    let uri = lsp::Url::parse("file:///foo.just").unwrap();

    let mut workspace = Workspace::default();

    assert!(
      !workspace
        .change(lsp::DidChangeTextDocumentParams {
          text_document: lsp::VersionedTextDocumentIdentifier {
            uri: uri.clone(),
            version: 1,
          },
          content_changes: vec![lsp::TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: "bar:".into(),
          }],
        })
        .unwrap()
    );

    assert!(workspace.document(&uri).is_none());
    assert!(workspace.projects.is_empty());
  }

  #[test]
  fn close_ignores_closed_document() {
    let tempdir = tempfile::tempdir().unwrap();

    let root = tempdir.path().join("justfile");
    fs::write(&root, "foo:").unwrap();

    let root = lsp::Url::from_file_path(root).unwrap();

    let mut workspace = Workspace::default();

    workspace.load_project(root.clone()).unwrap();

    assert!(
      !workspace
        .close(&lsp::DidCloseTextDocumentParams {
          text_document: lsp::TextDocumentIdentifier { uri: root.clone() },
        })
        .unwrap()
    );

    assert_eq!(
      workspace.document(&root).unwrap().content.to_string(),
      "foo:",
    );

    assert!(workspace.open_document(&root).is_none());

    assert_eq!(
      workspace.projects.keys().collect::<HashSet<_>>(),
      HashSet::from([&root]),
    );
  }

  #[test]
  fn close_ignores_unknown_document() {
    let uri = lsp::Url::parse("file:///foo.just").unwrap();

    let mut workspace = Workspace::default();

    assert!(
      !workspace
        .close(&lsp::DidCloseTextDocumentParams {
          text_document: lsp::TextDocumentIdentifier { uri: uri.clone() },
        })
        .unwrap()
    );

    assert!(workspace.document(&uri).is_none());
    assert!(workspace.projects.is_empty());
  }

  #[test]
  fn configuration_error_can_be_fixed() {
    let tempdir = tempfile::tempdir().unwrap();

    let path = tempdir.path().join("just-lsp.toml");

    let uri =
      lsp::Url::from_file_path(tempdir.path().join("justfile")).unwrap();

    fs::write(&path, "foo").unwrap();

    let mut workspace = Workspace::default();

    assert_eq!(
      workspace
        .open(lsp::DidOpenTextDocumentParams {
          text_document: lsp::TextDocumentItem::new(
            uri.clone(),
            "just".into(),
            1,
            "foo: bar\n".into(),
          ),
        })
        .unwrap_err()
        .to_string(),
      format!("failed to parse configuration `{}`", path.display()),
    );

    fs::write(&path, "[rules]\nunresolved-dependency = 'off'").unwrap();

    assert!(
      workspace
        .change(lsp::DidChangeTextDocumentParams {
          text_document: lsp::VersionedTextDocumentIdentifier::new(
            uri.clone(),
            2
          ),
          content_changes: vec![lsp::TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: "foo: bar\n".into(),
          }],
        })
        .unwrap()
    );

    assert_eq!(workspace.diagnostics(), BTreeMap::from([(uri, Vec::new())]));
  }

  #[test]
  fn configuration_error_in_unrelated_project() {
    let tempdir = tempfile::tempdir().unwrap();

    let uri = |name: &str| {
      lsp::Url::from_file_path(tempdir.path().join(name).join("justfile"))
        .unwrap()
    };

    let mut workspace = Workspace::default();

    for (name, level) in [("foo", "off"), ("bar", "warning")] {
      let path = tempdir.path().join(name);

      fs::create_dir(&path).unwrap();
      fs::write(
        path.join("just-lsp.toml"),
        format!("[rules]\nunresolved-dependency = '{level}'\n"),
      )
      .unwrap();

      workspace
        .open(lsp::DidOpenTextDocumentParams {
          text_document: lsp::TextDocumentItem::new(
            uri(name),
            "just".into(),
            1,
            "foo: bar\n".into(),
          ),
        })
        .unwrap();
    }

    fs::write(tempdir.path().join("foo/just-lsp.toml"), "foo").unwrap();

    assert!(
      workspace
        .change(lsp::DidChangeTextDocumentParams {
          text_document: lsp::VersionedTextDocumentIdentifier::new(
            uri("bar"),
            2
          ),
          content_changes: vec![lsp::TextDocumentContentChangeEvent {
            range: None,
            range_length: None,
            text: "foo:\n".into(),
          }],
        })
        .unwrap()
    );

    assert_eq!(
      workspace.diagnostics(),
      BTreeMap::from([(uri("foo"), Vec::new()), (uri("bar"), Vec::new())]),
    );
  }

  #[test]
  fn document_config_without_file_path() {
    let uri = lsp::Url::parse("untitled:foo").unwrap();

    let config = Config {
      formatting: FormattingConfig {
        indentation: Some("\t".into()),
      },
      ..Default::default()
    };

    let mut workspace = Workspace::default();

    workspace.set_config(config.clone());

    assert_eq!(workspace.document_config(&uri), Some(config.clone()));

    workspace
      .open(lsp::DidOpenTextDocumentParams {
        text_document: lsp::TextDocumentItem::new(
          uri.clone(),
          "just".into(),
          1,
          "foo:\n".into(),
        ),
      })
      .unwrap();

    assert_eq!(workspace.document_config(&uri), Some(config));
  }

  #[test]
  fn module_links_refresh_when_module_opens() {
    #[track_caller]
    fn case(justfile: &str, path: &str, range: lsp::Range) {
      let tempdir = tempfile::tempdir().unwrap();

      let uri = |path: &str| {
        lsp::Url::from_file_path(tempdir.path().join(path)).unwrap()
      };

      let open = |uri: lsp::Url, text: &str| lsp::DidOpenTextDocumentParams {
        text_document: lsp::TextDocumentItem::new(
          uri,
          "just".into(),
          1,
          text.into(),
        ),
      };

      let mut workspace = Workspace::default();

      workspace.open(open(uri("justfile"), justfile)).unwrap();

      let file = tempdir.path().join(path);

      fs::create_dir_all(file.parent().unwrap()).unwrap();
      fs::write(file, "").unwrap();

      workspace.open(open(uri(path), "")).unwrap();

      assert_eq!(
        workspace.links(&uri("justfile")).unwrap(),
        [lsp::DocumentLink {
          range,
          target: Some(uri(path)),
          tooltip: Some(
            uri(path).to_file_path().unwrap().display().to_string()
          ),
          data: None,
        }],
      );
    }

    case("mod foo\n", "foo.just", lsp::Range::at(0, 4, 0, 7));
    case("mod foo\n", "foo/Justfile", lsp::Range::at(0, 4, 0, 7));
    case(
      "mod foo 'bar'\n",
      "bar/mod.just",
      lsp::Range::at(0, 8, 0, 13),
    );
  }

  #[test]
  fn opening_import_discovers_parent_root() {
    let directory = if cfg!(windows) {
      PathBuf::from("C:\\")
    } else {
      PathBuf::from("/")
    };

    let uri =
      |path: &str| lsp::Url::from_file_path(directory.join(path)).unwrap();

    let mut workspace = Workspace {
      documents: DocumentStore::new(Arc::new(MemoryFilesystem::new(
        [("JUSTFILE", "import 'foo/bar.just'"), ("foo/justfile", "")]
          .map(|(path, content)| (directory.join(path), content.into())),
      ))),
      ..Workspace::default()
    };

    workspace
      .open(lsp::DidOpenTextDocumentParams {
        text_document: lsp::TextDocumentItem::new(
          uri("foo/bar.just"),
          "just".into(),
          1,
          String::new(),
        ),
      })
      .unwrap();

    assert_eq!(
      workspace
        .root_projects()
        .into_iter()
        .map(|project| &project.root)
        .collect::<Vec<_>>(),
      [&uri("JUSTFILE")],
    );
  }

  #[test]
  fn project_configuration_applies_to_imports() {
    let tempdir = tempfile::tempdir().unwrap();

    for (path, content) in [
      (
        "just-lsp.toml",
        "[rules]\nunresolved-dependency = 'warning'",
      ),
      (
        "foo/just-lsp.toml",
        "[rules]\nunresolved-dependency = 'off'",
      ),
      ("foo/justfile", "import '../bar/justfile'\nfoo:\n"),
      (
        "bar/just-lsp.toml",
        "[rules]\nunresolved-dependency = 'error'",
      ),
      ("bar/justfile", "bar: baz\n"),
      ("baz/justfile", "foo: bar\n"),
    ] {
      let path = tempdir.path().join(path);

      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(path, content).unwrap();
    }

    let uri =
      |path| lsp::Url::from_file_path(tempdir.path().join(path)).unwrap();

    let foo = uri("foo/justfile");
    let bar = uri("bar/justfile");
    let baz = uri("baz/justfile");

    let mut workspace = Workspace::default();

    for uri in [&foo, &bar, &baz] {
      workspace.load_project(uri.clone()).unwrap();
    }

    assert_eq!(
      workspace.document_config(&bar),
      Some(Config {
        formatting: FormattingConfig::default(),
        rules: HashMap::from([(
          "unresolved-dependency".into(),
          RuleConfig::Level(RuleLevel::Off),
        )]),
      }),
    );

    assert_eq!(
      workspace
        .diagnostics()
        .into_iter()
        .map(|(uri, diagnostics)| (
          uri,
          diagnostics
            .into_iter()
            .map(|diagnostic| diagnostic.severity)
            .collect::<Vec<_>>(),
        ))
        .collect::<BTreeMap<_, _>>(),
      BTreeMap::from([
        (foo, Vec::new()),
        (bar, Vec::new()),
        (baz, vec![lsp::DiagnosticSeverity::WARNING]),
      ]),
    );
  }

  #[test]
  fn project_configuration_applies_to_modules() {
    let tempdir = tempfile::tempdir().unwrap();

    for (path, content) in [
      (
        "just-lsp.toml",
        "[rules]\nunresolved-dependency = 'warning'",
      ),
      (
        "foo/just-lsp.toml",
        "[rules]\nunresolved-dependency = 'off'",
      ),
      ("justfile", "mod foo\n"),
      ("foo/justfile", "foo: bar\n"),
    ] {
      let path = tempdir.path().join(path);

      fs::create_dir_all(path.parent().unwrap()).unwrap();
      fs::write(path, content).unwrap();
    }

    let uri =
      |path| lsp::Url::from_file_path(tempdir.path().join(path)).unwrap();

    let mut workspace = Workspace::default();

    for uri in [uri("justfile"), uri("foo/justfile")] {
      workspace.load_project(uri).unwrap();
    }

    assert_eq!(
      workspace.document_config(&uri("foo/justfile")),
      Some(Config {
        formatting: FormattingConfig::default(),
        rules: HashMap::from([(
          "unresolved-dependency".into(),
          RuleConfig::Level(RuleLevel::Warning),
        )]),
      }),
    );
  }

  #[test]
  fn queries_search_every_context() {
    let directory = if cfg!(windows) {
      PathBuf::from("C:\\")
    } else {
      PathBuf::from("/")
    };

    let uri =
      |path: &str| lsp::Url::from_file_path(directory.join(path)).unwrap();

    let mut workspace = Workspace {
      documents: DocumentStore::new(Arc::new(MemoryFilesystem::new(
        [
          ("justfile", "import 'foo.just'\nmod bar\n"),
          ("bar.just", "import 'foo.just'\nbaz:\n"),
        ]
        .map(|(path, content)| (directory.join(path), content.into())),
      ))),
      ..Workspace::default()
    };

    let foo = uri("foo.just");

    workspace
      .open(lsp::DidOpenTextDocumentParams {
        text_document: lsp::TextDocumentItem::new(
          foo.clone(),
          "just".into(),
          1,
          "qux: baz\n".into(),
        ),
      })
      .unwrap();

    let position = lsp::Position::new(0, 6);

    let baz = lsp::Location::new(uri("bar.just"), lsp::Range::at(1, 0, 2, 0));

    assert_eq!(workspace.definition(&foo, position), Some(baz));

    assert_eq!(
      workspace.hover(&foo, position),
      Some(lsp::Hover {
        contents: lsp::HoverContents::Markup(lsp::MarkupContent {
          kind: lsp::MarkupKind::PlainText,
          value: "baz:".into(),
        }),
        range: Some(lsp::Range::at(0, 5, 0, 8)),
      }),
    );

    assert_eq!(
      workspace.prepare_rename(&foo, position),
      Some(lsp::PrepareRenameResponse::RangeWithPlaceholder {
        range: lsp::Range::at(0, 5, 0, 8),
        placeholder: "baz".into(),
      }),
    );

    assert_eq!(
      workspace
        .completions(&foo)
        .unwrap()
        .into_iter()
        .filter(|item| item.sort_text.is_none())
        .map(|item| item.label)
        .collect::<Vec<_>>(),
      ["qux", "baz"],
    );
  }

  #[test]
  fn unloaded_projects_reload_imports() {
    let tempdir = tempfile::tempdir().unwrap();

    let root = tempdir.path().join("justfile");
    let imported = tempdir.path().join("foo.just");

    fs::write(&root, "import 'foo.just'").unwrap();
    fs::write(&imported, "foo:").unwrap();

    let root = lsp::Url::from_file_path(root).unwrap();

    let mut workspace = Workspace::default();

    let params = lsp::DidOpenTextDocumentParams {
      text_document: lsp::TextDocumentItem {
        uri: root.clone(),
        language_id: "just".into(),
        version: 1,
        text: "import 'foo.just'".into(),
      },
    };

    workspace.open(params.clone()).unwrap();

    assert!(
      workspace
        .close(&lsp::DidCloseTextDocumentParams {
          text_document: lsp::TextDocumentIdentifier { uri: root.clone() },
        })
        .unwrap()
    );

    assert!(workspace.projects.is_empty());
    assert!(workspace.document(&root).is_none());

    fs::write(&imported, "bar:").unwrap();

    workspace.open(params).unwrap();

    let imported = lsp::Url::from_file_path(imported).unwrap();

    assert_eq!(
      workspace.document(&imported).unwrap().content.to_string(),
      "bar:",
    );
  }
}
