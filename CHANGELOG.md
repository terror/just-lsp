# Changelog

## [0.13.1](https://github.com/terror/just-lsp/releases/tag/0.13.1) - 2026-12-11

### Fixed

- Only run `find_unknown_kind` test with debug assertions ([#996](https://github.com/terror/just-lsp/pull/996) by [terror](https://github.com/terror))

### Misc

- Bump cc from 1.12.0 to 1.13.0 ([#994](https://github.com/terror/just-lsp/pull/994) by [app/dependabot](https://github.com/app/dependabot))
- Simplify folding range construction ([#992](https://github.com/terror/just-lsp/pull/992) by [terror](https://github.com/terror))
- Parse declarations with `from_node` constructors ([#991](https://github.com/terror/just-lsp/pull/991) by [terror](https://github.com/terror))
- Derive rule enablement from configured severity ([#990](https://github.com/terror/just-lsp/pull/990) by [terror](https://github.com/terror))
- Bump clap from 4.6.9 to 4.6.10 ([#989](https://github.com/terror/just-lsp/pull/989) by [app/dependabot](https://github.com/app/dependabot))
- Bump anyhow from 1.0.104 to 1.0.105 ([#988](https://github.com/terror/just-lsp/pull/988) by [app/dependabot](https://github.com/app/dependabot))
- Bump toml from 1.2.2+spec-1.1.0 to 1.2.3+spec-1.1.0 ([#987](https://github.com/terror/just-lsp/pull/987) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.11.3 to 1.12.0 ([#986](https://github.com/terror/just-lsp/pull/986) by [app/dependabot](https://github.com/app/dependabot))
- Update fuzz lockfile to 0.13.0 ([#985](https://github.com/terror/just-lsp/pull/985) by [terror](https://github.com/terror))

## [0.13.0](https://github.com/terror/just-lsp/releases/tag/0.13.0) - 2026-11-30

### Added

- Support workspace/didChangeConfiguration ([#982](https://github.com/terror/just-lsp/pull/982) by [terror](https://github.com/terror))
- Add semantic tokens range support ([#980](https://github.com/terror/just-lsp/pull/980) by [terror](https://github.com/terror))
- Add workspace symbol support ([#978](https://github.com/terror/just-lsp/pull/978) by [terror](https://github.com/terror))
- Add selection range support ([#975](https://github.com/terror/just-lsp/pull/975) by [terror](https://github.com/terror))
- Report format string module paths ([#960](https://github.com/terror/just-lsp/pull/960) by [terror](https://github.com/terror))
- Report out-of-range unicode escapes ([#924](https://github.com/terror/just-lsp/pull/924) by [terror](https://github.com/terror))
- Report extraneous attributes ([#926](https://github.com/terror/just-lsp/pull/926) by [terror](https://github.com/terror))

### Fixed

- Accept shebangs without a recognizable language ([#965](https://github.com/terror/just-lsp/pull/965) by [terror](https://github.com/terror))
- Reject chained comparisons and repeated `&&` in the grammar ([#964](https://github.com/terror/just-lsp/pull/964) by [terror](https://github.com/terror))
- Improve scanner error recovery ([#963](https://github.com/terror/just-lsp/pull/963) by [terror](https://github.com/terror))
- Parse NUL bytes in strings, comments, and shebangs ([#962](https://github.com/terror/just-lsp/pull/962) by [terror](https://github.com/terror))
- Match just for regex match operands and assert arguments ([#959](https://github.com/terror/just-lsp/pull/959) by [terror](https://github.com/terror))
- Match just for CRLF and unpaired carriage returns ([#961](https://github.com/terror/just-lsp/pull/961) by [terror](https://github.com/terror))
- Match just for item line endings and indentation ([#958](https://github.com/terror/just-lsp/pull/958) by [terror](https://github.com/terror))
- Match just for sigil-only recipe lines and brace runs ([#957](https://github.com/terror/just-lsp/pull/957) by [terror](https://github.com/terror))
- Allow delimiter quotes inside indented strings ([#956](https://github.com/terror/just-lsp/pull/956) by [terror](https://github.com/terror))
- Respect OS attributes when resolving declarations and settings ([#955](https://github.com/terror/just-lsp/pull/955) by [terror](https://github.com/terror))
- Track recipe parameter usage through bindings ([#938](https://github.com/terror/just-lsp/pull/938) by [terror](https://github.com/terror))
- Declare attribute expression scopes in the builtin catalogue ([#937](https://github.com/terror/just-lsp/pull/937) by [terror](https://github.com/terror))
- Search every module context in workspace queries ([#936](https://github.com/terror/just-lsp/pull/936) by [terror](https://github.com/terror))
- Report missing newline between items on the same line ([#923](https://github.com/terror/just-lsp/pull/923) by [terror](https://github.com/terror))
- Reject combining guard and infallible sigils ([#918](https://github.com/terror/just-lsp/pull/918) by [terror](https://github.com/terror))
- Reject empty interpreter setting arrays ([#925](https://github.com/terror/just-lsp/pull/925) by [terror](https://github.com/terror))
- Reject repeated `&&` in recipe dependencies ([#914](https://github.com/terror/just-lsp/pull/914) by [terror](https://github.com/terror))
- Reject format string import paths ([#915](https://github.com/terror/just-lsp/pull/915) by [terror](https://github.com/terror))
- Skip `[private]` and `eager` variables in `unused-variable` ([#921](https://github.com/terror/just-lsp/pull/921) by [terror](https://github.com/terror))
- Count `[parallel]` dependencies per `&&` group and allow mapped dependencies ([#922](https://github.com/terror/just-lsp/pull/922) by [terror](https://github.com/terror))
- Respect OS attributes in `alias-recipe-conflict` ([#916](https://github.com/terror/just-lsp/pull/916) by [terror](https://github.com/terror))
- Gate `set lists` behind `set unstable` regardless of value ([#919](https://github.com/terror/just-lsp/pull/919) by [terror](https://github.com/terror))
- Reject chained comparisons and operators after `if` expressions ([#927](https://github.com/terror/just-lsp/pull/927) by [terror](https://github.com/terror))
- Validate `[arg]` attribute options ([#928](https://github.com/terror/just-lsp/pull/928) by [terror](https://github.com/terror))
- Check indentation in script recipes ([#917](https://github.com/terror/just-lsp/pull/917) by [terror](https://github.com/terror))
- Count `*` variadic parameters with `min` as required dependency arguments ([#920](https://github.com/terror/just-lsp/pull/920) by [terror](https://github.com/terror))
- Fix inaccurate builtin hover text ([#913](https://github.com/terror/just-lsp/pull/913) by [terror](https://github.com/terror))
- Remove `dotenv-path-filename-conflict` rule ([#912](https://github.com/terror/just-lsp/pull/912) by [terror](https://github.com/terror))
- Report duplicate `[default]` recipes across imports ([#911](https://github.com/terror/just-lsp/pull/911) by [terror](https://github.com/terror))
- Rename and find references across every project importing a file ([#908](https://github.com/terror/just-lsp/pull/908) by [terror](https://github.com/terror))
- Run recipes with null standard input ([#907](https://github.com/terror/just-lsp/pull/907) by [terror](https://github.com/terror))

### Misc

- Document workspace/didChangeConfiguration support ([#983](https://github.com/terror/just-lsp/pull/983) by [terror](https://github.com/terror))
- Add fuzz targets for parsing and analysis ([#979](https://github.com/terror/just-lsp/pull/979) by [terror](https://github.com/terror))
- Check vendored parser in CI ([#977](https://github.com/terror/just-lsp/pull/977) by [terror](https://github.com/terror))
- Trim vendored parser to what just-lsp uses ([#976](https://github.com/terror/just-lsp/pull/976) by [terror](https://github.com/terror))
- Simplify vendored grammar and scanner ([#974](https://github.com/terror/just-lsp/pull/974) by [terror](https://github.com/terror))
- Rebuild playground tree-sitter wasm ([#973](https://github.com/terror/just-lsp/pull/973) by [terror](https://github.com/terror))
- Regenerate parser without `just gen` ([#972](https://github.com/terror/just-lsp/pull/972) by [terror](https://github.com/terror))
- Add generic `Declarations` type for resolved symbols ([#971](https://github.com/terror/just-lsp/pull/971) by [terror](https://github.com/terror))
- Deduplicate server notification handlers with `update` ([#970](https://github.com/terror/just-lsp/pull/970) by [terror](https://github.com/terror))
- Document `lsp_position_to_char` and `rope_ext` module ([#967](https://github.com/terror/just-lsp/pull/967) by [terror](https://github.com/terror))
- Share item helpers with a `Declaration` trait ([#966](https://github.com/terror/just-lsp/pull/966) by [terror](https://github.com/terror))
- Route rule queries through `RuleContext` with explicit scopes ([#952](https://github.com/terror/just-lsp/pull/952) by [terror](https://github.com/terror))
- Add docs for missing analysis rules ([#951](https://github.com/terror/just-lsp/pull/951) by [terror](https://github.com/terror))
- Make severity a rule property ([#950](https://github.com/terror/just-lsp/pull/950) by [terror](https://github.com/terror))
- Move rule `run` bodies out of `define_rule!` ([#949](https://github.com/terror/just-lsp/pull/949) by [terror](https://github.com/terror))
- Expand public API documentation ([#948](https://github.com/terror/just-lsp/pull/948) by [terror](https://github.com/terror))
- Use `AnalyzerTest` in module and import rule tests ([#947](https://github.com/terror/just-lsp/pull/947) by [terror](https://github.com/terror))
- Construct diagnostics in rules instead of `RuleContext` ([#945](https://github.com/terror/just-lsp/pull/945) by [terror](https://github.com/terror))
- Move `is_declaration` onto `NodeExt` ([#944](https://github.com/terror/just-lsp/pull/944) by [terror](https://github.com/terror))
- Expand `Resolver` method documentation ([#943](https://github.com/terror/just-lsp/pull/943) by [terror](https://github.com/terror))
- Move `definition` onto `Symbol` ([#942](https://github.com/terror/just-lsp/pull/942) by [terror](https://github.com/terror))
- Move `refers_to` onto `Binding` ([#941](https://github.com/terror/just-lsp/pull/941) by [terror](https://github.com/terror))
- Move `UrlExt::normalize` into `url_ext` ([#940](https://github.com/terror/just-lsp/pull/940) by [terror](https://github.com/terror))
- Store parameter declarations in bindings ([#939](https://github.com/terror/just-lsp/pull/939) by [terror](https://github.com/terror))
- Move language feature queries from `Server` to `Workspace` ([#935](https://github.com/terror/just-lsp/pull/935) by [terror](https://github.com/terror))
- Index builtin lookups by name ([#934](https://github.com/terror/just-lsp/pull/934) by [terror](https://github.com/terror))
- Bump cc from 1.11.2 to 1.11.3 ([#933](https://github.com/terror/just-lsp/pull/933) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.6.7 to 4.6.9 ([#932](https://github.com/terror/just-lsp/pull/932) by [app/dependabot](https://github.com/app/dependabot))
- Bump toml from 1.2.1+spec-1.1.0 to 1.2.2+spec-1.1.0 ([#931](https://github.com/terror/just-lsp/pull/931) by [app/dependabot](https://github.com/app/dependabot))
- Validate tree-sitter selector kinds in debug builds ([#930](https://github.com/terror/just-lsp/pull/930) by [terror](https://github.com/terror))
- Colocate analyzer tests with their rules ([#929](https://github.com/terror/just-lsp/pull/929) by [terror](https://github.com/terror))
- Document module support and recent analysis changes ([#906](https://github.com/terror/just-lsp/pull/906) by [terror](https://github.com/terror))

## [0.12.0](https://github.com/terror/just-lsp/releases/tag/0.12.0) - 2026-11-23

### Added

- Discover parent justfile when opening imported files ([#895](https://github.com/terror/just-lsp/pull/895) by [terror](https://github.com/terror))
- Reload files changed on disk ([#890](https://github.com/terror/just-lsp/pull/890) by [terror](https://github.com/terror))
- Report ambiguous module source files ([#888](https://github.com/terror/just-lsp/pull/888) by [terror](https://github.com/terror))
- Report module redefinitions ([#892](https://github.com/terror/just-lsp/pull/892) by [terror](https://github.com/terror))
- Report circular imports ([#898](https://github.com/terror/just-lsp/pull/898) by [terror](https://github.com/terror))
- Report circular variable dependencies ([#900](https://github.com/terror/just-lsp/pull/900) by [terror](https://github.com/terror))
- Highlight module paths, alias targets, assert, and timestamp ([#889](https://github.com/terror/just-lsp/pull/889) by [terror](https://github.com/terror))
- Report missing module source files ([#885](https://github.com/terror/just-lsp/pull/885) by [terror](https://github.com/terror))
- Add support for `dry-run` setting ([#865](https://github.com/terror/just-lsp/pull/865) by [terror](https://github.com/terror))
- Analyze documents in their module contexts ([#862](https://github.com/terror/just-lsp/pull/862) by [terror](https://github.com/terror))
- Resolve module paths in dependencies and aliases ([#860](https://github.com/terror/just-lsp/pull/860) by [terror](https://github.com/terror))
- Cache document dependencies and load modules ([#857](https://github.com/terror/just-lsp/pull/857) by [terror](https://github.com/terror))

### Fixed

- Recognize positional argument slices in `unused-recipe-parameter` ([#843](https://github.com/terror/just-lsp/pull/843) by [zerone0x](https://github.com/zerone0x))
- Normalize incoming document URIs ([#887](https://github.com/terror/just-lsp/pull/887) by [terror](https://github.com/terror))
- Point `windows-powershell` deprecation at `[windows]` set shell ([#893](https://github.com/terror/just-lsp/pull/893) by [terror](https://github.com/terror))
- Check import paths against loaded documents ([#896](https://github.com/terror/just-lsp/pull/896) by [terror](https://github.com/terror))
- Parse shebangs with slash-prefixed operands ([#882](https://github.com/terror/just-lsp/pull/882) by [terror](https://github.com/terror))
- Run recipes from the project root ([#880](https://github.com/terror/just-lsp/pull/880) by [terror](https://github.com/terror))
- Flag one-or-more variadic parameters after defaults ([#884](https://github.com/terror/just-lsp/pull/884) by [terror](https://github.com/terror))
- Report numeric literals as syntax errors ([#883](https://github.com/terror/just-lsp/pull/883) by [terror](https://github.com/terror))
- Fix stale builtin docs ([#886](https://github.com/terror/just-lsp/pull/886) by [terror](https://github.com/terror))
- Respect `ignore-comments` when resolving recipe lines ([#867](https://github.com/terror/just-lsp/pull/867) by [terror](https://github.com/terror))
- Skip options in parameter order check ([#866](https://github.com/terror/just-lsp/pull/866) by [terror](https://github.com/terror))
- Parse shebang interpolations and slash-prefixed operands ([#876](https://github.com/terror/just-lsp/pull/876) by [terror](https://github.com/terror))
- Allow keywords as names ([#875](https://github.com/terror/just-lsp/pull/875) by [terror](https://github.com/terror))
- Parse `unexport` followed by a recipe as an unexport ([#874](https://github.com/terror/just-lsp/pull/874) by [terror](https://github.com/terror))
- Allow aliases to target modules ([#864](https://github.com/terror/just-lsp/pull/864) by [terror](https://github.com/terror))
- Walk syntax tree iteratively in recursive rules ([#854](https://github.com/terror/just-lsp/pull/854) by [terror](https://github.com/terror))
- Ignore attribute strings in import paths ([#852](https://github.com/terror/just-lsp/pull/852) by [terror](https://github.com/terror))

### Misc

- Load test projects with project loader ([#901](https://github.com/terror/just-lsp/pull/901) by [terror](https://github.com/terror))
- Read local declarations from module symbol table ([#902](https://github.com/terror/just-lsp/pull/902) by [terror](https://github.com/terror))
- Skip Vercel deploy when rate limited ([#894](https://github.com/terror/just-lsp/pull/894) by [terror](https://github.com/terror))
- Cache called functions per module ([#897](https://github.com/terror/just-lsp/pull/897) by [terror](https://github.com/terror))
- Share arg attribute parameter name parsing ([#881](https://github.com/terror/just-lsp/pull/881) by [terror](https://github.com/terror))
- Move filesystem implementations into filesystem module ([#879](https://github.com/terror/just-lsp/pull/879) by [terror](https://github.com/terror))
- Rename module-era identifiers ([#872](https://github.com/terror/just-lsp/pull/872) by [terror](https://github.com/terror))
- Remove test-only `Workspace::config` ([#871](https://github.com/terror/just-lsp/pull/871) by [terror](https://github.com/terror))
- Bind recipes to namepaths ([#870](https://github.com/terror/just-lsp/pull/870) by [terror](https://github.com/terror))
- Resolve module files from candidates ([#869](https://github.com/terror/just-lsp/pull/869) by [terror](https://github.com/terror))
- Cache bindings per module document ([#877](https://github.com/terror/just-lsp/pull/877) by [terror](https://github.com/terror))
- Remove recursive `lsp_position_to_char` default ([#868](https://github.com/terror/just-lsp/pull/868) by [terror](https://github.com/terror))
- Read documents through a filesystem trait ([#863](https://github.com/terror/just-lsp/pull/863) by [terror](https://github.com/terror))
- Resolve names in a single pass ([#861](https://github.com/terror/just-lsp/pull/861) by [terror](https://github.com/terror))
- Build module symbol tables once ([#858](https://github.com/terror/just-lsp/pull/858) by [terror](https://github.com/terror))
- Clean up project types ([#856](https://github.com/terror/just-lsp/pull/856) by [terror](https://github.com/terror))
- Route server queries through `Workspace` ([#855](https://github.com/terror/just-lsp/pull/855) by [terror](https://github.com/terror))
- Derive `PartialEq` for `SettingKind` ([#853](https://github.com/terror/just-lsp/pull/853) by [terror](https://github.com/terror))
- Use `map_or_default` to fix clippy errors ([#851](https://github.com/terror/just-lsp/pull/851) by [terror](https://github.com/terror))
- Bump cc from 1.11.1 to 1.11.2 ([#850](https://github.com/terror/just-lsp/pull/850) by [app/dependabot](https://github.com/app/dependabot))

## [0.11.2](https://github.com/terror/just-lsp/releases/tag/0.11.2) - 2026-11-16

### Fixed

- Fix function calls in dependency arguments ([#845](https://github.com/terror/just-lsp/pull/845) by [terror](https://github.com/terror))
- Respect `includeDeclaration` in reference requests ([#822](https://github.com/terror/just-lsp/pull/822) by [zerone0x](https://github.com/zerone0x))
- Fix dependency argument counts for flag parameters ([#827](https://github.com/terror/just-lsp/pull/827) by [terror](https://github.com/terror))

### Misc

- Fix production web deployment configuration ([#847](https://github.com/terror/just-lsp/pull/847) by [terror](https://github.com/terror))
- Skip Vercel deployments for fork pull requests ([#846](https://github.com/terror/just-lsp/pull/846) by [terror](https://github.com/terror))
- Bump toml from 1.1.8+spec-1.1.0 to 1.2.1+spec-1.1.0 ([#842](https://github.com/terror/just-lsp/pull/842) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.10.0 to 1.11.1 ([#841](https://github.com/terror/just-lsp/pull/841) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.27.1 to 0.27.2 ([#840](https://github.com/terror/just-lsp/pull/840) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter from 0.27.1 to 0.27.2 ([#839](https://github.com/terror/just-lsp/pull/839) by [app/dependabot](https://github.com/app/dependabot))
- Document editor configuration with `just-lsp.toml` ([#838](https://github.com/terror/just-lsp/pull/838) by [terror](https://github.com/terror))
- Fix deprecation warning for the source item ordering clippy option ([#837](https://github.com/terror/just-lsp/pull/837) by [fgimian](https://github.com/fgimian))

## [0.11.1](https://github.com/terror/just-lsp/releases/tag/0.11.1) - 2026-11-07

### Fixed

- Require `lists` for `min`, `max`, and `multiple` argument keywords ([#828](https://github.com/terror/just-lsp/pull/828) by [terror](https://github.com/terror))
- Validate attribute keyword ordering and duplicates ([#829](https://github.com/terror/just-lsp/pull/829) by [terror](https://github.com/terror))
- Reject invalid indentation setting whitespace ([#830](https://github.com/terror/just-lsp/pull/830) by [terror](https://github.com/terror))
- Allow empty attribute argument lists and trailing commas ([#826](https://github.com/terror/just-lsp/pull/826) by [terror](https://github.com/terror))
- Allow short attribute keyword without a value ([#825](https://github.com/terror/just-lsp/pull/825) by [terror](https://github.com/terror))

### Misc

- Update rustix to 1.1.6 ([#824](https://github.com/terror/just-lsp/pull/824) by [hannesbraun](https://github.com/hannesbraun))
- Bump pypa/gh-action-pypi-publish from 1.14.2 to 1.14.3 in /.github/workflows ([#821](https://github.com/terror/just-lsp/pull/821) by [app/dependabot](https://github.com/app/dependabot))

## [0.11.0](https://github.com/terror/just-lsp/releases/tag/0.11.0) - 2026-10-28

### Added

- Support configuration via `just-lsp.toml` ([#799](https://github.com/terror/just-lsp/pull/799) by [terror](https://github.com/terror))

### Misc

- Bump tokio from 1.53.3 to 1.54.1 ([#818](https://github.com/terror/just-lsp/pull/818) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.8.0 to 1.10.0 ([#817](https://github.com/terror/just-lsp/pull/817) by [app/dependabot](https://github.com/app/dependabot))
- Bump tokio from 1.53.2 to 1.53.3 ([#813](https://github.com/terror/just-lsp/pull/813) by [app/dependabot](https://github.com/app/dependabot))
- Bump toml from 1.1.6+spec-1.1.0 to 1.1.8+spec-1.1.0 ([#812](https://github.com/terror/just-lsp/pull/812) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.27.0 to 0.27.1 ([#814](https://github.com/terror/just-lsp/pull/814) by [app/dependabot](https://github.com/app/dependabot))
- Bump inventory from 0.3.24 to 0.3.25 ([#811](https://github.com/terror/just-lsp/pull/811) by [app/dependabot](https://github.com/app/dependabot))
- Show diagnostic examples as diffs ([#809](https://github.com/terror/just-lsp/pull/809) by [terror](https://github.com/terror))
- Bump tree-sitter from 0.27.0 to 0.27.1 ([#804](https://github.com/terror/just-lsp/pull/804) by [app/dependabot](https://github.com/app/dependabot))
- Bump serde_json from 1.0.151 to 1.0.154 ([#807](https://github.com/terror/just-lsp/pull/807) by [app/dependabot](https://github.com/app/dependabot))
- Bump indoc from 2.0.7 to 2.0.8 ([#806](https://github.com/terror/just-lsp/pull/806) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.6.0 to 1.8.0 ([#805](https://github.com/terror/just-lsp/pull/805) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-language from 0.1.8 to 0.1.9 ([#808](https://github.com/terror/just-lsp/pull/808) by [app/dependabot](https://github.com/app/dependabot))
- Fix redundant else lint in integration tests ([7769caf](https://github.com/terror/just-lsp/commit/7769cafe41174f3c778e8af725a03a4286a2c9e4) by [terror](https://github.com/terror))
- Bump tokio from 1.53.1 to 1.53.2 ([#802](https://github.com/terror/just-lsp/pull/802) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.5.1 to 1.6.0 ([#803](https://github.com/terror/just-lsp/pull/803) by [app/dependabot](https://github.com/app/dependabot))
- Remove unused import dependency metadata ([#797](https://github.com/terror/just-lsp/pull/797) by [warrenbhw](https://github.com/warrenbhw))
- Bump cc from 1.4.7 to 1.5.1 ([#801](https://github.com/terror/just-lsp/pull/801) by [app/dependabot](https://github.com/app/dependabot))
- Bump thiserror from 2.0.20 to 2.0.21 ([#800](https://github.com/terror/just-lsp/pull/800) by [app/dependabot](https://github.com/app/dependabot))

## [0.10.0](https://github.com/terror/just-lsp/releases/tag/0.10.0) - 2026-09-28

### Added

- Publish package to PyPI ([#788](https://github.com/terror/just-lsp/pull/788) by [terror](https://github.com/terror))
- Expose quickfixes in web playground ([#780](https://github.com/terror/just-lsp/pull/780) by [terror](https://github.com/terror))
- Add playground status bar ([#778](https://github.com/terror/just-lsp/pull/778) by [terror](https://github.com/terror))
- Add sample justfiles to playground ([#777](https://github.com/terror/just-lsp/pull/777) by [terror](https://github.com/terror))
- Make playground syntax pane collapsible ([#776](https://github.com/terror/just-lsp/pull/776) by [terror](https://github.com/terror))
- Add parser information dialog to playground ([#774](https://github.com/terror/just-lsp/pull/774) by [terror](https://github.com/terror))
- Confirm before resetting playground editor ([#768](https://github.com/terror/just-lsp/pull/768) by [terror](https://github.com/terror))
- Add reset button to web playground ([#767](https://github.com/terror/just-lsp/pull/767) by [terror](https://github.com/terror))
- Add hover information to web playground ([#766](https://github.com/terror/just-lsp/pull/766) by [terror](https://github.com/terror))
- Add inline diagnostics to web playground ([#756](https://github.com/terror/just-lsp/pull/756) by [terror](https://github.com/terror))
- Validate attributes using signatures ([#737](https://github.com/terror/just-lsp/pull/737) by [terror](https://github.com/terror))

### Fixed

- Fix screenshot in pypi readme ([#794](https://github.com/terror/just-lsp/pull/794) by [terror](https://github.com/terror))
- Keep playground settings header left-aligned ([#784](https://github.com/terror/just-lsp/pull/784) by [terror](https://github.com/terror))
- Preserve playground editor state across layout changes ([#772](https://github.com/terror/just-lsp/pull/772) by [terror](https://github.com/terror))
- Improve tree and settings accessibility ([#765](https://github.com/terror/just-lsp/pull/765) by [terror](https://github.com/terror))
- Consolidate editor configuration and fix indentation ([#758](https://github.com/terror/just-lsp/pull/758) by [terror](https://github.com/terror))
- Resolve attribute argument references correctly ([#738](https://github.com/terror/just-lsp/pull/738) by [terror](https://github.com/terror))
- Include integration tests in published package ([#731](https://github.com/terror/just-lsp/pull/731) by [terror](https://github.com/terror))

### Misc

- Move configuration into `Workspace` ([#793](https://github.com/terror/just-lsp/pull/793) by [terror](https://github.com/terror))
- Move document lifecycle orchestration into `Workspace` ([#792](https://github.com/terror/just-lsp/pull/792) by [terror](https://github.com/terror))
- Simplify tree traversal ([#791](https://github.com/terror/just-lsp/pull/791) by [terror](https://github.com/terror))
- Bump clap from 4.6.6 to 4.6.7 ([#785](https://github.com/terror/just-lsp/pull/785) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.4.5 to 1.4.7 ([#786](https://github.com/terror/just-lsp/pull/786) by [app/dependabot](https://github.com/app/dependabot))
- Refactor recipe body parsing ([#783](https://github.com/terror/just-lsp/pull/783) by [terror](https://github.com/terror))
- Refactor recipe dependency parsing ([#782](https://github.com/terror/just-lsp/pull/782) by [terror](https://github.com/terror))
- Remove `www` readme ([#781](https://github.com/terror/just-lsp/pull/781) by [terror](https://github.com/terror))
- Update editor settings interface ([#779](https://github.com/terror/just-lsp/pull/779) by [terror](https://github.com/terror))
- Remove playground resize handle ([#775](https://github.com/terror/just-lsp/pull/775) by [terror](https://github.com/terror))
- Pass custom `CodeMirror` theme through `theme` prop ([#773](https://github.com/terror/just-lsp/pull/773) by [terror](https://github.com/terror))
- Localize playground tree-sitter ownership ([#771](https://github.com/terror/just-lsp/pull/771) by [terror](https://github.com/terror))
- Simplify syntax highlight decoration construction ([#770](https://github.com/terror/just-lsp/pull/770) by [terror](https://github.com/terror))
- Simplify editor settings state ([#769](https://github.com/terror/just-lsp/pull/769) by [terror](https://github.com/terror))
- Simplify syntax highlighting extension ([#764](https://github.com/terror/just-lsp/pull/764) by [terror](https://github.com/terror))
- Share editor settings option lists ([#763](https://github.com/terror/just-lsp/pull/763) by [terror](https://github.com/terror))
- Lazy-load playground settings provider ([#762](https://github.com/terror/just-lsp/pull/762) by [terror](https://github.com/terror))
- Use Radix `DialogTrigger` for editor settings ([#761](https://github.com/terror/just-lsp/pull/761) by [terror](https://github.com/terror))
- Simplify settings persistence ([#760](https://github.com/terror/just-lsp/pull/760) by [terror](https://github.com/terror))
- Centralize editor colors in CSS variables ([#759](https://github.com/terror/just-lsp/pull/759) by [terror](https://github.com/terror))
- Update hover highlights without reconfiguring `CodeMirror` ([#757](https://github.com/terror/just-lsp/pull/757) by [terror](https://github.com/terror))
- Inline `TextNode::from_node` associated function ([#755](https://github.com/terror/just-lsp/pull/755) by [terror](https://github.com/terror))
- Document remaining `Document` methods ([#754](https://github.com/terror/just-lsp/pull/754) by [terror](https://github.com/terror))
- Simplify quickfixer test harness ([#753](https://github.com/terror/just-lsp/pull/753) by [terror](https://github.com/terror))
- Inline `Quickfixer::action` method ([#752](https://github.com/terror/just-lsp/pull/752) by [terror](https://github.com/terror))
- Compare complete LSP diagnostics in quickfixer ([#751](https://github.com/terror/just-lsp/pull/751) by [terror](https://github.com/terror))
- Return a new diagnostic when adding a quickfix ([#750](https://github.com/terror/just-lsp/pull/750) by [terror](https://github.com/terror))
- Inline `Diagnostic::new` method ([#749](https://github.com/terror/just-lsp/pull/749) by [terror](https://github.com/terror))
- Preserve typed attribute arguments ([#736](https://github.com/terror/just-lsp/pull/736) by [terror](https://github.com/terror))
- Move `Quickfixer` into the binary ([#748](https://github.com/terror/just-lsp/pull/748) by [terror](https://github.com/terror))
- Remove `ParameterJson` type ([#747](https://github.com/terror/just-lsp/pull/747) by [terror](https://github.com/terror))
- Make `ProjectLoader` crate-private ([#746](https://github.com/terror/just-lsp/pull/746) by [terror](https://github.com/terror))
- Make `Group` and `GroupSet` crate-private ([#745](https://github.com/terror/just-lsp/pull/745) by [terror](https://github.com/terror))
- Make `PointExt` crate-private ([#743](https://github.com/terror/just-lsp/pull/743) by [terror](https://github.com/terror))
- Make `Rule`, `RuleContext`, and `Scope` crate-private ([#744](https://github.com/terror/just-lsp/pull/744) by [terror](https://github.com/terror))
- Make `StrExt` crate-private ([#742](https://github.com/terror/just-lsp/pull/742) by [terror](https://github.com/terror))
- Make `Count` crate-private ([#741](https://github.com/terror/just-lsp/pull/741) by [terror](https://github.com/terror))
- Improve `Document` method documentation ([#740](https://github.com/terror/just-lsp/pull/740) by [terror](https://github.com/terror))
- Move document-dependent node helpers to Document ([#735](https://github.com/terror/just-lsp/pull/735) by [terror](https://github.com/terror))
- Optimize recipe dependency cycle analysis ([#734](https://github.com/terror/just-lsp/pull/734) by [terror](https://github.com/terror))
- Improve mobile navigation ([#733](https://github.com/terror/just-lsp/pull/733) by [terror](https://github.com/terror))
- Improve homepage resource links ([#732](https://github.com/terror/just-lsp/pull/732) by [terror](https://github.com/terror))

## [0.9.0](https://github.com/terror/just-lsp/releases/tag/0.9.0) - 2026-09-17

### Added

- Split recipe parameter validation rules ([#722](https://github.com/terror/just-lsp/pull/722) by [terror](https://github.com/terror))
- Report imported file diagnostics in analyze ([#695](https://github.com/terror/just-lsp/pull/695) by [terror](https://github.com/terror))
- Publish diagnostics across imported project files ([#685](https://github.com/terror/just-lsp/pull/685) by [terror](https://github.com/terror))

### Fixed

- Fix `windows-powershell` migration quickfix ([#729](https://github.com/terror/just-lsp/pull/729) by [terror](https://github.com/terror))
- Preserve recipe output whitespace ([#728](https://github.com/terror/just-lsp/pull/728) by [terror](https://github.com/terror))
- Run recipes from the selected justfile ([#727](https://github.com/terror/just-lsp/pull/727) by [terror](https://github.com/terror))
- Fix bare carriage return position handling ([#726](https://github.com/terror/just-lsp/pull/726) by [terror](https://github.com/terror))
- Fix `windows-shell` migration quickfix ([#725](https://github.com/terror/just-lsp/pull/725) by [terror](https://github.com/terror))
- Discard closed documents when their projects are unloaded ([#688](https://github.com/terror/just-lsp/pull/688) by [terror](https://github.com/terror))
- Complete import-aware parameter and dotenv analysis ([#687](https://github.com/terror/just-lsp/pull/687) by [terror](https://github.com/terror))
- Require shared-file quickfixes to work in every project ([#686](https://github.com/terror/just-lsp/pull/686) by [terror](https://github.com/terror))
- Respect disabled imports and diagnostic source files ([#684](https://github.com/terror/just-lsp/pull/684) by [terror](https://github.com/terror))
- Remove function names from variable scope ([#681](https://github.com/terror/just-lsp/pull/681) by [terror](https://github.com/terror))
- Analyze positional arguments only in recipe bodies ([#680](https://github.com/terror/just-lsp/pull/680) by [terror](https://github.com/terror))
- Fix multiline recipe interpolations after shell text ([#669](https://github.com/terror/just-lsp/pull/669) by [terror](https://github.com/terror))
- Fix recipe indentation diagnostics ([#668](https://github.com/terror/just-lsp/pull/668) by [terror](https://github.com/terror))
- Fix playground persistence ([#666](https://github.com/terror/just-lsp/pull/666) by [terror](https://github.com/terror))
- Prevent local scope from leaking into global expressions ([#665](https://github.com/terror/just-lsp/pull/665) by [terror](https://github.com/terror))
- Fix documentation navigation spacing ([#659](https://github.com/terror/just-lsp/pull/659) by [terror](https://github.com/terror))

### Misc

- Decouple recipe tests from document parsing ([#724](https://github.com/terror/just-lsp/pull/724) by [terror](https://github.com/terror))
- Simplify rule configuration suppression test ([#723](https://github.com/terror/just-lsp/pull/723) by [terror](https://github.com/terror))
- Rename `attribute-argument-expressions` rule to `invalid-attribute-argument-expression` ([#710](https://github.com/terror/just-lsp/pull/710) by [terror](https://github.com/terror))
- Rename `missing-dependencies` rule to `unresolved-dependency` ([#721](https://github.com/terror/just-lsp/pull/721) by [terror](https://github.com/terror))
- Rename `continue-signals` rule to `invalid-continue-signal` ([#711](https://github.com/terror/just-lsp/pull/711) by [terror](https://github.com/terror))
- Rename `cache-attribute` rule to `invalid-cache-attribute` ([#709](https://github.com/terror/just-lsp/pull/709) by [terror](https://github.com/terror))
- Rename `missing-recipe-for-alias` rule to `unresolved-alias-target` ([#720](https://github.com/terror/just-lsp/pull/720) by [terror](https://github.com/terror))
- Rename `duplicate-dependencies` rule to `duplicate-dependency` ([#715](https://github.com/terror/just-lsp/pull/715) by [terror](https://github.com/terror))
- Rename `attribute-invalid-target` rule to `invalid-attribute-placement` ([#705](https://github.com/terror/just-lsp/pull/705) by [terror](https://github.com/terror))
- Rename `recipe-dependency-cycles` rule to `recipe-dependency-cycle` ([#719](https://github.com/terror/just-lsp/pull/719) by [terror](https://github.com/terror))
- Rename `undefined-identifiers` rule to `undefined-identifier` ([#718](https://github.com/terror/just-lsp/pull/718) by [terror](https://github.com/terror))
- Rename `arg-attribute` rule to `invalid-arg-attribute` ([#708](https://github.com/terror/just-lsp/pull/708) by [terror](https://github.com/terror))
- Rename `invalid-setting-kind` rule to `invalid-setting-type` ([#707](https://github.com/terror/just-lsp/pull/707) by [terror](https://github.com/terror))
- Rename `dependency-arguments` rule to `invalid-dependency-argument-count` ([#703](https://github.com/terror/just-lsp/pull/703) by [terror](https://github.com/terror))
- Rename `function-arguments` rule to `invalid-function-argument-count` ([#702](https://github.com/terror/just-lsp/pull/702) by [terror](https://github.com/terror))
- Rename `export-unexport-conflict` rule to `assignment-unexport-conflict` ([#701](https://github.com/terror/just-lsp/pull/701) by [terror](https://github.com/terror))
- Rename `unused-recipe-parameters` rule to `unused-recipe-parameter` ([#717](https://github.com/terror/just-lsp/pull/717) by [terror](https://github.com/terror))
- Rename `duplicate-recipes` rule to `duplicate-recipe` ([#714](https://github.com/terror/just-lsp/pull/714) by [terror](https://github.com/terror))
- Rename `syntax-errors` rule to `syntax-error` ([#713](https://github.com/terror/just-lsp/pull/713) by [terror](https://github.com/terror))
- Rename `mapped-dependencies` rule to `invalid-mapped-dependency` ([#712](https://github.com/terror/just-lsp/pull/712) by [terror](https://github.com/terror))
- Rename `attribute-arguments` rule to `invalid-attribute-argument-count` ([#704](https://github.com/terror/just-lsp/pull/704) by [terror](https://github.com/terror))
- Rename `function-parameters` rule to `duplicate-function-parameter` ([#699](https://github.com/terror/just-lsp/pull/699) by [terror](https://github.com/terror))
- Rename `unused-variables` rule to `unused-variable` ([#716](https://github.com/terror/just-lsp/pull/716) by [terror](https://github.com/terror))
- Rename `attribute-target-support` rule to `unsupported-attribute-target` ([#706](https://github.com/terror/just-lsp/pull/706) by [terror](https://github.com/terror))
- Rename `parallel-dependencies` rule to `ineffective-parallel-attribute` ([#700](https://github.com/terror/just-lsp/pull/700) by [terror](https://github.com/terror))
- Rename `duplicate-recipe-parameters` rule to `duplicate-recipe-parameter` ([#698](https://github.com/terror/just-lsp/pull/698) by [terror](https://github.com/terror))
- Share recipe attribute conflict checks ([#697](https://github.com/terror/just-lsp/pull/697) by [terror](https://github.com/terror))
- Simplify inconsistent indentation checks ([#696](https://github.com/terror/just-lsp/pull/696) by [terror](https://github.com/terror))
- Indent indoc blocks consistently ([#694](https://github.com/terror/just-lsp/pull/694) by [terror](https://github.com/terror))
- Inline missing recipe test helper ([#693](https://github.com/terror/just-lsp/pull/693) by [terror](https://github.com/terror))
- Inline test error helper ([#692](https://github.com/terror/just-lsp/pull/692) by [terror](https://github.com/terror))
- Share setting conflict checks ([#690](https://github.com/terror/just-lsp/pull/690) by [terror](https://github.com/terror))
- Simplify test fixtures and expectations ([#689](https://github.com/terror/just-lsp/pull/689) by [terror](https://github.com/terror))
- Memoize syntax highlighting by language ([#683](https://github.com/terror/just-lsp/pull/683) by [terror](https://github.com/terror))
- Remove redundant variadic parameter ordering checks ([#682](https://github.com/terror/just-lsp/pull/682) by [terror](https://github.com/terror))
- Share module and import path literal resolution ([#679](https://github.com/terror/just-lsp/pull/679) by [terror](https://github.com/terror))
- Configure playground parser during initialization ([#678](https://github.com/terror/just-lsp/pull/678) by [terror](https://github.com/terror))
- Rename `list-features` rule to `list-feature-gate` ([#676](https://github.com/terror/just-lsp/pull/676) by [terror](https://github.com/terror))
- Rename `recipe-parameters` rule to `duplicate-recipe-parameters` ([#675](https://github.com/terror/just-lsp/pull/675) by [terror](https://github.com/terror))
- Rename `unused-parameters` rule to `unused-recipe-parameters` ([#674](https://github.com/terror/just-lsp/pull/674) by [terror](https://github.com/terror))
- Simplify rule documentation ([#673](https://github.com/terror/just-lsp/pull/673) by [terror](https://github.com/terror))
- Update website domain to `just-lsp.systems` ([#672](https://github.com/terror/just-lsp/pull/672) by [terror](https://github.com/terror))
- Remove stored traversal order ([#671](https://github.com/terror/just-lsp/pull/671) by [terror](https://github.com/terror))
- Use direct-child lookups for module paths ([#670](https://github.com/terror/just-lsp/pull/670) by [terror](https://github.com/terror))
- Use gray selection highlights in the web playground ([#667](https://github.com/terror/just-lsp/pull/667) by [terror](https://github.com/terror))
- Simplify diagnostic publishing ([#664](https://github.com/terror/just-lsp/pull/664) by [terror](https://github.com/terror))
- Always store a tree in parsed documents ([#663](https://github.com/terror/just-lsp/pull/663) by [terror](https://github.com/terror))
- Simplify server test scaffolding ([#662](https://github.com/terror/just-lsp/pull/662) by [terror](https://github.com/terror))
- Add blurb to installation section in readme ([#661](https://github.com/terror/just-lsp/pull/661) by [terror](https://github.com/terror))
- Trim readme and consolidate documentation ([#660](https://github.com/terror/just-lsp/pull/660) by [terror](https://github.com/terror))
- Add recipe execution documentation ([#658](https://github.com/terror/just-lsp/pull/658) by [terror](https://github.com/terror))
- Add document formatting documentation ([#657](https://github.com/terror/just-lsp/pull/657) by [terror](https://github.com/terror))
- Add folding documentation ([#656](https://github.com/terror/just-lsp/pull/656) by [terror](https://github.com/terror))
- Add semantic highlighting documentation ([#655](https://github.com/terror/just-lsp/pull/655) by [terror](https://github.com/terror))
- Add document highlight documentation ([#654](https://github.com/terror/just-lsp/pull/654) by [terror](https://github.com/terror))
- Add document link documentation ([#653](https://github.com/terror/just-lsp/pull/653) by [terror](https://github.com/terror))
- Add document symbol documentation ([#652](https://github.com/terror/just-lsp/pull/652) by [terror](https://github.com/terror))
- Add rename documentation ([#651](https://github.com/terror/just-lsp/pull/651) by [terror](https://github.com/terror))
- Add find-references documentation ([#650](https://github.com/terror/just-lsp/pull/650) by [terror](https://github.com/terror))
- Add go-to-definition documentation ([#649](https://github.com/terror/just-lsp/pull/649) by [terror](https://github.com/terror))
- Add hover documentation ([#648](https://github.com/terror/just-lsp/pull/648) by [terror](https://github.com/terror))
- Add completion documentation ([#647](https://github.com/terror/just-lsp/pull/647) by [terror](https://github.com/terror))
- Make documentation navigation collapsible ([#646](https://github.com/terror/just-lsp/pull/646) by [terror](https://github.com/terror))
- Reorganize diagnostics documentation under features ([#645](https://github.com/terror/just-lsp/pull/645) by [terror](https://github.com/terror))
- Add installation documentation ([#644](https://github.com/terror/just-lsp/pull/644) by [terror](https://github.com/terror))
- Add editor usage documentation ([#643](https://github.com/terror/just-lsp/pull/643) by [terror](https://github.com/terror))
- Generalize documentation loading ([#642](https://github.com/terror/just-lsp/pull/642) by [terror](https://github.com/terror))
- Improve diagnostics documentation hierarchy ([#641](https://github.com/terror/just-lsp/pull/641) by [terror](https://github.com/terror))
- Add configuration section to documentation ([#640](https://github.com/terror/just-lsp/pull/640) by [terror](https://github.com/terror))
- Remove obsolete diagnostics reference ([#639](https://github.com/terror/just-lsp/pull/639) by [terror](https://github.com/terror))
- Add rule documentation page ([#638](https://github.com/terror/just-lsp/pull/638) by [terror](https://github.com/terror))
- Rename editor setup heading ([#637](https://github.com/terror/just-lsp/pull/637) by [terror](https://github.com/terror))
- Add documentation home page ([#636](https://github.com/terror/just-lsp/pull/636) by [terror](https://github.com/terror))
- Replace `typeshare` with `typeshare-annotation` ([#635](https://github.com/terror/just-lsp/pull/635) by [terror](https://github.com/terror))
- Exclude executable dependencies from WASM builds ([#634](https://github.com/terror/just-lsp/pull/634) by [terror](https://github.com/terror))
- Remove `lexiclean` dependency ([#633](https://github.com/terror/just-lsp/pull/633) by [terror](https://github.com/terror))
- Remove `executable-path` dev dependency ([#632](https://github.com/terror/just-lsp/pull/632) by [terror](https://github.com/terror))
- Replace `dirs` with `std::env::home_dir` ([#631](https://github.com/terror/just-lsp/pull/631) by [terror](https://github.com/terror))
- Replace `tokio-stream` with `tokio::select!` ([#630](https://github.com/terror/just-lsp/pull/630) by [terror](https://github.com/terror))

## [0.8.0](https://github.com/terror/just-lsp/releases/tag/0.8.0) - 2026-09-08

### Added

- Add `unused-function-parameter` rule ([#604](https://github.com/terror/just-lsp/pull/604) by [terror](https://github.com/terror))
- Add `unused-function` rule ([#605](https://github.com/terror/just-lsp/pull/605) by [terror](https://github.com/terror))
- Follow shell-expanded imports ([#606](https://github.com/terror/just-lsp/pull/606) by [terror](https://github.com/terror))
- Add rule for unstable feature gate ([#447](https://github.com/terror/just-lsp/pull/447) by [terror](https://github.com/terror))
- Allow code actions for recipes that have all default parameters ([#367](https://github.com/terror/just-lsp/pull/367) by [Bretley](https://github.com/Bretley))
- Add support for the `default-script` setting ([#451](https://github.com/terror/just-lsp/pull/451) by [victorluft](https://github.com/victorluft))
- Add dark mode to web playground ([#600](https://github.com/terror/just-lsp/pull/600) by [terror](https://github.com/terror))
- Reject shebangs in backtick expressions ([#599](https://github.com/terror/just-lsp/pull/599) by [terror](https://github.com/terror))

### Fixed

- Reject duplicate group attributes ([#533](https://github.com/terror/just-lsp/pull/533) by [terror](https://github.com/terror))
- Clamp positions to document bounds ([#628](https://github.com/terror/just-lsp/pull/628) by [terror](https://github.com/terror))
- Suppress path diagnostics for platform-disabled imports ([#623](https://github.com/terror/just-lsp/pull/623) by [terror](https://github.com/terror))
- Avoid relying on symlinks when building the vendored parser ([#411](https://github.com/terror/just-lsp/pull/411) by [salim-b](https://github.com/salim-b))
- Fix optional import and module detection ([#613](https://github.com/terror/just-lsp/pull/613) by [terror](https://github.com/terror))
- Use resolved symbol identity for references and rename ([#607](https://github.com/terror/just-lsp/pull/607) by [terror](https://github.com/terror))
- Let user functions shadow builtins ([#602](https://github.com/terror/just-lsp/pull/602) by [terror](https://github.com/terror))
- Parse escaped braces in format strings ([#598](https://github.com/terror/just-lsp/pull/598) by [terror](https://github.com/terror))

### Misc

- Wrap doc comments to 80 columns ([#627](https://github.com/terror/just-lsp/pull/627) by [terror](https://github.com/terror))
- Describe builtin signatures as data ([#626](https://github.com/terror/just-lsp/pull/626) by [terror](https://github.com/terror))
- Unify declaration lookup ([#625](https://github.com/terror/just-lsp/pull/625) by [terror](https://github.com/terror))
- Extract shared string literal parsing ([#622](https://github.com/terror/just-lsp/pull/622) by [terror](https://github.com/terror))
- Document `zed` development setup ([#341](https://github.com/terror/just-lsp/pull/341) by [Bretley](https://github.com/Bretley))
- Simplify snippet preview whitespace handling ([#621](https://github.com/terror/just-lsp/pull/621) by [terror](https://github.com/terror))
- Remove playwright tests ([#620](https://github.com/terror/just-lsp/pull/620) by [terror](https://github.com/terror))
- Simplify syntax tree state ([#619](https://github.com/terror/just-lsp/pull/619) by [terror](https://github.com/terror))
- Centralize text node construction ([#618](https://github.com/terror/just-lsp/pull/618) by [terror](https://github.com/terror))
- Update dependencies to latest versions ([#617](https://github.com/terror/just-lsp/pull/617) by [terror](https://github.com/terror))
- Use builtin metadata for completion snippets ([#616](https://github.com/terror/just-lsp/pull/616) by [terror](https://github.com/terror))
- Simplify recipe dependency cycle traversal ([#615](https://github.com/terror/just-lsp/pull/615) by [terror](https://github.com/terror))
- Flatten build script ([#614](https://github.com/terror/just-lsp/pull/614) by [terror](https://github.com/terror))
- Share platform conflict tracking across rules ([#612](https://github.com/terror/just-lsp/pull/612) by [terror](https://github.com/terror))
- Trim unused selector syntax ([#611](https://github.com/terror/just-lsp/pull/611) by [terror](https://github.com/terror))
- Remove unnecessary attribute overload handling ([#610](https://github.com/terror/just-lsp/pull/610) by [terror](https://github.com/terror))
- Reuse attribute parser for recipes ([#609](https://github.com/terror/just-lsp/pull/609) by [terror](https://github.com/terror))
- Remove redundant server wrapper ([#608](https://github.com/terror/just-lsp/pull/608) by [terror](https://github.com/terror))

## [0.7.1](https://github.com/terror/just-lsp/releases/tag/0.7.1) - 2026-09-03

### Fixed

- Treat double braces in expression backticks as literal ([#595](https://github.com/terror/just-lsp/pull/595) by [terror](https://github.com/terror))
- Reject rename of non-renameable identifiers ([#593](https://github.com/terror/just-lsp/pull/593) by [terror](https://github.com/terror))

### Misc

- Update dependencies ([#596](https://github.com/terror/just-lsp/pull/596) by [terror](https://github.com/terror))

## [0.7.0](https://github.com/terror/just-lsp/releases/tag/0.7.0) - 2026-09-02

### Added

- Support multiple quickfixes per diagnostic ([#587](https://github.com/terror/just-lsp/pull/587) by [terror](https://github.com/terror))
- Add typo suggestions and quick fixes ([#584](https://github.com/terror/just-lsp/pull/584) by [terror](https://github.com/terror))
- Attach quickfix code actions to diagnostics ([#481](https://github.com/terror/just-lsp/pull/481) by [terror](https://github.com/terror))
- Add support for `cache` environment argument ([#573](https://github.com/terror/just-lsp/pull/573) by [terror](https://github.com/terror))

### Fixed

- Preserve sibling attributes in quickfixes ([#585](https://github.com/terror/just-lsp/pull/585) by [terror](https://github.com/terror))
- Record usage from imported documents in scope analysis ([#583](https://github.com/terror/just-lsp/pull/583) by [terror](https://github.com/terror))
- Fix imported parallel quickfixes ([#581](https://github.com/terror/just-lsp/pull/581) by [terror](https://github.com/terror))
- Remove broken WSL bash workaround ([#574](https://github.com/terror/just-lsp/pull/574) by [terror](https://github.com/terror))

### Misc

- Bump tree-sitter from 0.26.12 to 0.26.13 ([#590](https://github.com/terror/just-lsp/pull/590) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.26.12 to 0.26.13 ([#591](https://github.com/terror/just-lsp/pull/591) by [app/dependabot](https://github.com/app/dependabot))
- Remove quickfix provider flag ([#589](https://github.com/terror/just-lsp/pull/589) by [terror](https://github.com/terror))
- Generalize quickfix construction ([#588](https://github.com/terror/just-lsp/pull/588) by [terror](https://github.com/terror))
- Remove unused quickfix range ([#586](https://github.com/terror/just-lsp/pull/586) by [terror](https://github.com/terror))
- Use `indoc` for multiline quickfixer test strings ([#582](https://github.com/terror/just-lsp/pull/582) by [terror](https://github.com/terror))
- Refactor `Located` as a transparent wrapper ([#580](https://github.com/terror/just-lsp/pull/580) by [terror](https://github.com/terror))
- Bump cc from 1.4.3 to 1.4.4 ([#579](https://github.com/terror/just-lsp/pull/579) by [app/dependabot](https://github.com/app/dependabot))
- Extract command executor ([#578](https://github.com/terror/just-lsp/pull/578) by [terror](https://github.com/terror))
- Bump cc from 1.4.2 to 1.4.3 ([#576](https://github.com/terror/just-lsp/pull/576) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.6.5 to 4.6.6 ([#568](https://github.com/terror/just-lsp/pull/568) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter from 0.26.11 to 0.26.12 ([#569](https://github.com/terror/just-lsp/pull/569) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.4.0 to 1.4.2 ([#570](https://github.com/terror/just-lsp/pull/570) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.26.11 to 0.26.12 ([#571](https://github.com/terror/just-lsp/pull/571) by [app/dependabot](https://github.com/app/dependabot))
- Bump thiserror from 2.0.19 to 2.0.20 ([#572](https://github.com/terror/just-lsp/pull/572) by [app/dependabot](https://github.com/app/dependabot))

## [0.6.2](https://github.com/terror/just-lsp/releases/tag/0.6.2) - 2026-08-09

### Fixed

- Adjust unused variable rule to ignore variables starting with `_` ([#565](https://github.com/terror/just-lsp/pull/565) by [asibahi](https://github.com/asibahi))
- Fix web assembly asset permissions ([#560](https://github.com/terror/just-lsp/pull/560) by [terror](https://github.com/terror))
- Synchronize deployed tree-sitter runtime ([#559](https://github.com/terror/just-lsp/pull/559) by [terror](https://github.com/terror))

### Misc

- Remove redundant exclude field ([#566](https://github.com/terror/just-lsp/pull/566) by [terror](https://github.com/terror))
- Declare `codemirror` vim peer dependencies ([#563](https://github.com/terror/just-lsp/pull/563) by [terror](https://github.com/terror))
- Upgrade `vite` dependency ([#562](https://github.com/terror/just-lsp/pull/562) by [terror](https://github.com/terror))
- Add direct `prettier` dependency ([#561](https://github.com/terror/just-lsp/pull/561) by [terror](https://github.com/terror))
- Remove inert clippy threshold ([#556](https://github.com/terror/just-lsp/pull/556) by [terror](https://github.com/terror))
- Update rustfmt edition ([#555](https://github.com/terror/just-lsp/pull/555) by [terror](https://github.com/terror))
- Remove stale unused async allowances ([#554](https://github.com/terror/just-lsp/pull/554) by [terror](https://github.com/terror))
- Remove stale dead code allowance ([#553](https://github.com/terror/just-lsp/pull/553) by [terror](https://github.com/terror))
- Remove unused web interface components ([#552](https://github.com/terror/just-lsp/pull/552) by [terror](https://github.com/terror))
- Add web test script ([#551](https://github.com/terror/just-lsp/pull/551) by [terror](https://github.com/terror))
- Freeze web dependency installation ([#550](https://github.com/terror/just-lsp/pull/550) by [terror](https://github.com/terror))
- Remove stale changelog lockfile ([#549](https://github.com/terror/just-lsp/pull/549) by [terror](https://github.com/terror))
- Clean up web dependencies ([#548](https://github.com/terror/just-lsp/pull/548) by [terror](https://github.com/terror))
- Remove duplicate `serde_json` dependency ([#547](https://github.com/terror/just-lsp/pull/547) by [terror](https://github.com/terror))
- Remove unused `target` dependency ([#546](https://github.com/terror/just-lsp/pull/546) by [terror](https://github.com/terror))
- Bump clap from 4.6.1 to 4.6.5 ([#544](https://github.com/terror/just-lsp/pull/544) by [app/dependabot](https://github.com/app/dependabot))

## [0.6.1](https://github.com/terror/just-lsp/releases/tag/0.6.1) - 2026-08-03

### Added

- Diagnose global dotenv setting conflicts ([#540](https://github.com/terror/just-lsp/pull/540) by [terror](https://github.com/terror))
- Diagnose global working directory conflicts ([#539](https://github.com/terror/just-lsp/pull/539) by [terror](https://github.com/terror))

### Fixed

- Require list support for `num_jobs` function ([#542](https://github.com/terror/just-lsp/pull/542) by [terror](https://github.com/terror))
- Allow `len` function without list support ([#541](https://github.com/terror/just-lsp/pull/541) by [terror](https://github.com/terror))
- Fix indentation diagnostic ranges ([#538](https://github.com/terror/just-lsp/pull/538) by [terror](https://github.com/terror))

### Misc

- Move trait impls below canonical impls ([#537](https://github.com/terror/just-lsp/pull/537) by [terror](https://github.com/terror))

## [0.6.0](https://github.com/terror/just-lsp/releases/tag/0.6.0) - 2026-07-31

### Added

- Add `continue-signals` rule ([#531](https://github.com/terror/just-lsp/pull/531) by [terror](https://github.com/terror))
- Add support for `timestamp` attribute ([#529](https://github.com/terror/just-lsp/pull/529) by [terror](https://github.com/terror))
- Resolve imported symbols ([#514](https://github.com/terror/just-lsp/pull/514) by [terror](https://github.com/terror))
- Reuse import edges for navigation ([#513](https://github.com/terror/just-lsp/pull/513) by [terror](https://github.com/terror))
- Add support for conditional attributes on all top-level items ([#505](https://github.com/terror/just-lsp/pull/505) by [terror](https://github.com/terror))

### Fixed

- Preserve export status on variadic parameters ([#534](https://github.com/terror/just-lsp/pull/534) by [terror](https://github.com/terror))
- Match `just` justfile discovery ([#532](https://github.com/terror/just-lsp/pull/532) by [terror](https://github.com/terror))
- Fix setting kind inference ([#530](https://github.com/terror/just-lsp/pull/530) by [terror](https://github.com/terror))
- Fix script attribute conflict rule ([#528](https://github.com/terror/just-lsp/pull/528) by [terror](https://github.com/terror))
- Resolve declarations with import precedence ([#523](https://github.com/terror/just-lsp/pull/523) by [terror](https://github.com/terror))
- Respect platform conditions in duplicate diagnostics ([#509](https://github.com/terror/just-lsp/pull/509) by [terror](https://github.com/terror))
- Fix list feature detection for conditional settings ([#506](https://github.com/terror/just-lsp/pull/506) by [terror](https://github.com/terror))

### Misc

- Consolidate document parsing tests ([#527](https://github.com/terror/just-lsp/pull/527) by [terror](https://github.com/terror))
- Sort all tests alphabetically ([#526](https://github.com/terror/just-lsp/pull/526) by [terror](https://github.com/terror))
- Build semantic import scope ([#522](https://github.com/terror/just-lsp/pull/522) by [terror](https://github.com/terror))
- Bump tokio-stream from 0.1.18 to 0.1.19 ([#521](https://github.com/terror/just-lsp/pull/521) by [app/dependabot](https://github.com/app/dependabot))
- Bump tokio from 1.52.3 to 1.53.1 ([#520](https://github.com/terror/just-lsp/pull/520) by [app/dependabot](https://github.com/app/dependabot))
- Bump thiserror from 2.0.18 to 2.0.19 ([#519](https://github.com/terror/just-lsp/pull/519) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.26.10 to 0.26.11 ([#518](https://github.com/terror/just-lsp/pull/518) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.3.0 to 1.4.0 ([#517](https://github.com/terror/just-lsp/pull/517) by [app/dependabot](https://github.com/app/dependabot))
- Deduplicate setting attribute parsing ([#516](https://github.com/terror/just-lsp/pull/516) by [terror](https://github.com/terror))
- Rebuild reverse dependents ([#515](https://github.com/terror/just-lsp/pull/515) by [terror](https://github.com/terror))
- Build import project graph ([#512](https://github.com/terror/just-lsp/pull/512) by [terror](https://github.com/terror))
- Centralize document loading ([#511](https://github.com/terror/just-lsp/pull/511) by [terror](https://github.com/terror))
- Sort document tests alphabetically ([#508](https://github.com/terror/just-lsp/pull/508) by [terror](https://github.com/terror))
- Retain attributes on declarations ([#507](https://github.com/terror/just-lsp/pull/507) by [terror](https://github.com/terror))

## [0.5.1](https://github.com/terror/just-lsp/releases/tag/0.5.1) - 2026-07-27

### Fixed

- Avoid analyzing disabled rules ([#503](https://github.com/terror/just-lsp/pull/503) by [terror](https://github.com/terror))

### Misc

- Migrate logging to tracing ([#502](https://github.com/terror/just-lsp/pull/502) by [terror](https://github.com/terror))
- Document package manager installations ([#501](https://github.com/terror/just-lsp/pull/501) by [terror](https://github.com/terror))

## [0.5.0](https://github.com/terror/just-lsp/releases/tag/0.5.0) - 2026-07-24

### Added

- Validate `minimum-version` setting values ([#499](https://github.com/terror/just-lsp/pull/499) by [terror](https://github.com/terror))
- Add `invalid-setting-value` rule ([#498](https://github.com/terror/just-lsp/pull/498) by [terror](https://github.com/terror))
- Add support for `len` and `style` builtin functions ([#479](https://github.com/terror/just-lsp/pull/479) by [terror](https://github.com/terror))
- Mark `windows-shell` setting as deprecated ([#464](https://github.com/terror/just-lsp/pull/464) by [terror](https://github.com/terror))
- Allow `dotenv-command` list setting ([#489](https://github.com/terror/just-lsp/pull/489) by [terror](https://github.com/terror))
- Support multiple `continue` attribute signals ([#488](https://github.com/terror/just-lsp/pull/488) by [terror](https://github.com/terror))
- Recognize current syntax in semantic highlighting ([#487](https://github.com/terror/just-lsp/pull/487) by [terror](https://github.com/terror))
- Add support for `cache` attribute arguments ([#477](https://github.com/terror/just-lsp/pull/477) by [terror](https://github.com/terror))
- Allow attributes on settings ([#471](https://github.com/terror/just-lsp/pull/471) by [terror](https://github.com/terror))
- Allow const expressions in attributes ([#470](https://github.com/terror/just-lsp/pull/470) by [terror](https://github.com/terror))
- Allow platform attributes on all items ([#469](https://github.com/terror/just-lsp/pull/469) by [terror](https://github.com/terror))
- Add support for `num_jobs` builtin function ([#468](https://github.com/terror/just-lsp/pull/468) by [terror](https://github.com/terror))

### Fixed

- Match `just` module resolution ([#491](https://github.com/terror/just-lsp/pull/491) by [terror](https://github.com/terror))
- Recognize implicit `.justfile` modules ([#490](https://github.com/terror/just-lsp/pull/490) by [terror](https://github.com/terror))
- Recognize effective script mode for cache ([#480](https://github.com/terror/just-lsp/pull/480) by [terror](https://github.com/terror))

### Misc

- Retain parsed setting values ([#497](https://github.com/terror/just-lsp/pull/497) by [terror](https://github.com/terror))
- Bump cc from 1.2.67 to 1.3.0 ([#485](https://github.com/terror/just-lsp/pull/485) by [app/dependabot](https://github.com/app/dependabot))
- Bump serde from 1.0.228 to 1.0.229 ([#482](https://github.com/terror/just-lsp/pull/482) by [app/dependabot](https://github.com/app/dependabot))
- Bump serde_json from 1.0.150 to 1.0.151 ([#486](https://github.com/terror/just-lsp/pull/486) by [app/dependabot](https://github.com/app/dependabot))
- Bump anyhow from 1.0.102 to 1.0.104 ([#484](https://github.com/terror/just-lsp/pull/484) by [app/dependabot](https://github.com/app/dependabot))
- Bump regex from 1.13.0 to 1.13.1 ([#483](https://github.com/terror/just-lsp/pull/483) by [app/dependabot](https://github.com/app/dependabot))
- Parse attributes on settings ([#478](https://github.com/terror/just-lsp/pull/478) by [terror](https://github.com/terror))
- Bump tree-sitter-highlight from 0.26.9 to 0.26.10 ([#475](https://github.com/terror/just-lsp/pull/475) by [app/dependabot](https://github.com/app/dependabot))
- Bump regex from 1.12.4 to 1.13.0 ([#474](https://github.com/terror/just-lsp/pull/474) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.66 to 1.2.67 ([#473](https://github.com/terror/just-lsp/pull/473) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter from 0.26.10 to 0.26.11 ([#472](https://github.com/terror/just-lsp/pull/472) by [app/dependabot](https://github.com/app/dependabot))
- Add diagnostic type to web playground ([#334](https://github.com/terror/just-lsp/pull/334) by [terror](https://github.com/terror))

## [0.4.8](https://github.com/terror/just-lsp/releases/tag/0.4.7) - 2026-07-09

### Added

- Add support for `min`, `max`, and `multiple` `arg` attribute keyword arguments ([#465](https://github.com/terror/just-lsp/pull/465) by [terror](https://github.com/terror))
- Add support for `cache` attribute ([#463](https://github.com/terror/just-lsp/pull/463) by [terror](https://github.com/terror))
- Add support for `continue` attribute ([#462](https://github.com/terror/just-lsp/pull/462) by [terror](https://github.com/terror))
- Add support for `dotenv-command` setting ([#461](https://github.com/terror/just-lsp/pull/461) by [terror](https://github.com/terror))
- Add support for `just_version` builtin function ([#460](https://github.com/terror/just-lsp/pull/460) by [terror](https://github.com/terror))
- Add support for `minimum-version` setting ([#459](https://github.com/terror/just-lsp/pull/459) by [terror](https://github.com/terror))
- Add support for `indentation` setting ([#458](https://github.com/terror/just-lsp/pull/458) by [terror](https://github.com/terror))
- Add quickfix to remove unnecessary `parallel` attributes ([#445](https://github.com/terror/just-lsp/pull/445) by [terror](https://github.com/terror))
- Refresh builtin hover documentation for lists ([#443](https://github.com/terror/just-lsp/pull/443) by [terror](https://github.com/terror))
- Set completion item deprecation metadata ([#442](https://github.com/terror/just-lsp/pull/442) by [terror](https://github.com/terror))
- Track dependency phases for duplicate checks ([#441](https://github.com/terror/just-lsp/pull/441) by [terror](https://github.com/terror))
- Add rule for list feature gating ([#439](https://github.com/terror/just-lsp/pull/439) by [terror](https://github.com/terror))
- Allow attribute shorthand expressions ([#437](https://github.com/terror/just-lsp/pull/437) by [terror](https://github.com/terror))
- Allow trailing function call commas ([#436](https://github.com/terror/just-lsp/pull/436) by [terror](https://github.com/terror))
- Add list expression operators ([#434](https://github.com/terror/just-lsp/pull/434) by [terror](https://github.com/terror))
- Allow optional `assert` message ([#433](https://github.com/terror/just-lsp/pull/433) by [terror](https://github.com/terror))
- Allow optional `split` function separator ([#432](https://github.com/terror/just-lsp/pull/432) by [terror](https://github.com/terror))
- Add guard recipe line prefixes ([#431](https://github.com/terror/just-lsp/pull/431) by [terror](https://github.com/terror))
- Allow `arg` attribute value expressions ([#430](https://github.com/terror/just-lsp/pull/430) by [terror](https://github.com/terror))
- Add support for `split` builtin function ([#427](https://github.com/terror/just-lsp/pull/427) by [terror](https://github.com/terror))
- Add support for `arg` flag attribute ([#429](https://github.com/terror/just-lsp/pull/429) by [terror](https://github.com/terror))
- Add support for optional `join_list` separator ([#428](https://github.com/terror/just-lsp/pull/428) by [terror](https://github.com/terror))
- Allow dotenv list settings ([#426](https://github.com/terror/just-lsp/pull/426) by [terror](https://github.com/terror))

### Fixed

- Fix attribute duplicate diagnostics ([#438](https://github.com/terror/just-lsp/pull/438) by [terror](https://github.com/terror))
- Fix unexport parsing ([#435](https://github.com/terror/just-lsp/pull/435) by [terror](https://github.com/terror))

### Misc

- Bump tree-sitter from 0.26.9 to 0.26.10 ([#456](https://github.com/terror/just-lsp/pull/456) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.65 to 1.2.66 ([#455](https://github.com/terror/just-lsp/pull/455) by [app/dependabot](https://github.com/app/dependabot))
- Add github sponsors funding configuration ([#450](https://github.com/terror/just-lsp/pull/450) by [terror](https://github.com/terror))
- Bump cc from 1.2.64 to 1.2.65 ([#449](https://github.com/terror/just-lsp/pull/449) by [app/dependabot](https://github.com/app/dependabot))
- Bump log from 0.4.32 to 0.4.33 ([#448](https://github.com/terror/just-lsp/pull/448) by [app/dependabot](https://github.com/app/dependabot))
- Refactor quickfix tests with ergonomic builder ([#446](https://github.com/terror/just-lsp/pull/446) by [terror](https://github.com/terror))
- Refresh diagnostics documentation ([#444](https://github.com/terror/just-lsp/pull/444) by [terror](https://github.com/terror))
- Integrate quickfix generation into lint rules ([#440](https://github.com/terror/just-lsp/pull/440) by [terror](https://github.com/terror))

## [0.4.7](https://github.com/terror/just-lsp/releases/tag/0.4.7) - 2026-06-16

### Fixed

- Fix `windows-shell` array setting diagnostics ([#424](https://github.com/terror/just-lsp/pull/424) by [terror](https://github.com/terror))

### Misc

- Bump cc from 1.2.63 to 1.2.64 ([#423](https://github.com/terror/just-lsp/pull/423) by [app/dependabot](https://github.com/app/dependabot))
- Update just semantic highlight query builtins ([#421](https://github.com/terror/just-lsp/pull/421) by [terror](https://github.com/terror))

## [0.4.6](https://github.com/terror/just-lsp/releases/tag/0.4.6) - 2026-06-15

### Added

- Add support for mapped dependencies ([#419](https://github.com/terror/just-lsp/pull/419) by [terror](https://github.com/terror))
- Add unary negation grammar support ([#418](https://github.com/terror/just-lsp/pull/418) by [terror](https://github.com/terror))
- Add regex mismatch grammar support ([#417](https://github.com/terror/just-lsp/pull/417) by [terror](https://github.com/terror))
- Add support for list literals ([#416](https://github.com/terror/just-lsp/pull/416) by [terror](https://github.com/terror))
- Add support for `lists` setting ([#415](https://github.com/terror/just-lsp/pull/415) by [terror](https://github.com/terror))
- Add support for `show` builtin function ([#414](https://github.com/terror/just-lsp/pull/414) by [terror](https://github.com/terror))
- Add support for `join_list` builtin function ([#413](https://github.com/terror/just-lsp/pull/413) by [terror](https://github.com/terror))
- Add support for `bool` builtin function ([#412](https://github.com/terror/just-lsp/pull/412) by [terror](https://github.com/terror))
- Add support for `assert` builtin function ([#408](https://github.com/terror/just-lsp/pull/408) by [terror](https://github.com/terror))
- Add support for default script builtins ([#407](https://github.com/terror/just-lsp/pull/407) by [terror](https://github.com/terror))
- Add support for `recipe_name` builtin function ([#409](https://github.com/terror/just-lsp/pull/409) by [terror](https://github.com/terror))
- Add configurable formatting indentation ([#402](https://github.com/terror/just-lsp/pull/402) by [terror](https://github.com/terror))
- Add support for `default-list` setting ([#400](https://github.com/terror/just-lsp/pull/400) by [terror](https://github.com/terror))
- Add rule for conflicting dotenv path and filename settings ([#394](https://github.com/terror/just-lsp/pull/394) by [terror](https://github.com/terror))

### Misc

- Update tree-sitter grammar documentation ([#410](https://github.com/terror/just-lsp/pull/410) by [terror](https://github.com/terror))
- Bump log from 0.4.31 to 0.4.32 ([#406](https://github.com/terror/just-lsp/pull/406) by [app/dependabot](https://github.com/app/dependabot))
- Bump regex from 1.12.3 to 1.12.4 ([#405](https://github.com/terror/just-lsp/pull/405) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.62 to 1.2.63 ([#404](https://github.com/terror/just-lsp/pull/404) by [app/dependabot](https://github.com/app/dependabot))
- Bump log from 0.4.30 to 0.4.31 ([#403](https://github.com/terror/just-lsp/pull/403) by [app/dependabot](https://github.com/app/dependabot))
- Use `tower-lsp` types in wasm crate ([#399](https://github.com/terror/just-lsp/pull/399) by [terror](https://github.com/terror))
- Bump serde_json from 1.0.149 to 1.0.150 ([#398](https://github.com/terror/just-lsp/pull/398) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.26.8 to 0.26.9 ([#396](https://github.com/terror/just-lsp/pull/396) by [app/dependabot](https://github.com/app/dependabot))
- Bump log from 0.4.29 to 0.4.30 ([#395](https://github.com/terror/just-lsp/pull/395) by [app/dependabot](https://github.com/app/dependabot))
- Expose analyzer diagnostics from `just-lsp-wasm` crate ([#393](https://github.com/terror/just-lsp/pull/393) by [terror](https://github.com/terror))

## [0.4.5](https://github.com/terror/just-lsp/releases/tag/0.4.5) - 2026-05-20

### Added

- Add rule for conflicting exit message attributes ([#391](https://github.com/terror/just-lsp/pull/391) by [terror](https://github.com/terror))
- Add nix flake support ([#387](https://github.com/terror/just-lsp/pull/387) by [terror](https://github.com/terror))
- Add rule for invalid attribute expression arguments ([#377](https://github.com/terror/just-lsp/pull/377) by [terror](https://github.com/terror))

### Fixed

- Fix playground font size setting ([#388](https://github.com/terror/just-lsp/pull/388) by [terror](https://github.com/terror))
- Fix unused parameter warning for positional shebang recipes ([#379](https://github.com/terror/just-lsp/pull/379) by [terror](https://github.com/terror))
- Fix open brace recipe lines ([#376](https://github.com/terror/just-lsp/pull/376) by [terror](https://github.com/terror))

### Misc

- Add shared `RuleContext` document iterator ([#390](https://github.com/terror/just-lsp/pull/390) by [terror](https://github.com/terror))
- Bump tree-sitter from 0.26.8 to 0.26.9 ([#389](https://github.com/terror/just-lsp/pull/389) by [app/dependabot](https://github.com/app/dependabot))
- Use seti-inspired light syntax highlighting in web playground ([#386](https://github.com/terror/just-lsp/pull/386) by [terror](https://github.com/terror))
- Bump tokio from 1.52.2 to 1.52.3 ([#384](https://github.com/terror/just-lsp/pull/384) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.61 to 1.2.62 ([#383](https://github.com/terror/just-lsp/pull/383) by [app/dependabot](https://github.com/app/dependabot))
- Enforce stricter workspace lints ([#381](https://github.com/terror/just-lsp/pull/381) by [terror](https://github.com/terror))
- Sort analyzer tests alphabetically ([#380](https://github.com/terror/just-lsp/pull/380) by [terror](https://github.com/terror))
- Bump tokio from 1.52.1 to 1.52.2 ([#374](https://github.com/terror/just-lsp/pull/374) by [app/dependabot](https://github.com/app/dependabot))

## [0.4.4](https://github.com/terror/just-lsp/releases/tag/0.4.4) - 2026-05-04

### Added

- Add support for expressions in settings ([#370](https://github.com/terror/just-lsp/pull/370) by [terror](https://github.com/terror))
- Add rules for user-defined function duplicates ([#369](https://github.com/terror/just-lsp/pull/369) by [terror](https://github.com/terror))
- Add support for expressions in attributes ([#366](https://github.com/terror/just-lsp/pull/366) by [terror](https://github.com/terror))
- Add support for logical expression operators ([#365](https://github.com/terror/just-lsp/pull/365) by [terror](https://github.com/terror))
- Add support for `module_path` builtin function ([#364](https://github.com/terror/just-lsp/pull/364) by [terror](https://github.com/terror))
- Add support for `android` platform attribute ([#363](https://github.com/terror/just-lsp/pull/363) by [terror](https://github.com/terror))
- Add support for `no-cd` setting ([#362](https://github.com/terror/just-lsp/pull/362) by [terror](https://github.com/terror))

### Fixed

- Fix module builtin completion snippets ([#368](https://github.com/terror/just-lsp/pull/368) by [terror](https://github.com/terror))
- Find variable references outside recipes ([#355](https://github.com/terror/just-lsp/pull/355) by [terror](https://github.com/terror))
- Resolve user-defined function parameters ([#354](https://github.com/terror/just-lsp/pull/354) by [terror](https://github.com/terror))

### Misc

- Stack web playground panes on small screens ([#372](https://github.com/terror/just-lsp/pull/372) by [terror](https://github.com/terror))
- Parse recipe parameters from syntax tree nodes ([#371](https://github.com/terror/just-lsp/pull/371) by [terror](https://github.com/terror))
- Add about dialog to web playground ([#361](https://github.com/terror/just-lsp/pull/361) by [terror](https://github.com/terror))
- Bump cc from 1.2.60 to 1.2.61 ([#360](https://github.com/terror/just-lsp/pull/360) by [app/dependabot](https://github.com/app/dependabot))
- Assert diagnostic ranges in analyzer tests ([#359](https://github.com/terror/just-lsp/pull/359) by [terror](https://github.com/terror))
- Expand `analyze` integration tests for path handling and diagnostics ([#358](https://github.com/terror/just-lsp/pull/358) by [terror](https://github.com/terror))
- Add integration tests for `analyze` subcommand ([#357](https://github.com/terror/just-lsp/pull/357) by [terror](https://github.com/terror))
- Style clap help output ([#356](https://github.com/terror/just-lsp/pull/356) by [terror](https://github.com/terror))
- Extract changelog in release workflow ([#353](https://github.com/terror/just-lsp/pull/353) by [terror](https://github.com/terror))
- Sort builtins alphabetically by name within each kind ([#351](https://github.com/terror/just-lsp/pull/351) by [terror](https://github.com/terror))

## [0.4.3](https://github.com/terror/just-lsp/releases/tag/0.4.3) - 2026-04-24

### Added

- Expand builtin hover documentation ([#349](https://github.com/terror/just-lsp/pull/349) by [terror](https://github.com/terror))
- Add quickfix actions for deprecated settings ([#347](https://github.com/terror/just-lsp/pull/347) by [terror](https://github.com/terror))
- Add quickfix actions for deprecated function calls ([#342](https://github.com/terror/just-lsp/pull/342) by [terror](https://github.com/terror))

### Misc

- Assert exact values in resolver tests ([#348](https://github.com/terror/just-lsp/pull/348) by [terror](https://github.com/terror))
- Bump tokio from 1.51.1 to 1.52.1 ([#346](https://github.com/terror/just-lsp/pull/346) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.6.0 to 4.6.1 ([#345](https://github.com/terror/just-lsp/pull/345) by [app/dependabot](https://github.com/app/dependabot))
- Bump thiserror from 2.0.17 to 2.0.18 ([#338](https://github.com/terror/just-lsp/pull/338) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.26.7 to 0.26.8 ([#337](https://github.com/terror/just-lsp/pull/337) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.59 to 1.2.60 ([#336](https://github.com/terror/just-lsp/pull/336) by [app/dependabot](https://github.com/app/dependabot))
- Bump tokio from 1.51.0 to 1.51.1 ([#335](https://github.com/terror/just-lsp/pull/335) by [app/dependabot](https://github.com/app/dependabot))
- Expose library interface ([#333](https://github.com/terror/just-lsp/pull/333) by [terror](https://github.com/terror))

## [0.4.2](https://github.com/terror/just-lsp/releases/tag/0.4.2) - 2026-04-09

### Added

- Add support for `assert` keyword ([#328](https://github.com/terror/just-lsp/pull/328) by [terror](https://github.com/terror))
- Add rule for `extension` attribute without `script` or shebang ([#316](https://github.com/terror/just-lsp/pull/316) by [terror](https://github.com/terror))
- Add rule for validating `arg` attributes ([#315](https://github.com/terror/just-lsp/pull/315) by [terror](https://github.com/terror))
- Add `module_file`, `module_directory`, and `module_dir` builtin functions ([#313](https://github.com/terror/just-lsp/pull/313) by [terror](https://github.com/terror))
- Add support for user-defined functions ([#310](https://github.com/terror/just-lsp/pull/310) by [terror](https://github.com/terror))

### Fixed

- Fix tokenizer crash on multi-byte UTF-8 characters in comments ([#330](https://github.com/terror/just-lsp/pull/330) by [terror](https://github.com/terror))
- Support \u{...} unicode escape sequences in strings ([#317](https://github.com/terror/just-lsp/pull/317) by [terror](https://github.com/terror))

### Misc

- Simplify tokenizer and expand test coverage ([#331](https://github.com/terror/just-lsp/pull/331) by [terror](https://github.com/terror))
- Bump tokio from 1.50.0 to 1.51.0 ([#326](https://github.com/terror/just-lsp/pull/326) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter from 0.26.7 to 0.26.8 ([#325](https://github.com/terror/just-lsp/pull/325) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.58 to 1.2.59 ([#324](https://github.com/terror/just-lsp/pull/324) by [app/dependabot](https://github.com/app/dependabot))
- Set `just-lsp` as web playground page title ([#323](https://github.com/terror/just-lsp/pull/323) by [terror](https://github.com/terror))
- Rebuild grammar wasm to fix web playground highlighting ([#322](https://github.com/terror/just-lsp/pull/322) by [terror](https://github.com/terror))
- Simplify web playground tree pane by rendering tree-sitter nodes recursively ([#321](https://github.com/terror/just-lsp/pull/321) by [terror](https://github.com/terror))
- Extract `useSyntaxTree` hook and `TreePane` component in web playground ([#320](https://github.com/terror/just-lsp/pull/320) by [terror](https://github.com/terror))
- Refactor web playground editor into presentational component ([#319](https://github.com/terror/just-lsp/pull/319) by [terror](https://github.com/terror))
- Extract `useTreeSitter` hook from `App` in web playground ([#318](https://github.com/terror/just-lsp/pull/318) by [terror](https://github.com/terror))
- Parse settings from tree-sitter node instead of text ([#314](https://github.com/terror/just-lsp/pull/314) by [terror](https://github.com/terror))
- Store document reference on `Scope` ([#312](https://github.com/terror/just-lsp/pull/312) by [terror](https://github.com/terror))
- Centralize scope resolution for diagnostic rules ([#311](https://github.com/terror/just-lsp/pull/311) by [terror](https://github.com/terror))

## [0.4.1](https://github.com/terror/just-lsp/releases/tag/0.4.1) - 2026-04-04

### Added

- Add resolver support for parenthesized dependency expressions ([#300](https://github.com/terror/just-lsp/pull/300) by [terror](https://github.com/terror))
- Add support for `eager` keyword ([#297](https://github.com/terror/just-lsp/pull/297) by [terror](https://github.com/terror))
- Add rule for detecting invalid import paths ([#292](https://github.com/terror/just-lsp/pull/292) by [terror](https://github.com/terror))
- Add support for `textDocument/documentLink` ([#291](https://github.com/terror/just-lsp/pull/291) by [terror](https://github.com/terror))

### Fixed

- Require arguments for `+` variadic parameters in dependency checks ([#308](https://github.com/terror/just-lsp/pull/308) by [terror](https://github.com/terror))
- Respect `export` setting in unused variable diagnostics ([#307](https://github.com/terror/just-lsp/pull/307) by [terror](https://github.com/terror))
- Exclude parameter-shadowed defaults from variable references ([#306](https://github.com/terror/just-lsp/pull/306) by [terror](https://github.com/terror))
- Fix false positive for parameter defaults referencing preceding parameters ([#305](https://github.com/terror/just-lsp/pull/305) by [terror](https://github.com/terror))

### Misc

- Bump inventory from 0.3.22 to 0.3.24 ([#303](https://github.com/terror/just-lsp/pull/303) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.57 to 1.2.58 ([#302](https://github.com/terror/just-lsp/pull/302) by [app/dependabot](https://github.com/app/dependabot))
- Update zed extension section in readme ([#301](https://github.com/terror/just-lsp/pull/301) by [redactedscribe](https://github.com/redactedscribe))
- Refactor resolver to use symbol-based dispatch ([#299](https://github.com/terror/just-lsp/pull/299) by [terror](https://github.com/terror))
- Bump env_logger from 0.11.9 to 0.11.10 ([#296](https://github.com/terror/just-lsp/pull/296) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.26.6 to 0.26.7 ([#295](https://github.com/terror/just-lsp/pull/295) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.5.60 to 4.6.0 ([#290](https://github.com/terror/just-lsp/pull/290) by [app/dependabot](https://github.com/app/dependabot))
- Bump tempfile from 3.26.0 to 3.27.0 ([#289](https://github.com/terror/just-lsp/pull/289) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter from 0.26.6 to 0.26.7 ([#288](https://github.com/terror/just-lsp/pull/288) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.56 to 1.2.57 ([#287](https://github.com/terror/just-lsp/pull/287) by [app/dependabot](https://github.com/app/dependabot))

## [0.4.0](https://github.com/terror/just-lsp/releases/tag/0.4.0) - 2026-03-16

### Added

- Add support for `_dir` abbreviations for `_directory` functions ([#284](https://github.com/terror/just-lsp/pull/284) by [terror](https://github.com/terror))
- Add support for `guards` setting ([#283](https://github.com/terror/just-lsp/pull/283) by [terror](https://github.com/terror))
- Add support for `lazy` setting ([#282](https://github.com/terror/just-lsp/pull/282) by [terror](https://github.com/terror))
- Add support for `dragonfly`, `freebsd`, and `netbsd` attributes ([#281](https://github.com/terror/just-lsp/pull/281) by [terror](https://github.com/terror))
- Add support for `env` attribute ([#280](https://github.com/terror/just-lsp/pull/280) by [terror](https://github.com/terror))
- Allow analyzer rule configuration ([#276](https://github.com/terror/just-lsp/pull/276) by [terror](https://github.com/terror))
- Add support for resolving imports in `RuleContext` ([#271](https://github.com/terror/just-lsp/pull/271) by [terror](https://github.com/terror))
- Add support for `textDocument/documentSymbol` ([#266](https://github.com/terror/just-lsp/pull/266) by [terror](https://github.com/terror))
- Add support for `textDocument/codeLens` ([#264](https://github.com/terror/just-lsp/pull/264) by [terror](https://github.com/terror))
- Add support for `textDocument/prepareRename` ([#263](https://github.com/terror/just-lsp/pull/263) by [terror](https://github.com/terror))

### Fixed

- Fix variable shadowing in parameter default values ([#285](https://github.com/terror/just-lsp/pull/285) by [terror](https://github.com/terror))
- Allow multiple `metadata` attributes on recipes ([#265](https://github.com/terror/just-lsp/pull/265) by [terror](https://github.com/terror))
- Fix formatting for justfiles with relative imports ([#258](https://github.com/terror/just-lsp/pull/258) by [terror](https://github.com/terror))

### Misc

- Bump tree-sitter-highlight from 0.26.5 to 0.26.6 ([#279](https://github.com/terror/just-lsp/pull/279) by [app/dependabot](https://github.com/app/dependabot))
- Set `just-lsp` as web playground header ([#278](https://github.com/terror/just-lsp/pull/278) by [terror](https://github.com/terror))
- Collapse features section in readme ([#277](https://github.com/terror/just-lsp/pull/277) by [terror](https://github.com/terror))
- Replace panic with error in `Document::format` ([#273](https://github.com/terror/just-lsp/pull/273) by [terror](https://github.com/terror))
- Move document formatting to `Document` ([#272](https://github.com/terror/just-lsp/pull/272) by [terror](https://github.com/terror))
- Add support for parsing modules from `Document` ([#269](https://github.com/terror/just-lsp/pull/269) by [terror](https://github.com/terror))
- Add support for parsing imports from `Document` ([#268](https://github.com/terror/just-lsp/pull/268) by [terror](https://github.com/terror))
- Bump tokio from 1.49.0 to 1.50.0 ([#260](https://github.com/terror/just-lsp/pull/260) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter from 0.26.5 to 0.26.6 ([#259](https://github.com/terror/just-lsp/pull/259) by [app/dependabot](https://github.com/app/dependabot))
- Document command-line interface usage ([#257](https://github.com/terror/just-lsp/pull/257) by [terror](https://github.com/terror))

## [0.3.4](https://github.com/terror/just-lsp/releases/tag/0.3.4) - 2026-02-26

### Added

- Add support for `doc` attribute with no arguments ([#254](https://github.com/terror/just-lsp/pull/254) by [terror](https://github.com/terror))
- Add support for `exit-message` attribute ([#253](https://github.com/terror/just-lsp/pull/253) by [terror](https://github.com/terror))
- Add support for `no-exit-message` setting ([#252](https://github.com/terror/just-lsp/pull/252) by [terror](https://github.com/terror))
- Add support for shell-expanded strings ([#233](https://github.com/terror/just-lsp/pull/233) by [terror](https://github.com/terror))

### Fixed

- Fix false positive for recipe named `import` ([#240](https://github.com/terror/just-lsp/pull/240) by [Person-93](https://github.com/Person-93))
- Allow multiple arguments in `script` attribute ([#250](https://github.com/terror/just-lsp/pull/250) by [rmburg](https://github.com/rmburg))
- Fix `metadata` attribute arity to allow multiple arguments ([#244](https://github.com/terror/just-lsp/pull/244) by [terror](https://github.com/terror))
- Fix alias and dependency parsing for module-path targets ([#234](https://github.com/terror/just-lsp/pull/234) by [terror](https://github.com/terror))

### Misc

- Bump inventory from 0.3.21 to 0.3.22 ([#248](https://github.com/terror/just-lsp/pull/248) by [app/dependabot](https://github.com/app/dependabot))
- Bump anyhow from 1.0.101 to 1.0.102 ([#247](https://github.com/terror/just-lsp/pull/247) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.5.59 to 4.5.60 ([#246](https://github.com/terror/just-lsp/pull/246) by [app/dependabot](https://github.com/app/dependabot))
- Update tree-sitter parser ([#251](https://github.com/terror/just-lsp/pull/251) by [terror](https://github.com/terror))
- Bump tempfile from 3.25.0 to 3.26.0 ([#245](https://github.com/terror/just-lsp/pull/245) by [app/dependabot](https://github.com/app/dependabot))
- Add visual studio code section in readme ([#243](https://github.com/terror/just-lsp/pull/243) by [terror](https://github.com/terror))
- Bump cc from 1.2.55 to 1.2.56 ([#238](https://github.com/terror/just-lsp/pull/238) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.5.57 to 4.5.59 ([#237](https://github.com/terror/just-lsp/pull/237) by [app/dependabot](https://github.com/app/dependabot))
- Bump env_logger from 0.11.8 to 0.11.9 ([#236](https://github.com/terror/just-lsp/pull/236) by [app/dependabot](https://github.com/app/dependabot))
- Bump tempfile from 3.24.0 to 3.25.0 ([#229](https://github.com/terror/just-lsp/pull/229) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter-highlight from 0.26.3 to 0.26.5 ([#230](https://github.com/terror/just-lsp/pull/230) by [app/dependabot](https://github.com/app/dependabot))
- Bump anyhow from 1.0.100 to 1.0.101 ([#231](https://github.com/terror/just-lsp/pull/231) by [app/dependabot](https://github.com/app/dependabot))

## [0.3.3](https://github.com/terror/just-lsp/releases/tag/0.3.3) - 2026-02-03

### Added

- Add support for format strings ([#225](https://github.com/terror/just-lsp/pull/225) by [terror](https://github.com/terror))
- Add support for `arg` attribute ([#218](https://github.com/terror/just-lsp/pull/218) by [terror](https://github.com/terror))

### Misc

- Insert raw names for setting and attribute completions ([#226](https://github.com/terror/just-lsp/pull/226) by [terror](https://github.com/terror))
- Bump bytes from 1.10.1 to 1.11.1 ([#224](https://github.com/terror/just-lsp/pull/224) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.54 to 1.2.55 ([#223](https://github.com/terror/just-lsp/pull/223) by [app/dependabot](https://github.com/app/dependabot))
- Bump tree-sitter from 0.26.3 to 0.26.5 ([#222](https://github.com/terror/just-lsp/pull/222) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.5.54 to 4.5.57 ([#221](https://github.com/terror/just-lsp/pull/221) by [app/dependabot](https://github.com/app/dependabot))
- Bump regex from 1.12.2 to 1.12.3 ([#220](https://github.com/terror/just-lsp/pull/220) by [app/dependabot](https://github.com/app/dependabot))
- Bump cc from 1.2.52 to 1.2.54 ([#216](https://github.com/terror/just-lsp/pull/216) by [app/dependabot](https://github.com/app/dependabot))
- Remove redundant diagnostic sort in analyze subcommand ([#217](https://github.com/terror/just-lsp/pull/217) by [terror](https://github.com/terror))
- Bump cc from 1.2.51 to 1.2.52 ([#214](https://github.com/terror/just-lsp/pull/214) by [app/dependabot](https://github.com/app/dependabot))

## [0.3.2](https://github.com/terror/just-lsp/releases/tag/0.3.2) - 2026-01-08

### Added

- Add deprecation warning for `windows-powershell` setting ([#211](https://github.com/terror/just-lsp/pull/211) by [terror](https://github.com/terror))
- Add deprecation warnings for `env_var` and `env_var_or_default` functions ([#210](https://github.com/terror/just-lsp/pull/210) by [terror](https://github.com/terror))
- Add support for `unexport` keyword ([#205](https://github.com/terror/just-lsp/pull/205) by [terror](https://github.com/terror))

### Fixed

- Fix attribute parsing for comma-separated syntax in recipes ([#198](https://github.com/terror/just-lsp/pull/198) by [terror](https://github.com/terror))

### Misc

- Use `inventory` for rule registration ([#207](https://github.com/terror/just-lsp/pull/207) by [terror](https://github.com/terror))
- Remove `once_cell` dependency in favor of standard library equivalents ([#206](https://github.com/terror/just-lsp/pull/206) by [terror](https://github.com/terror))
- Bump tokio from 1.48.0 to 1.49.0 ([#203](https://github.com/terror/just-lsp/pull/203) by [app/dependabot](https://github.com/app/dependabot))
- Bump tokio-stream from 0.1.17 to 0.1.18 ([#202](https://github.com/terror/just-lsp/pull/202) by [app/dependabot](https://github.com/app/dependabot))
- Bump clap from 4.5.53 to 4.5.54 ([#201](https://github.com/terror/just-lsp/pull/201) by [app/dependabot](https://github.com/app/dependabot))
- Bump serde_json from 1.0.148 to 1.0.149 ([#200](https://github.com/terror/just-lsp/pull/200) by [app/dependabot](https://github.com/app/dependabot))

## [0.3.1](https://github.com/terror/just-lsp/releases/tag/0.3.1) - 2026-01-01

### Added

- Warn on duplicate recipe dependencies with same arguments ([#191](https://github.com/terror/just-lsp/pull/191) by [terror](https://github.com/terror))

### Fixed

- Extend parser to handle module path syntax ([#193](https://github.com/terror/just-lsp/pull/193) by [terror](https://github.com/terror))

### Misc

- Add dependabot workflow ([#190](https://github.com/terror/just-lsp/pull/190) by [terror](https://github.com/terror))
- Update dependencies ([#189](https://github.com/terror/just-lsp/pull/189) by [terror](https://github.com/terror))
- Remove unused `start` script in `/bin` ([#188](https://github.com/terror/just-lsp/pull/188) by [terror](https://github.com/terror))

## [0.3.0](https://github.com/terror/just-lsp/releases/tag/0.3.0) - 2025-12-26

### Added

- Add general duplicate attribute rule ([#164](https://github.com/terror/just-lsp/pull/164) by [terror](https://github.com/terror))
- Add parallel attribute rule for recipes without enough dependencies ([#170](https://github.com/terror/just-lsp/pull/170) by [terror](https://github.com/terror))
- Add rule for `[script]` recipes with a shebang ([#155](https://github.com/terror/just-lsp/pull/155) by [terror](https://github.com/terror))
- Add rule for alias/recipe conflicts ([#146](https://github.com/terror/just-lsp/pull/146) by [terror](https://github.com/terror))
- Add rule for detecting duplicate default attributes ([#145](https://github.com/terror/just-lsp/pull/145) by [terror](https://github.com/terror))
- Add rule for detecting working directory attribute conflicts ([#172](https://github.com/terror/just-lsp/pull/172) by [terror](https://github.com/terror))
- Add rule for reused variable names ([#148](https://github.com/terror/just-lsp/pull/148) by [terror](https://github.com/terror))
- Add rules for mixed indentation ([#149](https://github.com/terror/just-lsp/pull/149) by [terror](https://github.com/terror))
- Add support for `textDocument/semanticTokens` ([#154](https://github.com/terror/just-lsp/pull/154) by [terror](https://github.com/terror))
- Improve syntax-related error messages ([#175](https://github.com/terror/just-lsp/pull/175) by [terror](https://github.com/terror))

### Fixed

- Detect catch-all parameters in unused parameters rule ([#182](https://github.com/terror/just-lsp/pull/182) by [terror](https://github.com/terror))
- Honor positional arguments when warning about unused parameters ([#157](https://github.com/terror/just-lsp/pull/157) by [terror](https://github.com/terror))
- Properly convert positions to tree-sitter points for node selection ([#166](https://github.com/terror/just-lsp/pull/166) by [terror](https://github.com/terror))

### Misc

- Lift out a `HighlightConfig` for tokenizer ([#186](https://github.com/terror/just-lsp/pull/186) by [terror](https://github.com/terror))
- Avoid manual tree traversal in mixed indentation rule ([#185](https://github.com/terror/just-lsp/pull/185) by [terror](https://github.com/terror))
- Use `Recipe` in inconsistent indentation rule ([#184](https://github.com/terror/just-lsp/pull/184) by [terror](https://github.com/terror))
- Use `TextNode` for recipe name ([#183](https://github.com/terror/just-lsp/pull/183) by [terror](https://github.com/terror))
- Refactor rules to use `define_rule` macro ([#180](https://github.com/terror/just-lsp/pull/180) by [terror](https://github.com/terror))
- Add custom diagnostic type ([#179](https://github.com/terror/just-lsp/pull/179) by [terror](https://github.com/terror))
- Rename `display_name` to `message` for `Rule` ([#178](https://github.com/terror/just-lsp/pull/178) by [terror](https://github.com/terror))
- Remove duplicate test document helpers in favour of `Document::from` ([#177](https://github.com/terror/just-lsp/pull/177) by [terror](https://github.com/terror))
- Simplify parallel dependency diagnostics generation ([#176](https://github.com/terror/just-lsp/pull/176) by [terror](https://github.com/terror))
- Make `Rule::diagnostic` take an immutable reference ([#174](https://github.com/terror/just-lsp/pull/174) by [terror](https://github.com/terror))
- Assert entire collections in `Document` tests ([#173](https://github.com/terror/just-lsp/pull/173) by [terror](https://github.com/terror))
- Add server test for document change before open ([#169](https://github.com/terror/just-lsp/pull/169) by [terror](https://github.com/terror))
- Remove `idx` suffix from intermediate definitions ([#168](https://github.com/terror/just-lsp/pull/168) by [terror](https://github.com/terror))
- Encapsulate `Position` and `Point` conversions in extension traits ([#167](https://github.com/terror/just-lsp/pull/167) by [terror](https://github.com/terror))
- Expand feature documentation in readme ([#163](https://github.com/terror/just-lsp/pull/163) by [terror](https://github.com/terror))
- Replace recipe argument `if let` with `map` ([#162](https://github.com/terror/just-lsp/pull/162) by [terror](https://github.com/terror))
- Add shebang field onto `Recipe` ([#161](https://github.com/terror/just-lsp/pull/161) by [terror](https://github.com/terror))
- Add homebrew to package manager table ([#160](https://github.com/terror/just-lsp/pull/160) by [terror](https://github.com/terror))
- Simplify document test range formatting ([#159](https://github.com/terror/just-lsp/pull/159) by [terror](https://github.com/terror))
- Allow ranges to be asserted for analyzer tests ([#158](https://github.com/terror/just-lsp/pull/158) by [terror](https://github.com/terror))
- Handle line continuations and shebang recipes in inconsistent indentation rule ([#156](https://github.com/terror/just-lsp/pull/156) by [terror](https://github.com/terror))
- Update readme documentation for Neovim 0.11+ ([#153](https://github.com/terror/just-lsp/pull/153) by [terror](https://github.com/terror))
- Add newly added builtin constructs ([#152](https://github.com/terror/just-lsp/pull/152) by [terror](https://github.com/terror))
- Put builtin extractors onto `RuleContext` ([#151](https://github.com/terror/just-lsp/pull/151) by [terror](https://github.com/terror))
- Lift out enabled setting helper onto `RuleContext` ([#150](https://github.com/terror/just-lsp/pull/150) by [terror](https://github.com/terror))
- Remove stale entries from changelog ([#147](https://github.com/terror/just-lsp/pull/147) by [terror](https://github.com/terror))
- Add documentation to `Resolver` methods ([#144](https://github.com/terror/just-lsp/pull/144) by [terror](https://github.com/terror))
- Replace `pub` keyword with `pub(crate)` ([#143](https://github.com/terror/just-lsp/pull/143) by [terror](https://github.com/terror))

## [0.2.8](https://github.com/terror/just-lsp/releases/tag/0.2.8) - 2025-11-11

### Added

- Add web playground ([#117](https://github.com/terror/just-lsp/pull/117) by [terror](https://github.com/terror))
- Enable release LTO with single codegen unit ([#120](https://github.com/terror/just-lsp/pull/120) by [terror](https://github.com/terror))

### Fixed

- Fix escaped brace handling in recipe command text ([#126](https://github.com/terror/just-lsp/pull/126) by [terror](https://github.com/terror))
- Replace global mutex with scoped `RwLock` ([#123](https://github.com/terror/just-lsp/pull/123) by [terror](https://github.com/terror))

### Misc

- Enable lints for root workspace ([#141](https://github.com/terror/just-lsp/pull/141) by [terror](https://github.com/terror))
- Update edition to 2024 ([#139](https://github.com/terror/just-lsp/pull/139) by [terror](https://github.com/terror))
- Expand coverage workflow to include all workspace targets ([#138](https://github.com/terror/just-lsp/pull/138) by [terror](https://github.com/terror))
- Enforce stricter default clippy ruleset ([#134](https://github.com/terror/just-lsp/pull/134) by [terror](https://github.com/terror))
- Add attribute extraction to `Document` ([#133](https://github.com/terror/just-lsp/pull/133) by [terror](https://github.com/terror))
- Add function call extraction to `Document` ([#132](https://github.com/terror/just-lsp/pull/132) by [terror](https://github.com/terror))
- Rename `ctx` to `context` for explicitness ([#131](https://github.com/terror/just-lsp/pull/131) by [terror](https://github.com/terror))
- Rename `update-contributors` crate to `just-lsp-changelog` ([#129](https://github.com/terror/just-lsp/pull/129) by [terror](https://github.com/terror))
- Refactor analyzer into rule-based system ([#124](https://github.com/terror/just-lsp/pull/124) by [terror](https://github.com/terror))
- Track code coverage metrics ([#122](https://github.com/terror/just-lsp/pull/122) by [terror](https://github.com/terror))

## [0.2.7](https://github.com/terror/just-lsp/releases/tag/0.2.7) - 2025-09-25

### Added

- Add `analyze` subcommand ([#116](https://github.com/terror/just-lsp/pull/116) by [terror](https://github.com/terror))

### Fixed

- Allow attributes on exported assignments ([#115](https://github.com/terror/just-lsp/pull/115) by [terror](https://github.com/terror))
- Fix parser to handle variables after hash in recipe commands ([#114](https://github.com/terror/just-lsp/pull/114) by [terror](https://github.com/terror))
- Add parser extension workflow to readme ([#113](https://github.com/terror/just-lsp/pull/113) by [terror](https://github.com/terror))
- Extend parser to allow attributes on modules ([#112](https://github.com/terror/just-lsp/pull/112) by [terror](https://github.com/terror))

### Misc

- Add release version to `default` attribute ([#110](https://github.com/terror/just-lsp/pull/110) by [dpassen](https://github.com/dpassen))

## [0.2.6](https://github.com/terror/just-lsp/releases/tag/0.2.6) - 2025-09-25

### Added

- Add `default` built-in attribute ([#103](https://github.com/terror/just-lsp/pull/103) by [terror](https://github.com/terror))
- Add support for attributes on variables ([#100](https://github.com/terror/just-lsp/pull/100) by [terror](https://github.com/terror))

### Fixed

- Properly handle dependency arguments ([#105](https://github.com/terror/just-lsp/pull/105) by [terror](https://github.com/terror))

### Misc

- Remove unnecessary full import path qualifiers ([#102](https://github.com/terror/just-lsp/pull/102) by [terror](https://github.com/terror))
- Fix typo in readme ([#101](https://github.com/terror/just-lsp/pull/101) by [terror](https://github.com/terror))
- Be more explicit about `Node` lifetime elision ([#98](https://github.com/terror/just-lsp/pull/98) by [terror](https://github.com/terror))
- Add downloads badge to readme ([#97](https://github.com/terror/just-lsp/pull/97) by [terror](https://github.com/terror))

## [0.2.5](https://github.com/terror/just-lsp/releases/tag/0.2.5) - 2025-08-02

### Fixed

- Detect variable usage in default recipe parameters ([#94](https://github.com/terror/just-lsp/pull/94) by [terror](https://github.com/terror))
- Fix nested function call argument parsing ([#89](https://github.com/terror/just-lsp/pull/89) by [terror](https://github.com/terror))

### Misc

- Update dependencies ([#95](https://github.com/terror/just-lsp/pull/95) by [terror](https://github.com/terror))
- Reduce headings in most recent changelog entry ([#87](https://github.com/terror/just-lsp/pull/87) by [terror](https://github.com/terror))

## [0.2.4](https://github.com/terror/just-lsp/releases/tag/0.2.4) - 2025-07-18

### Added

- Add `parallel` to builtin attributes ([#83](https://github.com/terror/just-lsp/pull/83) by [dpassen](https://github.com/dpassen))

### Fixed

- Revert back to using `just --fmt` on format ([#85](https://github.com/terror/just-lsp/pull/85) by [terror](https://github.com/terror))

### Misc

- Interpolate in format strings directly ([#84](https://github.com/terror/just-lsp/pull/84) by [terror](https://github.com/terror))

## [0.2.3](https://github.com/terror/just-lsp/releases/tag/0.2.3) - 2025-06-03

### Fixed

- Fix formatting by using `just --dump` instead of `just --fmt` ([#77](https://github.com/terror/just-lsp/pull/77) by [DoctorDalek1963](https://github.com/DoctorDalek1963))

### Misc

- Add backtraces to server error messages ([#79](https://github.com/terror/just-lsp/pull/79) by [terror](https://github.com/terror))
- Update dependencies ([#78](https://github.com/terror/just-lsp/pull/78) by [terror](https://github.com/terror))

## [0.2.2](https://github.com/terror/just-lsp/releases/tag/0.2.2) - 2025-05-09

### Fixed

- Remove warnings for default exported recipe parameters ([#70](https://github.com/terror/just-lsp/pull/70) by [terror](https://github.com/terror))
- Don't warn for exported recipe parameters ([#66](https://github.com/terror/just-lsp/pull/66) by [terror](https://github.com/terror))

### Misc

- Use backticks where applicable in analyzer error messages ([#74](https://github.com/terror/just-lsp/pull/74) by [terror](https://github.com/terror))
- Add zed extension to usage section ([#73](https://github.com/terror/just-lsp/pull/73) by [terror](https://github.com/terror))

## [0.2.1](https://github.com/terror/just-lsp/releases/tag/0.2.1) - 2025-05-02

### Misc

- Fix typo in Cargo.toml keywords ([#61](https://github.com/terror/just-lsp/pull/61) by [39bytes](https://github.com/39bytes))
- Add `glibc` targets for linux in release workflow ([#63](https://github.com/terror/just-lsp/pull/63) by [39bytes](https://github.com/39bytes))
- Truncate code sections in development instructions ([#62](https://github.com/terror/just-lsp/pull/62) by [terror](https://github.com/terror))
- Add mason to readme installation section ([#57](https://github.com/terror/just-lsp/pull/57) by [terror](https://github.com/terror))
- Add release badge to readme ([#56](https://github.com/terror/just-lsp/pull/56) by [terror](https://github.com/terror))
- Add changelog document ([#54](https://github.com/terror/just-lsp/pull/54) by [terror](https://github.com/terror))

## [0.2.0](https://github.com/terror/just-lsp/releases/tag/0.2.0) - 2025-04-07

### Added

- Add formatting support ([#51](https://github.com/terror/just-lsp/pull/51) by [terror](https://github.com/terror))
- Add check for circular recipe dependencies ([#50](https://github.com/terror/just-lsp/pull/50) by [terror](https://github.com/terror))

### Misc

- Add usage section to readme ([#48](https://github.com/terror/just-lsp/pull/48) by [terror](https://github.com/terror))
- Simplify variable export check ([#47](https://github.com/terror/just-lsp/pull/47) by [terror](https://github.com/terror))
- Update `env_logger` to latest version ([#46](https://github.com/terror/just-lsp/pull/46) by [terror](https://github.com/terror))
- Add `ci` recipe to justfile ([#45](https://github.com/terror/just-lsp/pull/45) by [terror](https://github.com/terror))
- Put hover resolution logic into `Resolver` ([#44](https://github.com/terror/just-lsp/pull/44) by [terror](https://github.com/terror))
- Add additional packaging information to readme ([#42](https://github.com/terror/just-lsp/pull/42) by [terror](https://github.com/terror))

## [0.1.3](https://github.com/terror/just-lsp/releases/tag/0.1.3) - 2025-03-31

### Added

- Add warnings for unused variables ([#33](https://github.com/terror/just-lsp/pull/33) by [terror](https://github.com/terror))
- Add warnings for unused recipe parameters ([#28](https://github.com/terror/just-lsp/pull/28) by [terror](https://github.com/terror))
- Add code actions for recipes ([#34](https://github.com/terror/just-lsp/pull/34) by [terror](https://github.com/terror))

### Fixed

- Properly resolve identifier definitions ([#31](https://github.com/terror/just-lsp/pull/31) by [terror](https://github.com/terror))
- Don't warn for unused exported variables ([#37](https://github.com/terror/just-lsp/pull/37) by [terror](https://github.com/terror))

### Misc

- Lift attributes onto `Recipe` ([#39](https://github.com/terror/just-lsp/pull/39) by [terror](https://github.com/terror))
- Add a recipe for testing the release workflow ([#36](https://github.com/terror/just-lsp/pull/36) by [terror](https://github.com/terror))
- Handle hover for local symbols ([#32](https://github.com/terror/just-lsp/pull/32) by [terror](https://github.com/terror))
- Make analyzer tests easier to write ([#29](https://github.com/terror/just-lsp/pull/29) by [terror](https://github.com/terror))
