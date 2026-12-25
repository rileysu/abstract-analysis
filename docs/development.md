# Development

## Setup

- `rust-toolchain.toml` pins Rust 1.97 with Clippy and rustfmt, which `rustup` installs. `git` must be on the `PATH`.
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

## Architecture

- `crates/abstract-analysis` is the library and does all the work, including git. `crates/abstract-analysis-cli` only parses arguments, reads the config file and prints the report.
- A metric is one module under `metrics/`, a measure is one module under `measures/`, and a language is one module under `language/`. Only a language module names the nodes of a grammar.
- Measures are internal to the library (ADR 0004).

## Standards

- Raise `SCHEMA_VERSION` in `report.rs` when a JSON field is removed or changes meaning, and a metric's `DEFINITION_VERSION` when a change to it changes values already stored.

## Enforced by tooling

| Tool | Config | Runs in |
| --- | --- | --- |
| rustfmt | Its defaults | CI |
| Clippy, with warnings as errors | Its defaults | CI |

## Verifying a change

- Hand-worked cases are files in `crates/abstract-analysis/cases/<language>/`. A line states what it adds after `//~`, such as `//~ sloc`, and a line without the marker adds nothing. Copy `cases/rust/lines.rs`.
- Tests of the binary are in `crates/abstract-analysis-cli/tests/cli.rs`.
- A new node name in a grammar fails a test until the language module maps it or lists it as ignored.
- Before pushing, run the Check format, Lint and Test commands. CI in `.github/workflows/ci.yml` runs the same three on Linux and macOS, and Windows is untested.
