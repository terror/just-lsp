#![no_main]

use {
  just_lsp::tree_sitter_just, libfuzzer_sys::fuzz_target, tree_sitter::Parser,
};

fuzz_target!(|source: &[u8]| {
  let mut parser = Parser::new();

  parser.set_language(&unsafe { tree_sitter_just() }).unwrap();

  parser.parse(source, None);
});
