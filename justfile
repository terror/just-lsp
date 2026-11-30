set dotenv-load

export CARGO_MSG_LIMIT := '1'

export AR := if os() == 'macos' {
  shell('rustc --print sysroot') / 'lib/rustlib' / arch() + '-apple-darwin/bin/llvm-ar'
} else {
  env('AR', '')
}

default:
	just --list

alias f := fmt
alias r := run
alias t := test

all: build test clippy fmt-check

[group: 'dev']
build:
  cargo build

[group: 'dev']
build-wasm:
  ./bin/build-wasm

[group: 'check']
check:
 cargo check

[group: 'check']
ci: test clippy forbid
  cargo fmt --all -- --check
  cargo update --locked --package just-lsp

[group: 'check']
clippy:
  cargo clippy --all --all-targets

[group: 'format']
fmt:
  cargo fmt

[group: 'format']
fmt-check:
  cargo fmt --all -- --check

[group: 'check']
forbid:
  ./bin/forbid

[group: 'test']
[working-directory: 'fuzz']
fuzz target='analyze' *args:
  CC=clang CFLAGS='-fsanitize-coverage=inline-8bit-counters,pc-table,trace-cmp' \
    cargo +nightly fuzz run --sanitizer none {{ target }} {{ args }}

[group: 'dev']
install:
  cargo install -f just-lsp

[group: 'dev']
install-dev-deps:
  cargo install cargo-watch

[group: 'release']
publish:
  ./bin/publish

[group: 'dev']
run *args:
  cargo run {{ args }}

[group: 'test']
test:
  cargo test --all --all-targets

[group: 'test']
test-release-workflow:
  -git tag -d test-release
  -git push origin :test-release
  git tag test-release
  git push origin test-release

[group: 'release']
update-changelog:
  echo >> CHANGELOG.md
  git log --pretty='format:- %s' >> CHANGELOG.md

[group: 'dev']
update-parser:
  cd vendor/tree-sitter-just && tree-sitter generate
  echo >> vendor/tree-sitter-just/src/node-types.json
  cd vendor/tree-sitter-just && tree-sitter test
  cargo test

[group: 'dev']
watch +COMMAND='test':
  cargo watch --clear --exec "{{COMMAND}}"

[group: 'web']
[working-directory: 'www']
web-build: build-wasm
  bun run build

[group: 'web']
[working-directory: 'www']
web-dev: build-wasm
  bun run dev

[group: 'web']
[working-directory: 'www']
web-fmt:
  bun run format

[group: 'web']
[working-directory: 'www']
web-install:
  bun install
