# Development

## Setup

- `rust-toolchain.toml` pins Rust 1.97 with Clippy and rustfmt, which `rustup` installs. `git` must be on the `PATH`.
- `just compare` also needs `just`, `curl`, `shasum` and network access. It installs the rest under `target/compare/`, which holds `cccc`, `scc` and the repos it compares on. It builds `cccc` with the newer Rust that `justfile` names, which `rustup` fetches when it is missing.
- Claude Code loads the rflow plugin from `.claude/settings.json` once you trust the repo. That file registers the `rileysu/rflow` marketplace and turns off Claude Code's bundled skills.
- OpenCode loads rflow and this guide from `opencode.json`.
- `models.json` names the model each rflow agent tier runs on, per harness. Edit it to change an agent's model.

## Commands

| Purpose | Command |
| --- | --- |
| Build | `cargo build --workspace` |
| Run | `cargo run -p abstract-analysis-cli -- measure [PATH] --format text\|json` |
| Test | `cargo test --workspace --locked` |
| Run one test | `cargo test --workspace <name>` |
| Format | `cargo fmt --all` |
| Check format | `cargo fmt --all --check` |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Compare the measures with `cccc` and `scc` | `just compare` |

## Architecture

- `crates/abstract-analysis` is the library and does all the work, including git. `crates/abstract-analysis-cli` only parses arguments, reads the config file and prints the report.
- A metric is one module under `metrics/`, a measure is one module under `measures/`, and a language is one module under `language/`. Only a language module names the nodes of a grammar.
- A language module implements the `Syntax` trait of `language/mod.rs`, and is registered as a variant of `Language` with its line in `Language::syntax`.
- Measures are internal to the library (ADR 0004). The comparison with `cccc` and `scc` is therefore an ignored test in `measures/compare/mod.rs`.
- The `Difference` enum in `language/mod.rs` is the list of code that the comparison skips. Each language module finds those of its syntax, and `measures/compare/ours.rs` finds those that are the same in every language.

## Standards

- Raise `SCHEMA_VERSION` in `report.rs` when a JSON field is removed or changes meaning, and a metric's `DEFINITION_VERSION` when a change to it changes values already stored.
- A new crate has `[lints]` with `workspace = true` in its `Cargo.toml`, or the workspace lints skip it.

## Enforced by tooling

| Tool | Config | Runs in |
| --- | --- | --- |
| rustfmt | Its defaults | CI |
| Clippy, with warnings as errors | Its defaults, plus `[workspace.lints.clippy]` in `Cargo.toml`, which requires `foo/mod.rs` over `foo.rs` for a module with submodules | CI |

## Verifying a change

- Hand-worked cases are files in `crates/abstract-analysis/cases/<language>/`. A line states what it adds after `//~`, such as `//~ sloc`, and a line without the marker adds nothing. Copy `cases/rust/lines.rs`.
- Tests of the binary are in `crates/abstract-analysis-cli/tests/cli.rs`.
- A new node name in a grammar fails a test until the language module maps it or lists it as ignored.
- Before a release, run `just compare`, which CI does not run. Fix each mismatch, or, where our value follows the rules, add a `Difference` that matches as little as it can, with a hand-worked case such as those in `cases/<language>/references.*`.
- The repos `just compare` clones are data. Read them, and never build or run anything from them.
- Before pushing, run the Check format, Lint and Test commands. CI in `.github/workflows/ci.yml` runs the same three on Linux and macOS, and Windows is untested.
