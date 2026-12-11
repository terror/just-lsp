use super::*;

#[derive(Debug)]
pub struct Resolver<'a> {
  view: ModuleView<'a>,
}

impl<'a> Resolver<'a> {
  /// Creates a resolver for the document in `view`.
  ///
  /// The view determines which recipes, variables, and functions are visible
  /// to the resolver, including those declared in imported files and other
  /// modules of the project. Passing a [`Document`] creates a view that
  /// contains only that document.
  ///
  /// # Example
  ///
  /// ```
  /// use just_lsp::{Document, NodeExt, Resolver, Symbol};
  ///
  /// let document = Document::from("foo:\n");
  ///
  /// let resolver = Resolver::new(&document);
  ///
  /// let root = document.tree.root_node();
  ///
  /// let identifier = root.find("recipe_header > identifier").unwrap();
  ///
  /// assert!(matches!(
  ///   resolver.resolve_symbol(&identifier),
  ///   Some(Symbol::Recipe(recipe)) if recipe.name.value == "foo",
  /// ));
  /// ```
  #[must_use]
  pub fn new(view: impl Into<ModuleView<'a>>) -> Self {
    Self { view: view.into() }
  }

  /// Returns the location where the symbol referenced by `identifier` is
  /// defined.
  ///
  /// Recipes and variables resolve to their entire declaration, and functions
  /// resolve to their name. Recipe and function parameters resolve to their
  /// declaration in the current document. Builtins have no declaration, so the
  /// location of `identifier` itself is returned, letting editors anchor
  /// documentation at the cursor.
  ///
  /// Returns `None` if `identifier` is not bound to a symbol, or refers to a
  /// name that is not defined. `identifier` must belong to the syntax tree of
  /// the view's document.
  ///
  /// # Example
  ///
  /// ```
  /// use {
  ///   just_lsp::{Document, NodeExt, Resolver},
  ///   tower_lsp::lsp_types::{Location, Position, Range},
  /// };
  ///
  /// let document = Document::from("foo:\n\nbar: foo\n");
  ///
  /// let root = document.tree.root_node();
  ///
  /// let identifier = root.find("dependency > identifier").unwrap();
  ///
  /// assert_eq!(
  ///   Resolver::new(&document).resolve_identifier_definition(&identifier),
  ///   Some(Location {
  ///     uri: document.uri.clone(),
  ///     range: Range::new(Position::new(0, 0), Position::new(1, 0)),
  ///   }),
  /// );
  /// ```
  #[must_use]
  pub fn resolve_identifier_definition(
    &self,
    identifier: &Node,
  ) -> Option<lsp::Location> {
    Some(match self.resolve_symbol(identifier)? {
      Symbol::Builtin(_) => lsp::Location::new(
        self.view.document().uri.clone(),
        self.view.document().get_range(identifier),
      ),
      Symbol::Function(function) => function.location(function.name.range),
      Symbol::FunctionParameter(parameter) => {
        lsp::Location::new(self.view.document().uri.clone(), parameter.range)
      }
      Symbol::Parameter(parameter) => {
        lsp::Location::new(self.view.document().uri.clone(), parameter.range)
      }
      Symbol::Recipe(recipe) => recipe.location(recipe.range),
      Symbol::Variable(variable) => variable.location(variable.range),
    })
  }

  /// Returns hover content for the symbol referenced by `identifier`.
  ///
  /// Builtins show their Markdown documentation from [`BUILTINS`]. Recipes,
  /// variables, functions, and recipe parameters show the source text of their
  /// declaration, and function parameters show their name, all as plain text.
  /// The hover's range is the range of `identifier`.
  ///
  /// Returns `None` if `identifier` is not bound to a symbol, or refers to a
  /// name that is not defined. `identifier` must belong to the syntax tree of
  /// the view's document.
  ///
  /// # Example
  ///
  /// ```
  /// use {
  ///   just_lsp::{Document, NodeExt, Resolver},
  ///   tower_lsp::lsp_types::{
  ///     Hover, HoverContents, MarkupContent, MarkupKind, Position, Range,
  ///   },
  /// };
  ///
  /// let document = Document::from("foo := 'bar'\n\nbaz:\n  echo {{ foo }}\n");
  ///
  /// let root = document.tree.root_node();
  ///
  /// let identifier = root.find("value > identifier").unwrap();
  ///
  /// assert_eq!(
  ///   Resolver::new(&document).resolve_identifier_hover(&identifier),
  ///   Some(Hover {
  ///     contents: HoverContents::Markup(MarkupContent {
  ///       kind: MarkupKind::PlainText,
  ///       value: "foo := 'bar'".into(),
  ///     }),
  ///     range: Some(Range::new(Position::new(3, 10), Position::new(3, 13))),
  ///   }),
  /// );
  /// ```
  #[must_use]
  pub fn resolve_identifier_hover(
    &self,
    identifier: &Node,
  ) -> Option<lsp::Hover> {
    Some(lsp::Hover {
      contents: lsp::HoverContents::Markup(
        match self.resolve_symbol(identifier)? {
          Symbol::Builtin(builtin) => builtin.description(),
          Symbol::Function(function) => lsp::MarkupContent {
            kind: lsp::MarkupKind::PlainText,
            value: function.into_inner().content,
          },
          Symbol::FunctionParameter(parameter) => lsp::MarkupContent {
            kind: lsp::MarkupKind::PlainText,
            value: parameter.value,
          },
          Symbol::Parameter(parameter) => lsp::MarkupContent {
            kind: lsp::MarkupKind::PlainText,
            value: parameter.content,
          },
          Symbol::Recipe(recipe) => lsp::MarkupContent {
            kind: lsp::MarkupKind::PlainText,
            value: recipe.into_inner().content,
          },
          Symbol::Variable(variable) => lsp::MarkupContent {
            kind: lsp::MarkupKind::PlainText,
            value: variable.into_inner().content,
          },
        },
      ),
      range: Some(self.view.document().get_range(identifier)),
    })
  }

  /// Returns the locations of every identifier that refers to the same symbol
  /// as `identifier`.
  ///
  /// Every document visible from the view is searched, along with the
  /// documents of the project's other modules, so references in imported files
  /// and modules are included. Recipe and function parameters are local, so
  /// only the current document is searched for them.
  ///
  /// Recipes, variables, and functions match when both their name and their
  /// definition agree, so a same-named symbol defined elsewhere, such as a
  /// recipe in another module, is excluded. Recipe references through module
  /// paths like `foo::bar` match on their final segment. Builtins match every
  /// use of the same builtin.
  ///
  /// Scoping follows `just`'s semantics: parameters are local to their recipe,
  /// while variables are global but can be shadowed by a same-named parameter.
  /// Variable references inside parameter defaults, such as `a=a`, belong to
  /// the outer scope, not the parameter being defined.
  ///
  /// When `include_declaration` is `false`, declaration sites (recipe,
  /// variable, function, and parameter names) are omitted, even if
  /// `identifier` is itself a declaration.
  ///
  /// Locations are grouped by document and sorted by position within each
  /// document, with duplicates removed. Returns an empty vector if
  /// `identifier` is not bound to a symbol, or refers to a name that is not
  /// defined. `identifier` must belong to the syntax tree of the view's
  /// document.
  ///
  /// # Example
  ///
  /// ```
  /// use {
  ///   just_lsp::{Document, NodeExt, Resolver},
  ///   tower_lsp::lsp_types::{Location, Position, Range},
  /// };
  ///
  /// let document = Document::from("foo := 'bar'\n\nbaz:\n  echo {{ foo }}\n");
  ///
  /// let root = document.tree.root_node();
  ///
  /// let identifier = root.find("assignment > identifier").unwrap();
  ///
  /// let resolver = Resolver::new(&document);
  ///
  /// assert_eq!(
  ///   resolver.resolve_identifier_references(&identifier, true),
  ///   [
  ///     Location {
  ///       uri: document.uri.clone(),
  ///       range: Range::new(Position::new(0, 0), Position::new(0, 3)),
  ///     },
  ///     Location {
  ///       uri: document.uri.clone(),
  ///       range: Range::new(Position::new(3, 10), Position::new(3, 13)),
  ///     },
  ///   ],
  /// );
  ///
  /// assert_eq!(
  ///   resolver.resolve_identifier_references(&identifier, false),
  ///   [Location {
  ///     uri: document.uri.clone(),
  ///     range: Range::new(Position::new(3, 10), Position::new(3, 13)),
  ///   }],
  /// );
  /// ```
  #[must_use]
  pub fn resolve_identifier_references(
    &self,
    identifier: &Node,
    include_declaration: bool,
  ) -> Vec<lsp::Location> {
    self.resolve_identifier_references_in(identifier, include_declaration, &[])
  }

  pub(crate) fn resolve_identifier_references_in(
    &self,
    identifier: &Node,
    include_declaration: bool,
    projects: &[&'a Project],
  ) -> Vec<lsp::Location> {
    let document = self.view.document();

    let Some(target) = self
      .view
      .bindings(document)
      .get(identifier)
      .map(|bound| bound.binding.clone())
    else {
      return Vec::new();
    };

    let Some(symbol) = self.symbol(&target) else {
      return Vec::new();
    };

    let definition = symbol.definition();

    let mut locations = Vec::<lsp::Location>::new();

    let importers = projects.iter().copied().filter(|project| {
      definition.as_ref().is_some_and(|location| {
        location.uri != document.uri && project.loads(&location.uri)
      })
    });

    for view in self.view.module_views(importers) {
      let resolver = Self { view };

      for candidate in resolver.view.documents() {
        if target.is_local() && candidate.uri != document.uri {
          continue;
        }

        let mut found = resolver
          .view
          .bindings(candidate)
          .identifiers()
          .iter()
          .filter(|bound| include_declaration || !bound.declaration)
          .filter(|bound| {
            bound
              .binding
              .refers_to(&target, definition.as_ref(), |binding| {
                resolver
                  .symbol(binding)
                  .as_ref()
                  .and_then(Symbol::definition)
              })
          })
          .map(|bound| {
            lsp::Location::new(candidate.uri.clone(), bound.identifier.range)
          })
          .collect::<Vec<_>>();

        found.sort_by_key(|location| location.range.start);

        for location in found {
          if !locations.contains(&location) {
            locations.push(location);
          }
        }
      }
    }

    locations
  }

  /// Returns the symbol referenced by `identifier`.
  ///
  /// Names in expressions resolve following `just`'s scoping rules: recipe and
  /// function parameters shadow variables, which shadow builtin constants.
  /// Function calls resolve to a user-defined function before a builtin
  /// function. Recipe names in headers, dependencies, and aliases resolve to
  /// recipes, following module paths like `foo::bar` into the module that
  /// declares the recipe.
  ///
  /// Identifiers at declaration sites, such as the name of a recipe, variable,
  /// or parameter, resolve to the symbol they declare. Recipes, variables, and
  /// functions are looked up in the view, so the returned symbol can be
  /// declared in an imported file.
  ///
  /// Returns `None` if `identifier` is not bound to a symbol, or refers to a
  /// name that is not defined. `identifier` must belong to the syntax tree of
  /// the view's document.
  ///
  /// # Example
  ///
  /// ```
  /// use just_lsp::{Document, NodeExt, Resolver, Symbol};
  ///
  /// let document =
  ///   Document::from("foo := 'bar'\n\nbaz foo:\n  echo {{ foo }}\n");
  ///
  /// let root = document.tree.root_node();
  ///
  /// let identifier = root.find("value > identifier").unwrap();
  ///
  /// assert!(matches!(
  ///   Resolver::new(&document).resolve_symbol(&identifier),
  ///   Some(Symbol::Parameter(parameter)) if parameter.content == "foo",
  /// ));
  /// ```
  #[must_use]
  pub fn resolve_symbol(&self, identifier: &Node) -> Option<Symbol> {
    self.symbol(
      &self
        .view
        .bindings(self.view.document())
        .get(identifier)?
        .binding,
    )
  }

  /// Returns the symbol that `binding` refers to in this resolver's view.
  ///
  /// Builtin and parameter bindings carry their symbol directly. Recipes,
  /// variables, and functions are looked up by name in the view, and recipe
  /// paths are followed through modules to the module that declares the
  /// recipe.
  ///
  /// Returns `None` for unresolved bindings, or if the name is not defined in
  /// the view.
  ///
  /// # Example
  ///
  /// ```
  /// use just_lsp::{Document, NodeExt, Resolver};
  ///
  /// let document = Document::from("foo:\n  echo {{ bar }}\n");
  ///
  /// let root = document.tree.root_node();
  ///
  /// let identifier = root.find("value > identifier").unwrap();
  ///
  /// assert!(
  ///   Resolver::new(&document)
  ///     .resolve_symbol(&identifier)
  ///     .is_none()
  /// );
  /// ```
  fn symbol(&self, binding: &Binding) -> Option<Symbol> {
    match binding {
      Binding::Builtin(builtin) => Some(Symbol::Builtin(builtin)),
      Binding::Function(name) => self
        .view
        .functions()
        .get(name)
        .cloned()
        .map(Symbol::Function),
      Binding::FunctionParameter(parameter) => {
        Some(Symbol::FunctionParameter(parameter.clone()))
      }
      Binding::Parameter(parameter) => {
        Some(Symbol::Parameter(parameter.clone()))
      }
      Binding::Recipe(path) => {
        self.view.resolve_recipe(path).map(Symbol::Recipe)
      }
      Binding::Unresolved { .. } => None,
      Binding::Variable(name) => self
        .view
        .variables()
        .get(name)
        .cloned()
        .map(Symbol::Variable),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, pretty_assertions::assert_eq};

  #[test]
  fn resolve_assert_definition() {
    let document = Document::from(indoc! {
      "
      foo name:
        echo {{ assert(name == 'bar', 'baz') }}
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("assert_expression > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(1, 10, 1, 16),
      }
    );
  }

  #[test]
  fn resolve_assert_hover() {
    let document = Document::from(indoc! {
      "
      foo name:
        echo {{ assert(name == 'bar', 'baz') }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("assert_expression > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::Markdown,
        value: indoc! {
          "
          Abort execution with `message` if `condition` is false, or the
          condition source if `message` is not provided.

          ```just
          foo version:
            echo {{ assert(version =~ '^v[0-9]+$', 'invalid version') }}
          ```
          "
        }
        .to_string(),
      })
    );
  }

  #[test]
  fn resolve_attribute_argument_references() {
    let document = Document::from(indoc! {
      "
      foo := 'bar'
      [env('bar', foo)]
      [arg(foo)]
      bar:
      "
    });

    assert_eq!(
      Resolver::new(&document).resolve_identifier_references(
        &document
          .tree
          .root_node()
          .find("assignment > identifier")
          .unwrap(),
        true,
      ),
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(1, 12, 1, 15),
        },
      ],
    );
  }

  #[test]
  fn resolve_builtin_attribute_hover() {
    let document = Document::from(indoc! {
      "
      [no-cd]
      foo:
        echo \"foo\"
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("attribute > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::Markdown,
        value: indoc! {
          "
          Don't change directory before executing the recipe.

          Normally `just` runs recipes with the current directory set to
          the directory containing the `justfile`. With `[no-cd]`, the
          recipe runs with the current directory unchanged, so it can use
          paths relative to the invocation directory or operate on the
          user's current directory.

          ```just
          [no-cd]
          commit file:
            git add {{file}}
            git commit
          ```
          "
        }
        .to_string(),
      })
    );
  }

  #[test]
  fn resolve_builtin_constant_hover() {
    let document = Document::from(indoc! {
      "
      foo:
        echo {{ RED }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::Markdown,
        value: indoc! {
          "
          ANSI escape sequence for red foreground text: `\\e[31m`.

          Terminate styled output with `NORMAL` to reset.
          "
        }
        .to_string(),
      })
    );
  }

  #[test]
  fn resolve_builtin_function_hover() {
    let document = Document::from(indoc! {
      "
      foo:
        echo {{ arch() }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("function_call > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::Markdown,
        value: indoc! {
          "
          Instruction set architecture of the host machine.

          Returns one of: `aarch64`, `arm`, `asmjs`, `hexagon`, `mips`,
          `msp430`, `powerpc`, `powerpc64`, `s390x`, `sparc`, `wasm32`,
          `x86`, `x86_64`, or `xcore`.

          ```just
          system-info:
            @echo This is an {{arch()}} machine.
          ```
          "
        }
        .to_string(),
      })
    );
  }

  #[test]
  fn resolve_builtin_identifier_definition() {
    let document = Document::from(indoc! {
      "
      foo:
        echo {{ arch() }}
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("function_call > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(1, 10, 1, 14),
      }
    );
  }

  #[test]
  fn resolve_builtin_references() {
    let document = Document::from("foo:\n  echo {{ arch() }} {{ arch() }}\n");

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("function_call > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      [
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(1, 10, 1, 14),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(1, 23, 1, 27),
        },
      ]
    );
  }

  #[test]
  fn resolve_builtin_setting_hover() {
    let document = Document::from(indoc! {
      "
      set export

      foo:
        echo \"foo\"
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("setting > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::Markdown,
        value: indoc! {
          "
          Export every top-level `just` variable as an environment
          variable.

          Equivalent to prefixing each assignment with `export`, so
          recipes and backticks see the variables as `$NAME` rather than
          needing `{{ name }}` interpolation.

          ```just
          set export

          a := \"hello\"

          @foo b:
            echo $a
            echo $b
          ```
          "
        }
        .to_string(),
      })
    );
  }

  #[test]
  fn resolve_dependency_argument_references() {
    let document = Document::from(indoc! {
      "
      a := 'foo'

      [group: 'test']
      foo: (bar a)

      bar a:
        echo {{ a }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("dependency_expression > expression > value > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 1),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 10, 3, 11),
        },
      ]
    );
  }

  #[test]
  fn resolve_dependency_expression_definition() {
    let document = Document::from(indoc! {
      "
      foo:
        echo foo

      bar: (foo)
        echo bar
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("dependency_expression > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 3, 0),
      }
    );
  }

  #[test]
  fn resolve_dependency_expression_hover() {
    let document = Document::from(indoc! {
      "
      foo:
        echo foo

      bar: (foo)
        echo bar
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("dependency_expression > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "foo:\n  echo foo".to_string(),
      })
    );
  }

  #[test]
  fn resolve_dependency_expression_references() {
    let document = Document::from(indoc! {
      "
      foo:
        echo foo

      bar: (foo)
        echo bar
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("dependency_expression > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 6, 3, 9),
        },
      ]
    );
  }

  #[test]
  fn resolve_dependency_references() {
    let document = Document::from(indoc! {
      "
      all: foo

      foo:
        echo foo
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("dependency > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 5, 0, 8),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 0, 2, 3),
        },
      ]
    );
  }

  #[test]
  fn resolve_export_parameter_hover() {
    let document = Document::from(indoc! {
      "
      foo $env_var:
        echo {{ env_var }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "$env_var".to_string(),
      })
    );
  }

  #[test]
  fn resolve_export_variable_hover() {
    let document = Document::from(indoc! {
      "
      export VERSION := \"1.0.0\"

      foo:
        echo {{ VERSION }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "VERSION := \"1.0.0\"".to_string(),
      })
    );
  }

  #[test]
  fn resolve_hover_non_identifier() {
    let document = Document::from(indoc! {
      "
      foo:
        echo \"foo\"
      "
    });

    let hover = Resolver::new(&document).resolve_identifier_hover(
      &document.tree.root_node().find("text").unwrap(),
    );

    assert_eq!(hover, None);
  }

  #[test]
  fn resolve_hover_nonexistent_variable() {
    let document = Document::from(indoc! {
      "
      foo:
        echo {{ nonexistent }}
      "
    });

    let hover = Resolver::new(&document).resolve_identifier_hover(
      &document
        .tree
        .root_node()
        .find("value > identifier")
        .unwrap(),
    );

    assert_eq!(hover, None);
  }

  #[test]
  fn resolve_parameter_definition() {
    let document = Document::from(indoc! {
      "
      foo param=\"default\":
        echo {{ param }}
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 4, 0, 19),
      }
    );
  }

  #[test]
  fn resolve_parameter_hover() {
    let document = Document::from(indoc! {
      "
      foo param=\"default\":
        echo {{ param }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "param=\"default\"".to_string(),
      })
    );
  }

  #[test]
  fn resolve_parameter_over_variable() {
    let document = Document::from(indoc! {
      "
      param := \"global value\"

      foo param=\"local value\":
        echo {{ param }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "param=\"local value\"".to_string(),
      })
    );
  }

  #[test]
  fn resolve_parameter_references_with_defaults() {
    let document = Document::from(indoc! {
      "
      foo := 'bar'

      baz foo=foo bar=foo:
        echo {{ foo }}

      qux foo:
        echo {{ foo }}

      baz foo=foo:
        echo {{ foo }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("parameter > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 4, 2, 7),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 16, 2, 19),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 10, 3, 13),
        },
      ]
    );
  }

  #[test]
  fn resolve_recipe_definition() {
    let document = Document::from(indoc! {
      "
      foo:
        echo \"foo\"

      bar: foo
        echo \"bar\"
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("dependency > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 3, 0),
      }
    );
  }

  #[test]
  fn resolve_recipe_hover() {
    let document = Document::from(indoc! {
      "
      foo:
        echo \"foo\"

      bar: foo
        echo \"bar\"
      "
    });

    let resolver = Resolver::new(&document);

    let root = document.tree.root_node();

    let hover = resolver
      .resolve_identifier_hover(
        &root.find("recipe_header > identifier").unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "foo:\n  echo \"foo\"".to_string(),
      })
    );

    let hover = resolver
      .resolve_identifier_hover(&root.find("dependency > identifier").unwrap())
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "foo:\n  echo \"foo\"".to_string(),
      })
    );
  }

  #[test]
  fn resolve_recipe_hover_in_alias() {
    let document = Document::from(indoc! {
      "
      foo:
        echo \"foo\"

      alias f := foo
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document.tree.root_node().find_all("alias > identifier")[1],
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "foo:\n  echo \"foo\"".to_string(),
      })
    );
  }

  #[test]
  fn resolve_recipe_parameter_references() {
    let document = Document::from(indoc! {
      "
      foo := 'bar'

      foo:
        echo {{ foo }}

      bar foo: foo
        echo {{ foo }}
        echo {{ foo }}

      alias baz := foo
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("parameter > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(5, 4, 5, 7),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(6, 10, 6, 13),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(7, 10, 7, 13),
        },
      ]
    );
  }

  #[test]
  fn resolve_recipe_references() {
    let document = Document::from(indoc! {
      "
      foo:
        echo \"foo\"

      bar foo: foo
        echo \"bar\"

      alias baz := foo
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("recipe_header > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 9, 3, 12),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(6, 13, 6, 16),
        },
      ]
    );
  }

  #[test]
  fn resolve_references_without_declaration_builtin() {
    let document = Document::from(indoc! {
      "
      foo:
        echo {{arch()}}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("function_call > identifier")
        .unwrap(),
      false,
    );

    assert_eq!(
      references,
      vec![lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(1, 9, 1, 13),
      }]
    );
  }

  #[test]
  fn resolve_references_without_declaration_function() {
    let document = Document::from(indoc! {
      "
      f(x) := x + x
      g(x) := f(x)
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("function_definition > identifier")
        .unwrap(),
      false,
    );

    assert_eq!(
      references,
      vec![lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(1, 8, 1, 9),
      }]
    );

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("function_parameters > identifier")
        .unwrap(),
      false,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 8, 0, 9),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 12, 0, 13),
        },
      ]
    );
  }

  #[test]
  fn resolve_references_without_declaration_recipe() {
    let document = Document::from(indoc! {
      "
      foo:
        echo \"foo\"

      bar foo: foo
        echo \"bar\"

      alias baz := foo
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("recipe_header > identifier")
        .unwrap(),
      false,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 9, 3, 12),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(6, 13, 6, 16),
        },
      ]
    );
  }

  #[test]
  fn resolve_references_without_declaration_variable_and_parameter() {
    let document = Document::from(indoc! {
      "
      a := 'x'
      b := a
      foo a=a:
        echo {{a}}
      bar:
        echo {{a}}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      false,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(1, 5, 1, 6),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 6, 2, 7),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(5, 9, 5, 10),
        },
      ]
    );

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("parameter > identifier")
        .unwrap(),
      false,
    );

    assert_eq!(
      references,
      vec![lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(3, 9, 3, 10),
      }]
    );
  }

  #[test]
  fn resolve_same_name_confusion() {
    let document = Document::from(indoc! {
      "
      arch := \"custom_arch\"

      foo:
        echo {{ arch }}
        echo {{ arch() }}
      "
    });

    let resolver = Resolver::new(&document);

    let root = document.tree.root_node();

    let hover = resolver
      .resolve_identifier_hover(&root.find("value > identifier").unwrap())
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "arch := \"custom_arch\"".to_string(),
      })
    );

    let hover = resolver
      .resolve_identifier_hover(
        &root.find("function_call > identifier").unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::Markdown,
        value: indoc! {
          "
          Instruction set architecture of the host machine.

          Returns one of: `aarch64`, `arm`, `asmjs`, `hexagon`, `mips`,
          `msp430`, `powerpc`, `powerpc64`, `s390x`, `sparc`, `wasm32`,
          `x86`, `x86_64`, or `xcore`.

          ```just
          system-info:
            @echo This is an {{arch()}} machine.
          ```
          "
        }
        .to_string(),
      })
    );
  }

  #[test]
  fn resolve_self_definition() {
    let document = Document::from(indoc! {
      "
      foo:
        echo \"foo\"
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("recipe_header > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 2, 0),
      }
    );
  }

  #[test]
  fn resolve_shadowed_parameter_default_definition() {
    let document = Document::from(indoc! {
      "
      a := 'foo'

      b a=a:
        echo {{ a }}
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("parameter > value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 1, 0),
      }
    );
  }

  #[test]
  fn resolve_shadowed_parameter_default_references() {
    let document = Document::from(indoc! {
      "
      a := 'foo'

      b a=a:
        echo {{ a }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 1),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 4, 2, 5),
        },
      ]
    );
  }

  #[test]
  fn resolve_user_function_definition() {
    let document = Document::from(indoc! {
      "
      foo(x) := x + \"!\"

      bar:
        echo {{ foo(\"baz\") }}
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("function_call > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 0, 3),
      }
    );
  }

  #[test]
  fn resolve_user_function_hover() {
    let document = Document::from(indoc! {
      "
      foo(x) := x + \"!\"

      bar:
        echo {{ foo(\"baz\") }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("function_call > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "foo(x) := x + \"!\"".to_string(),
      })
    );
  }

  #[test]
  fn resolve_user_function_parameter_definition() {
    let document = Document::from(indoc! {
      "
      foo(x) := x
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 4, 0, 5),
      }
    );
  }

  #[test]
  fn resolve_user_function_parameter_hover() {
    let document = Document::from(indoc! {
      "
      foo(x) := x
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "x".to_string(),
      })
    );
  }

  #[test]
  fn resolve_user_function_parameter_references() {
    let document = Document::from(indoc! {
      "
      foo(x) := x + x

      bar(x) := x

      foo(x) := x
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("function_parameters > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 4, 0, 5),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 10, 0, 11),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 14, 0, 15),
        },
      ]
    );
  }

  #[test]
  fn resolve_user_function_references() {
    let document = Document::from(indoc! {
      "
      foo(x) := x + \"!\"

      bar:
        echo {{ foo(\"a\") }}
        echo {{ foo(\"b\") }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("function_definition > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 10, 3, 13),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(4, 10, 4, 13),
        },
      ]
    );
  }

  #[test]
  fn resolve_value_references() {
    let document = Document::from(indoc! {
      "
      foo := \"foo\"

      foo foo:
        echo {{ foo }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("value > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 4, 2, 7),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 10, 3, 13),
        },
      ]
    );

    let document = Document::from(indoc! {
      "
      foo := \"foo\"

      foo:
        echo {{ foo / foo }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("value > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 10, 3, 13),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 16, 3, 19),
        },
      ]
    );
  }

  #[test]
  fn resolve_variable_definition() {
    let document = Document::from(indoc! {
      "
      var := \"value\"

      foo:
        echo {{ var }}
      "
    });

    let definition = Resolver::new(&document)
      .resolve_identifier_definition(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      definition,
      lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 1, 0),
      }
    );
  }

  #[test]
  fn resolve_variable_excludes_parameter_default_shadowed_by_preceding_parameter()
   {
    let document = Document::from(indoc! {
      "
      a := 'foo'

      bar a b=a:
        echo {{ b }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 0, 1),
      }]
    );
  }

  #[test]
  fn resolve_variable_excludes_user_function_parameter_shadow() {
    let document = Document::from(indoc! {
      "
      base := 'global'

      join(base) := base + '!'
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![lsp::Location {
        uri: document.uri.clone(),
        range: lsp::Range::at(0, 0, 0, 4),
      }]
    );
  }

  #[test]
  fn resolve_variable_hover() {
    let document = Document::from(indoc! {
      "
      var := \"value\"

      foo:
        echo {{ var }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "var := \"value\"".to_string(),
      })
    );
  }

  #[test]
  fn resolve_variable_references() {
    let document = Document::from(indoc! {
      "
      foo := 'bar'

      foo:
        echo {{ foo }}

      bar foo: foo
        echo {{ foo }}
        echo {{ foo }}

      quux:
        echo {{ foo }}
        echo {{ foo }}

      alias baz := foo
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 10, 3, 13),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(10, 10, 10, 13),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(11, 10, 11, 13),
        },
      ]
    );
  }

  #[test]
  fn resolve_variable_references_in_assignment_value() {
    let document = Document::from(indoc! {
      "
      foo := 'x'
      bar := foo
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(1, 7, 1, 10),
        },
      ]
    );
  }

  #[test]
  fn resolve_variable_references_in_user_function_body() {
    let document = Document::from(indoc! {
      "
      base := 'x'

      join(ext) := base + ext
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 4),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 13, 2, 17),
        },
      ]
    );
  }

  #[test]
  fn resolve_variable_references_in_variadic_parameter_defaults() {
    let document = Document::from(indoc! {
      "
      foo := 'bar'

      baz bar=foo +foo=foo:
        echo {{ foo }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("assignment > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(0, 0, 0, 3),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 8, 2, 11),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 17, 2, 20),
        },
      ]
    );
  }

  #[test]
  fn resolve_variadic_parameter_hover() {
    let document = Document::from(indoc! {
      "
      foo +args:
        echo {{ args }}
      "
    });

    let hover = Resolver::new(&document)
      .resolve_identifier_hover(
        &document
          .tree
          .root_node()
          .find("value > identifier")
          .unwrap(),
      )
      .unwrap();

    assert_eq!(
      hover.contents,
      lsp::HoverContents::Markup(lsp::MarkupContent {
        kind: lsp::MarkupKind::PlainText,
        value: "+args".to_string(),
      })
    );
  }

  #[test]
  fn resolve_variadic_parameter_references_with_defaults() {
    let document = Document::from(indoc! {
      "
      foo := 'bar'

      baz bar=foo +foo=foo:
        echo {{ foo }}
      "
    });

    let references = Resolver::new(&document).resolve_identifier_references(
      &document
        .tree
        .root_node()
        .find("variadic_parameter > parameter > identifier")
        .unwrap(),
      true,
    );

    assert_eq!(
      references,
      vec![
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(2, 13, 2, 16),
        },
        lsp::Location {
          uri: document.uri.clone(),
          range: lsp::Range::at(3, 10, 3, 13),
        },
      ]
    );
  }
}
