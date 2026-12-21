use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Glob {
  components: Vec<GlobComponent>,
  pub(crate) prefix: String,
}

impl Glob {
  pub(crate) fn matches(
    &self,
    base: PathBuf,
    filesystem: &dyn Filesystem,
  ) -> Vec<PathBuf> {
    let mut candidates = vec![base];

    for component in &self.components {
      candidates = candidates
        .into_iter()
        .flat_map(|directory| {
          if let Some(literal) = component.literal() {
            return vec![directory.join(literal)];
          }

          filesystem
            .read_dir(&directory)
            .unwrap_or_default()
            .into_iter()
            .filter(|path| {
              path
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| component.is_match(name))
            })
            .collect()
        })
        .collect();
    }

    candidates.retain(|candidate| {
      filesystem.is_file(candidate) || filesystem.read_dir(candidate).is_ok()
    });

    candidates.sort();

    candidates
  }

  pub(crate) fn parse(text: &str) -> Result<Self, GlobError> {
    let mut components = text
      .split('/')
      .map(GlobComponent::parse)
      .collect::<Result<Vec<_>, _>>()?;

    let literals = components
      .iter()
      .take_while(|component| component.literal().is_some())
      .count();

    let prefix = text.split_inclusive('/').take(literals).collect();

    components.drain(..literals);

    for component in &components {
      match component.literal() {
        Some("") => return Err(GlobError::EmptyComponent),
        Some(".") => return Err(GlobError::CurrentDirectory),
        Some("..") => return Err(GlobError::ParentDirectory),
        _ => {}
      }
    }

    Ok(Self { components, prefix })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn matches() {
    #[track_caller]
    fn case(pattern: &str, expected: &[&str]) {
      let filesystem = MemoryFilesystem::new(
        [
          "foo/a.just",
          "foo/b.just",
          "foo/c.txt",
          "foo/.d.just",
          "foo/bar/justfile",
          "foo/baz/qux",
        ]
        .map(|path| (PathBuf::from("/").join(path), String::new())),
      );

      let glob = Glob::parse(pattern).unwrap();

      assert_eq!(
        glob.matches(PathBuf::from("/").join(&glob.prefix), &filesystem),
        expected
          .iter()
          .map(|path| PathBuf::from("/").join(path))
          .collect::<Vec<_>>(),
      );
    }

    case("foo/*.just", &["foo/a.just", "foo/b.just"]);
    case("foo/.*", &["foo/.d.just"]);
    case("foo/*/justfile", &["foo/bar/justfile"]);
    case(
      "foo/*",
      &[
        "foo/a.just",
        "foo/b.just",
        "foo/bar",
        "foo/baz",
        "foo/c.txt",
      ],
    );
    case("foo/a.just", &["foo/a.just"]);
    case("bar/*", &[]);
  }

  #[test]
  fn parse() {
    #[track_caller]
    fn case(text: &str, prefix: &str, components: &[&str]) {
      assert_eq!(
        Glob::parse(text).unwrap(),
        Glob {
          components: components
            .iter()
            .map(|component| GlobComponent::parse(component).unwrap())
            .collect(),
          prefix: prefix.into(),
        },
      );
    }

    case("", "", &[]);
    case("foo/bar", "foo/bar", &[]);
    case("/foo//bar/", "/foo//bar/", &[]);
    case("*", "", &["*"]);
    case("~/foo/*.just", "~/foo/", &["*.just"]);
    case("../foo/./*", "../foo/./", &["*"]);
    case("foo/*/bar/*", "foo/", &["*", "bar", "*"]);
  }

  #[test]
  fn parse_error() {
    #[track_caller]
    fn case(text: &str, expected: GlobError) {
      assert_eq!(Glob::parse(text).unwrap_err(), expected);
    }

    case("foo\\*.just", GlobError::Backslash);
    case("*/./foo", GlobError::CurrentDirectory);
    case("*/", GlobError::EmptyComponent);
    case("*//foo", GlobError::EmptyComponent);
    case("*/..", GlobError::ParentDirectory);
    case("**", GlobError::Recursive);
    case("foo/**/bar", GlobError::Recursive);
    case("foo?", GlobError::Reserved { character: '?' });
    case("foo{", GlobError::Reserved { character: '{' });
  }
}
