#![no_main]

use {
  just_lsp::{Analyzer, Document},
  libfuzzer_sys::fuzz_target,
};

fuzz_target!(|source: &str| {
  let document = Document::from(source);

  let _ = Analyzer {
    config: None,
    view: (&document).into(),
  }
  .analyze();
});
