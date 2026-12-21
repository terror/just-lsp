use super::*;

define_rule! {
  InvalidImportPathRule {
    id: "invalid-import-path",
    title: "invalid import path",
    severity: Error,
  }
}

impl InvalidImportPathRule {
  fn glob(context: &RuleContext<'_>, import: &Import) -> Option<String> {
    let filesystem = context.filesystem();

    match import.glob(&context.document().uri, filesystem) {
      Ok(Some(paths)) if import.is_enabled() => {
        if let Some(path) = paths.iter().find(|path| !filesystem.is_file(path))
        {
          Some(format!("Glob import matched non-file `{}`", path.display()))
        } else if paths.is_empty() && !import.optional {
          Some("Glob import matched no files".into())
        } else {
          None
        }
      }
      Err(Error::GlobShellExpanded) => {
        Some(Error::GlobShellExpanded.to_string())
      }
      Err(error @ Error::GlobParse(_)) if import.is_enabled() => {
        Some(error.to_string())
      }
      _ => None,
    }
  }

  fn run(context: &RuleContext<'_>) -> Vec<Diagnostic> {
    let document = context.document();

    document
      .imports()
      .into_iter()
      .filter_map(|import| {
        if import.is_dynamic() {
          return Some(Diagnostic::new(
            "Expected keyword `x` but found identifier `f`",
            import.path.range,
          ));
        }

        if import.glob {
          return Self::glob(context, &import)
            .map(|message| Diagnostic::new(message, import.path.range));
        }

        let message = match import.resolve(&document.uri) {
          Ok(Some(path))
            if import.is_enabled()
              && !import.optional
              && !context.loads(&path) =>
          {
            format!("Import path does not exist: `{}`", path.display())
          }
          Err(Error::EmptyImportPath)
            if import.optional || !import.is_enabled() =>
          {
            return None;
          }
          Err(Error::InvalidStringEscape) => return None,
          Err(error) => error.to_string(),
          _ => return None,
        };

        Some(Diagnostic::new(message, import.path.range))
      })
      .collect()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc};

  #[test]
  fn import_directory_path() {
    let expected = if cfg!(windows) {
      "Import path does not exist: `C:\\.`"
    } else {
      "Import path does not exist: `/.`"
    };

    AnalyzerTest::new("import '.'")
      .error(expected, lsp::Range::at(0, 7, 0, 10))
      .run();
  }

  #[test]
  fn import_disabled_paths_are_ignored() {
    #[track_caller]
    fn case(path: &str) {
      let attribute = if cfg!(windows) { "unix" } else { "windows" };

      AnalyzerTest::new(&format!("[{attribute}]\nimport {path}\n")).run();
    }

    case("'foo.just'");
    case("x'foo.just'");
    case("''");
    case("x''");
  }

  #[test]
  fn import_format_string() {
    AnalyzerTest::new("import f'foo'")
      .error(
        "Expected keyword `x` but found identifier `f`",
        lsp::Range::at(0, 7, 0, 13),
      )
      .run();
  }

  #[test]
  fn import_glob() {
    #[track_caller]
    fn case(
      content: &str,
      files: &[(&'static str, &str)],
      errors: &[(&str, lsp::Range)],
    ) {
      let test = files.iter().fold(
        AnalyzerTest::new(&format!("set unstable\n{content}")),
        |test, (path, content)| test.file(path, content),
      );

      errors
        .iter()
        .fold(test, |test, (message, range)| test.error(message, *range))
        .run();
    }

    let disabled = if cfg!(windows) { "unix" } else { "windows" };

    let directory = if cfg!(windows) {
      "C:\\foo\\bar"
    } else {
      "/foo/bar"
    };

    case(
      "import glob 'foo/*.just'\n\nbar: a b\n",
      &[
        ("foo/a.just", "a:"),
        ("foo/b.just", "b:"),
        ("foo/c.txt", ""),
      ],
      &[],
    );

    case("import? glob 'foo/*.just'\n", &[], &[]);

    case(&format!("[{disabled}]\nimport glob 'foo/**'\n"), &[], &[]);

    case(
      "import glob 'foo/*.just'\n",
      &[],
      &[("Glob import matched no files", lsp::Range::at(1, 12, 1, 24))],
    );

    case(
      "import? glob 'foo/*'\n",
      &[("foo/bar/baz.just", "")],
      &[(
        &format!("Glob import matched non-file `{directory}`"),
        lsp::Range::at(1, 13, 1, 20),
      )],
    );

    case(
      "import glob 'foo/**'\n",
      &[],
      &[(
        "Failed to parse glob: `**` is reserved",
        lsp::Range::at(1, 12, 1, 20),
      )],
    );

    case(
      &format!("[{disabled}]\nimport glob x'foo/*'\n"),
      &[],
      &[(
        "Glob patterns cannot be shell-expanded strings",
        lsp::Range::at(2, 12, 2, 20),
      )],
    );
  }

  #[test]
  fn import_invalid_path() {
    let expected = if cfg!(windows) {
      "Import path does not exist: `C:\\foo?bar.just`"
    } else {
      "Import path does not exist: `/foo?bar.just`"
    };

    AnalyzerTest::new(indoc! {
      "
      import 'foo?bar.just'
      "
    })
    .error(expected, lsp::Range::at(0, 7, 0, 21))
    .run();
  }

  #[test]
  fn import_optional_invalid_path() {
    AnalyzerTest::new(indoc! {
      "
      import? 'foo?bar.just'
      "
    })
    .run();
  }

  #[test]
  fn import_paths_use_filesystem() {
    AnalyzerTest::new("import 'foo.just'")
      .file("foo.just", "")
      .run();

    let expected = if cfg!(windows) {
      "Import path does not exist: `C:\\foo.just`"
    } else {
      "Import path does not exist: `/foo.just`"
    };

    AnalyzerTest::new("import 'foo.just'")
      .error(expected, lsp::Range::at(0, 7, 0, 17))
      .run();

    let expected = if cfg!(windows) {
      "Import path does not exist: `C:\\foo`"
    } else {
      "Import path does not exist: `/foo`"
    };

    AnalyzerTest::new("import 'foo'")
      .file("foo/bar.just", "")
      .error(expected, lsp::Range::at(0, 7, 0, 12))
      .run();
  }

  #[test]
  fn import_shell_expanded_string_path_is_checked() {
    let expected = if cfg!(windows) {
      "Import path does not exist: `C:\\nonexistent.just`"
    } else {
      "Import path does not exist: `/nonexistent.just`"
    };

    AnalyzerTest::new(indoc! {
      "
      import x'nonexistent.just'
      "
    })
    .error(expected, lsp::Range::at(0, 7, 0, 26))
    .run();
  }
}
