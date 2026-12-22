use super::*;

#[derive(Debug, Default)]
pub(crate) struct Bindings {
  identifiers: Vec<BoundIdentifier>,
  index: HashMap<(usize, usize), usize>,
}

impl Bindings {
  fn bind(
    &mut self,
    document: &Document,
    identifier: &Node,
    binding: Binding,
    expression: bool,
  ) {
    let key = (identifier.start_byte(), identifier.end_byte());

    if self.index.contains_key(&key) {
      return;
    }

    self.index.insert(key, self.identifiers.len());

    self.identifiers.push(BoundIdentifier {
      binding,
      declaration: identifier.is_declaration(),
      expression,
      identifier: TextNode {
        range: document.get_range(identifier),
        value: document.get_node_text(identifier),
      },
    });
  }

  fn comment_lines<'a>(
    view: &ModuleView,
    document: &Document,
    recipe_node: &'a Node,
  ) -> Vec<Node<'a>> {
    if !view.setting_enabled("ignore-comments") {
      return Vec::new();
    }

    let range = document.get_range(recipe_node);

    let script = view
      .recipes()
      .all()
      .iter()
      .find(|recipe| recipe.uri == document.uri && recipe.range == range)
      .is_none_or(|recipe| {
        recipe.runs_as_script(view.setting_enabled("default-script"))
      });

    if script {
      return Vec::new();
    }

    recipe_node
      .find_all("recipe_body > recipe_line")
      .into_iter()
      .scan(false, |continued, line| {
        let text = document.get_node_text(&line);

        let comment = !*continued && text.starts_with('#');

        *continued = !comment && text.ends_with('\\');

        Some(comment.then_some(line))
      })
      .flatten()
      .collect()
  }

  fn expression(
    &mut self,
    view: &ModuleView,
    document: &Document,
    globals: &[String],
    identifier: Node,
    locals: &[(String, Binding)],
  ) {
    if identifier.is_missing() {
      return;
    }

    let name = document.get_node_text(&identifier);

    let binding = locals
      .iter()
      .find(|(local, _)| *local == name)
      .map(|(_, binding)| binding.clone())
      .or_else(|| {
        view
          .variables()
          .get(&name)
          .map(|_| Binding::Variable(name.clone()))
      })
      .or_else(|| Builtin::constant(&name).map(Binding::Builtin))
      .unwrap_or_else(|| Binding::Unresolved {
        suggestion: name.find_suggestion(
          locals
            .iter()
            .map(|(local, _)| local.as_str())
            .chain(globals.iter().map(String::as_str)),
        ),
      });

    self.bind(document, &identifier, binding, true);
  }

  fn function(
    &mut self,
    view: &ModuleView,
    document: &Document,
    globals: &[String],
    function_node: Node,
  ) {
    let mut locals = Vec::new();

    for parameter_node in function_node
      .child_by_field_name("parameters")
      .iter()
      .flat_map(|parameters| parameters.find_all("^identifier"))
    {
      let parameter = TextNode {
        range: document.get_range(&parameter_node),
        value: document.get_node_text(&parameter_node),
      };

      let binding = Binding::FunctionParameter(parameter.clone());

      self.bind(document, &parameter_node, binding.clone(), false);

      locals.push((parameter.value, binding));
    }

    if let Some(body_node) = function_node.child_by_field_name("body") {
      for identifier in document.get_expression_identifiers(&body_node) {
        self.expression(view, document, globals, identifier, &locals);
      }
    }
  }

  pub(crate) fn get(&self, identifier: &Node) -> Option<&BoundIdentifier> {
    self
      .index
      .get(&(identifier.start_byte(), identifier.end_byte()))
      .map(|index| &self.identifiers[*index])
  }

  pub(crate) fn identifiers(&self) -> &[BoundIdentifier] {
    &self.identifiers
  }

  pub(crate) fn new(view: &ModuleView, document: &Document) -> Self {
    let globals = view
      .variables()
      .all()
      .iter()
      .map(|variable| variable.name.value.clone())
      .chain(Builtin::constants().map(Builtin::name).map(str::to_owned))
      .collect::<Vec<_>>();

    let mut bindings = Self::default();

    let root = document.tree.root_node();

    for recipe_node in root.find_all("recipe") {
      bindings.recipe(view, document, &globals, recipe_node);
    }

    for function_node in root.find_all("function_definition") {
      bindings.function(view, document, &globals, function_node);
    }

    for identifier in document.get_expression_identifiers(&root) {
      if identifier.has_any_parent(&["function_definition", "recipe"]) {
        continue;
      }

      bindings.expression(view, document, &globals, identifier, &[]);
    }

    for identifier in root.find_all("identifier") {
      bindings.reference(view, document, identifier);
    }

    bindings
  }

  fn recipe(
    &mut self,
    view: &ModuleView,
    document: &Document,
    globals: &[String],
    recipe_node: Node,
  ) {
    let Some(name_node) = recipe_node.find("recipe_header > identifier") else {
      return;
    };

    self.bind(
      document,
      &name_node,
      Binding::Recipe(Namepath::from_node(&name_node, document)),
      false,
    );

    let mut locals = Vec::new();

    if let Some(parameters_node) =
      recipe_node.find("recipe_header > parameters")
    {
      for node in parameters_node.find_all("^parameter, ^variadic_parameter") {
        let Some(parameter_node) = Parameter::unwrap_variadic(&node) else {
          continue;
        };

        if let Some(default_node) =
          parameter_node.child_by_field_name("default")
        {
          for identifier in document.get_expression_identifiers(&default_node) {
            self.expression(view, document, globals, identifier, &locals);
          }
        }

        if let Some(name_node) = parameter_node.child_by_field_name("name")
          && let Some(parameter) = Parameter::from_node(&node, document)
        {
          let name = parameter.name.clone();

          let binding = Binding::Parameter(parameter);

          self.bind(document, &name_node, binding.clone(), false);

          locals.push((name, binding));
        }
      }
    }

    let attributes = document.get_attributes(&recipe_node);

    for identifier in attributes.iter().filter_map(Attribute::arg_parameter) {
      let Some((_, binding)) =
        locals.iter().find(|(name, _)| *name == identifier.value)
      else {
        continue;
      };

      self.identifiers.push(BoundIdentifier {
        binding: binding.clone(),
        declaration: false,
        expression: false,
        identifier,
      });
    }

    let comments = Self::comment_lines(view, document, &recipe_node);

    for identifier in document.get_expression_identifiers(&recipe_node) {
      if identifier.has_any_parent(&["parameter", "variadic_parameter"])
        || comments.iter().any(|comment| {
          comment.byte_range().contains(&identifier.start_byte())
        })
      {
        continue;
      }

      let range = document.get_range(&identifier);

      let scope = match attributes
        .iter()
        .find_map(|attribute| Some((attribute, attribute.scope(range)?)))
      {
        Some((_, AttributeScope::Globals)) => [].as_slice(),
        Some((attribute, AttributeScope::PrecedingParameters)) => {
          let end = attribute
            .arg_parameter()
            .and_then(|parameter| {
              locals
                .iter()
                .position(|(local, _)| *local == parameter.value)
            })
            .unwrap_or_default();

          &locals[..end]
        }
        Some((_, AttributeScope::Parameters)) | None => locals.as_slice(),
      };

      self.expression(view, document, globals, identifier, scope);
    }
  }

  fn reference(
    &mut self,
    view: &ModuleView,
    document: &Document,
    identifier: Node,
  ) {
    if identifier.is_missing()
      || self.get(&identifier).is_some()
      || document.is_attribute_keyword(&identifier)
    {
      return;
    }

    let Some(parent) = identifier.parent() else {
      return;
    };

    let name = document.get_node_text(&identifier);

    let binding = match parent.kind() {
      "alias" | "dependency" | "dependency_expression" | "recipe_header" => {
        Some(Binding::Recipe(Namepath::from_node(&identifier, document)))
      }
      "assignment" => Some(Binding::Variable(name)),
      "attribute" => Builtin::attribute(&name).map(Binding::Builtin),
      "function_call" | "assert_expression" => {
        if view.functions().get(&name).is_some() {
          Some(Binding::Function(name))
        } else {
          Builtin::function(&name).map(Binding::Builtin)
        }
      }
      "function_definition" => Some(Binding::Function(name)),
      "module_path" => {
        let segments = parent.find_all("^identifier");

        (segments.last() == Some(&identifier))
          .then(|| Binding::Recipe(Namepath::from_node(&parent, document)))
      }
      "setting" => Builtin::setting(&name).map(Binding::Builtin),
      _ => None,
    };

    if let Some(binding) = binding {
      self.bind(document, &identifier, binding, false);
    }
  }

  pub(crate) fn unresolved_identifiers(
    &self,
  ) -> impl Iterator<Item = (&TextNode, &Option<String>)> {
    self
      .identifiers
      .iter()
      .filter_map(|bound| match &bound.binding {
        Binding::Unresolved { suggestion } => {
          Some((&bound.identifier, suggestion))
        }
        _ => None,
      })
  }

  pub(crate) fn used_parameters(&self) -> impl Iterator<Item = &Parameter> {
    self
      .identifiers
      .iter()
      .filter(|bound| bound.expression)
      .filter_map(|bound| match &bound.binding {
        Binding::Parameter(parameter) => Some(parameter),
        _ => None,
      })
  }
}
