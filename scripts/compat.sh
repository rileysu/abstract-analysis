#!/usr/bin/env bash
# Build a minimal loader against older tree-sitter cores with the same five grammar crates.
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
tmp="$root/target/compat"; mkdir -p "$tmp/src"
cat > "$tmp/src/main.rs" <<'RS'
fn main() {
    let langs: [(&str, tree_sitter::Language); 6] = [
        ("rust", tree_sitter_rust::LANGUAGE.into()),
        ("python", tree_sitter_python::LANGUAGE.into()),
        ("javascript", tree_sitter_javascript::LANGUAGE.into()),
        ("typescript", tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        ("tsx", tree_sitter_typescript::LANGUAGE_TSX.into()),
        ("bash", tree_sitter_bash::LANGUAGE.into()),
    ];
    for (n, l) in langs {
        let mut p = tree_sitter::Parser::new();
        print!("{n}={} ", if p.set_language(&l).is_ok() { "loads" } else { "FAILS" });
    }
    println!();
}
RS
for v in "$@"; do
  cat > "$tmp/Cargo.toml" <<TOML
[package]
name = "compat"
version = "0.0.0"
edition = "2021"
[workspace]
[dependencies]
tree-sitter = "=$v"
tree-sitter-rust = "=0.24.2"
tree-sitter-python = "=0.25.0"
tree-sitter-javascript = "=0.25.0"
tree-sitter-typescript = "=0.23.2"
tree-sitter-bash = "=0.25.1"
TOML
  rm -f "$tmp/Cargo.lock"
  if out=$(cargo run -q --release --manifest-path "$tmp/Cargo.toml" 2>&1); then echo "tree-sitter $v: $out"
  else echo "tree-sitter $v: BUILD FAILS: $(echo "$out" | grep -E '^error' | head -2 | tr '\n' ' ')"; fi
done
