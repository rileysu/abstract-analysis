# Parse every language with tree-sitter and compute the metrics ourselves

Every metric needs a syntax tree in Rust, Python, JS/TS and shell. We parse all of them with tree-sitter and its official grammars, and compute each metric on that tree ourselves. One tree API then serves every language, and one list of branching constructs can apply to all of them.

## Considered Options

- Native parsers, being `ra_ap_syntax`, `ruff_python_parser`, `oxc_parser` and `brush-parser`. Rejected although they are more precise, because they bring four tree APIs, most of them unstable, and each metric would be written once per API.
- Build on `big-code-analysis`, which already computes most of our metrics. Rejected because it is a small project whose metric values can change between minor versions, and its branch counting rules differ by language.
- `konomanoasa-tree-sitter-bash` for shell, which fails on fewer files than the official grammar. Rejected because it is a new project that appears to have one publisher.
- Patch or fork a grammar that rejects valid code. Rejected for v1 because each patch is a parser we must maintain, and fixing Rust's `str!` macro and frontmatter moved no metric by more than 0.013 percentage points in 7 repos.

## Consequences

- The official grammars are updated slowly, so new syntax can fail to parse until they catch up.
- The official bash grammar also parses POSIX sh, but it rejects some valid POSIX syntax and all 6 `configure` scripts we tested.
- Each language module names the nodes of one grammar, so replacing a grammar means revising that module.
