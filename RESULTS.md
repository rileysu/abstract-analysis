# tree-sitter grammars prototype results

Throwaway prototype. It answers whether the tree-sitter grammars for Rust, Python, JS/TS and bash build together on one tree-sitter version, and how often they produce `ERROR` or `MISSING` nodes.

## Verdict

All five grammar crates build and load in one binary on tree-sitter 0.27.3 with no changes. Error rates on real Rust, JS, TS and Python files are 0 to 0.1% of bytes. tree-sitter-bash is the weak grammar. 3 of 6 autoconf `configure` scripts and 14 of 776 bash scripts collapse into one file-wide `ERROR` node. tree-sitter-typescript 0.23.2 misses 7 of 22 TypeScript 5.x constructs tested.

## Setup

| Item | Value |
| --- | --- |
| Hardware | Apple M5 (`sysctl -n machdep.cpu.brand_string`) |
| Toolchain | cargo 1.97.1, rustc 1.97.1, edition 2024 |
| Profile | `--release` (opt-level 3), single thread |
| Timing | best of 5 full passes, files preloaded in memory, `Parser::parse` only |
| Error bytes | sum of outermost `ERROR` node byte ranges (nested ones not double counted). `MISSING` nodes have 0 bytes and are counted separately |

## 1. Build and load

| Crate | Version used | Newest on crates.io (2026-12-22) | Grammar ABI | Loads on 0.27.3 |
| --- | --- | --- | ---: | --- |
| tree-sitter | 0.27.3 | 0.27.3 | supports 13 to 15 | n/a |
| tree-sitter-rust | 0.24.2 | 0.24.2 | 15 | yes |
| tree-sitter-python | 0.25.0 | 0.25.0 | 15 | yes |
| tree-sitter-javascript | 0.25.0 | 0.25.0 | 15 | yes |
| tree-sitter-typescript (typescript and tsx) | 0.23.2 | 0.23.2 | 14 | yes |
| tree-sitter-bash | 0.25.1 | 0.25.1 | 15 | yes |
| tree-sitter-language | 0.1.9 | 0.1.9 | n/a | n/a |

Versions match the prior research. tree-sitter-typescript 0.23.2 was released 2024-11-11, 25 months before this run rather than 13.

Older cores with the same grammar crates (`scripts/compat.sh`, `results/compat.txt`)

| tree-sitter core | Result |
| --- | --- |
| 0.27.3, 0.26.13, 0.25.10, 0.25.0 | all six languages load |
| 0.24.7 | builds, but rust, python, javascript and bash fail `set_language` (ABI 15 unsupported). typescript and tsx load |
| 0.22.6, 0.20.10 | does not build. `Language: From<LanguageFn>` is missing |

So any metric crate pinned below tree-sitter 0.25 cannot share these grammar crates.

## Samples

| Sample | Source | Pin | Files |
| --- | --- | --- | ---: |
| rust / ripgrep | BurntSushi/ripgrep, all `*.rs` | 16.0.0 `669cb4c755db` | 105 |
| rust / tokio | tokio-rs/tokio, all `*.rs` | tokio-1.55.0 `5fb19a83dcd2` | 824 |
| python / cpython-lib-excl-test | python/cpython `Lib/**/*.py` minus `Lib/test` | v3.15.3 `3c3c05ec04b6` | 758 |
| python / cpython-lib-test | python/cpython `Lib/test/**/*.py` | v3.15.3 `3c3c05ec04b6` | 1304 |
| typescript / typescript-src | microsoft/TypeScript `src/**/*.ts` (v7.x tags hold the Go port) | v6.0.3 `050880ce59e3` | 709 |
| typescript / excalidraw | excalidraw/excalidraw `packages/**/*.ts` | master `9743fa54f920` | 433 |
| tsx / excalidraw | excalidraw/excalidraw `packages/**/*.tsx` | master `9743fa54f920` | 313 |
| javascript / node-lib | nodejs/node `lib/**/*.{js,mjs}` | v26.15.1 `941629326e97` | 438 |
| sh / git-t | git/git `t/**/*.sh` (POSIX sh test suite) | v2.56.1 `03b41523c576` | 1232 |
| sh / gnu-configure | autoconf `configure` from GNU tarballs hello-2.12.2, sed-4.9, grep-3.12, make-4.4.1, coreutils-9.7, tar-1.35 | ftp.gnu.org release tarballs | 6 |
| sh / gnu-build-aux | `build-aux/*` with a `/bin/sh` shebang from the same tarballs, perl polyglots removed | same | 78 |
| bash / bash-completion | scop/bash-completion `bash_completion`, `completions-core/*.bash`, `completions-fallback/*.bash` | main `9fc2ebb1b93a` | 541 |
| bash / oh-my-bash | ohmybash/oh-my-bash `**/*.{sh,bash}` | master `94c2977eda06` | 235 |
| snippets | hand-written newest-syntax files in `snippets/` | this branch | 89 |

## 2 to 4. Error nodes per sample

![Share of bytes inside ERROR nodes](results/error-bytes.svg)

| Sample | Grammar | Files | Files with ERROR/MISSING | Files >=50% in ERROR | MB | Bytes in ERROR | ERROR nodes | MISSING nodes | ms/MB |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| rust / ripgrep | rust | 105 | 0 (0.00%) | 0 | 1.90 | 0.000% | 0 | 0 | 41.7 |
| rust / tokio | rust | 824 | 0 (0.00%) | 0 | 5.99 | 0.000% | 0 | 0 | 39.6 |
| rust / snippets | rust | 21 | 4 (19.05%) | 0 | 0.00 | 0.885% | 7 | 1 | n/a |
| python / cpython-lib-excl-test | python | 758 | 28 (3.69%) | 0 | 12.41 | 0.001% | 39 | 0 | 41.8 |
| python / cpython-lib-test | python | 1304 | 36 (2.76%) | 0 | 25.90 | 0.085% | 64 | 0 | 55.1 |
| python / snippets | python | 19 | 3 (15.79%) | 0 | 0.00 | 1.785% | 7 | 0 | n/a |
| typescript / typescript-src | typescript | 709 | 4 (0.56%) | 0 | 20.29 | 0.000% | 4 | 0 | 30.7 |
| typescript / excalidraw | typescript | 433 | 1 (0.23%) | 0 | 5.74 | 0.000% | 1 | 0 | 32.0 |
| typescript / snippets | typescript | 22 | 7 (31.82%) | 1 | 0.00 | 8.968% | 11 | 1 | n/a |
| tsx / excalidraw | tsx | 313 | 4 (1.28%) | 0 | 3.49 | 0.000% | 4 | 0 | 48.1 |
| tsx / snippets | tsx | 4 | 0 (0.00%) | 0 | 0.00 | 0.000% | 0 | 0 | n/a |
| javascript / node-lib | javascript | 438 | 0 (0.00%) | 0 | 5.86 | 0.000% | 0 | 0 | 39.1 |
| javascript / snippets | javascript | 11 | 2 (18.18%) | 0 | 0.00 | 0.968% | 3 | 0 | n/a |
| sh / git-t | bash | 1232 | 3 (0.24%) | 0 | 8.67 | 0.001% | 5 | 0 | 11.6 |
| sh / gnu-configure | bash | 6 | 6 (100.00%) | 3 | 7.49 | 67.698% | 15 | 0 | 43.9 |
| sh / gnu-build-aux | bash | 78 | 0 (0.00%) | 0 | 1.20 | 0.000% | 0 | 0 | 37.0 |
| sh / snippets | bash | 12 | 3 (25.00%) | 0 | 0.00 | 0.250% | 3 | 0 | n/a |
| bash / bash-completion | bash | 541 | 48 (8.87%) | 11 | 0.98 | 19.283% | 62 | 5 | 39.7 |
| bash / oh-my-bash | bash | 235 | 13 (5.53%) | 3 | 0.88 | 8.594% | 12 | 4 | 39.0 |

Raw per-file data is in `results/json/`. Snippet parse trees are in `results/snippet-trees/`.

### Constructs behind errors in real files

| Grammar | Construct | Where |
| --- | --- | --- |
| python | `lazy import x` / `lazy from x import y` (PEP 810, 3.15) | all 39 errors in Lib excl. test, 34 in Lib/test |
| python | type param defaults `def f[T: int = int, **P = int, *Ts = int]` (PEP 696, 3.13) | test_type_params.py |
| python | unary `+` in match literal pattern `case +0:` | test_patma.py, 10 nodes |
| python | dedent inside parentheses `(bar.\n        baz)` | test_compile.py, cascades to 22 KB |
| python | `Union[*args, *(kwargs.values())]`, `a[:, :, c:d]` | test_annotationlib.py |
| typescript | tuple member named `symbol` `[symbol: Symbol, ...]` | compiler/types.ts, services/exportInfoMap.ts |
| typescript | variance annotation `<in out T>` | transformers/utilities.ts |
| typescript | mapped type over `keyof readonly any[]` | lib/es2015.symbol.wellknown.d.ts |
| typescript, tsx | type argument `f<typeof import("m")>()` | 5 excalidraw test files |
| bash (sh) | quoted newline in a case pattern `*"\n"enable_$x"\n"*)` | all 6 configure scripts, 4 B each |
| bash (sh) | read-write redirect `exec 8<>file` | git t9300 |
| bash (sh) | `${2:+ (from $2)}` with `(` in the alternate word | git lib-pack.sh |
| bash (sh) | `<<\EOF &&` here-doc followed by `&&` | git t9500 |
| bash | extglob inside `[[ ]]`, eg `[[ $x == @(a\|b) ]]` | bash-completion, swallows the rest of the function |
| bash | parameter expansion inside a case pattern `-${noargopts}H)` | bash-completion cvs, querybts, xmms |
| bash | `;` inside an expansion word `${out:+$out;}1` | oh-my-bash omb-prompt-colors.sh, whole file |
| bash | zsh-only `${(M)${(k)parameters[@]}:#...}` in a zsh branch | oh-my-bash git-completion.bash (correct to flag) |

### Whole-file collapse in tree-sitter-bash

grep-3.12, tar-1.35 and coreutils-9.7 `configure` parse to a root `ERROR` that holds the statements as flat children. grep and tar have no nested `ERROR` besides the four 4 B case-pattern errors, and the collapse stays after rewriting those patterns. Splitting grep's `configure` at blank lines (13,233 candidate cut points outside here-docs) into the smallest chunks that `bash -n` accepts (`scripts/chunk_errors.py`) gives zero errors in every chunk. The collapse is non-local error recovery, not one construct. Inside the collapsed tree one backtick substitution at grep `configure` L36231 runs for 13,313 lines. hello, sed and make `configure` share the same patterns and do not collapse.

For a metrics tool this means a function, branch or line count over these files reads 0 or garbage for the whole file rather than for one statement.

## 3. Newest syntax snippets

One construct per file in `snippets/`. Python files were checked with CPython 3.15.3 `compile()`. Rust files were checked with rustc 1.97.1 `--edition 2024`; files marked nightly need a `#![feature]`. "Misparse" means no error node but the tree is wrong for the construct.

| Language | Construct | Result |
| --- | --- | --- |
| TS | `satisfies` | ok |
| TS | `const` type parameters | ok (no node marks the `const` modifier) |
| TS | `using x = ...` / `await using x = ...` | misparse as assignment expression, in TS and TSX |
| TS | `for (using x of y)` / `for (await using x of y)` | ERROR |
| TS | decorators `@dec`, `@dec()`, `export @dec class` | ok |
| TS | parenthesised decorator `@(foo.bar[0])` | ERROR and MISSING `)` |
| TS | `accessor x`, `@dec accessor x` | ok |
| TS | `static accessor x` | ERROR |
| TS | `import ... with { type: "json" }` | ok |
| TS, JS | `export { x } from "m" with { type: "json" }` | ERROR |
| TS | `export type * from` / `export type * as T from` | ERROR |
| TS | variance annotations `in T`, `out T`, `in out T` | ERROR |
| TS | `import defer * as ns from` (TS 5.9) | ERROR |
| TS | `infer X extends`, template literal types, `asserts v is T`, `abstract new`, `override`, `#x in o`, `static {}`, named tuples, `const enum`, `declare global`, `unique symbol`, `??=`, regex `v` flag, `as const`, arbitrary module names, parameter properties | ok |
| TSX | JSX, `<T,>` generic arrow, `satisfies`, decorators, `accessor` | ok |
| JS | `using`, `await using`, `for (await using ...)` | ok (`for` form loses the `using` marker) |
| JS | `accessor x` (decorators proposal) | ERROR |
| JS | `import defer`, `import source` | ERROR |
| JS | class private members, static blocks, `#x in o`, logical assignment, top-level await, `import.meta`, import attributes, decorators, regex `v` flag and modifiers, hashbang, JSX | ok |
| Python | PEP 695 generic `def`/`class`, `type` statement, soft keyword `type` | ok |
| Python | PEP 696 type parameter defaults (3.13) | ERROR |
| Python | PEP 701 f-strings with same quotes, deep nesting, backslash, multi-line with comments, nested format spec | ok |
| Python | PEP 758 `except A, B:` and `except* A, B:` (3.14) | ok |
| Python | PEP 750 t-strings `t""`, `tr""`, `rt""` (3.14) | ok (parsed as a plain `string`, prefix only in `string_start`) |
| Python | PEP 649 deferred annotations (3.14) | ok (no new syntax) |
| Python | PEP 810 `lazy import` (3.15) | ERROR |
| Python | PEP 798 `[*xs for xs in y]` (3.15) | ok. `{**d for d in y}` is ERROR |
| Python | `match`, `except*`, PEP 646 `*Ts`, parenthesised `with`, walrus, positional-only | ok |
| Rust | let chains in `if` and `while` (1.88) | ok |
| Rust | `gen {}` / `gen move {}` blocks (nightly) | ok |
| Rust | `gen fn` / `async gen fn` (nightly) | ERROR and MISSING `;` |
| Rust | `unsafe extern "C" {}` | parses, but `safe fn` / `safe static` items are ERROR |
| Rust | `#[unsafe(no_mangle)]` attributes | ok (generic attribute) |
| Rust | `use<..>` precise capturing | ok |
| Rust | async closures `async \|x\|`, `async move \|x\|`, `AsyncFn` bound | ok |
| Rust | raw lifetimes `'r#fn` | ok |
| Rust | `&raw const` / `&raw mut`, `c""` / `cr""` literals, inline `const {}`, exclusive range patterns, `let else`, `async fn` in traits, `#[diagnostic::...]`, `if let` guards, `cfg_select!`, `try {}` (nightly), `!` type (nightly) | ok |
| Rust | default field values `a: u8 = 1`, `S { .. }` (nightly) | ERROR |
| Rust | `become` tail calls (nightly) | ERROR |
| sh | two here-docs on one line `cat <<A; cat <<B` | ERROR |
| sh | read-write redirect `5<>file` | ERROR |
| sh | `<<-` here-docs, `case` with `(pat)`, all POSIX `${x#..}` forms, `$(( ))`, nested `$()` and backticks, `eval`, subshell functions | ok |
| bash | `ls !(*.o)` extglob outside `case` | ERROR |
| bash | `[[ =~ ]]`, arrays and assoc arrays, `${x,,}` `${x@Q}` `${!p@}`, `\|&`, `&>>`, `$''`, `coproc`, `;;&` `;&`, `select`, C-style `for`, here-strings, `local -n` | ok |

## 5. Parse time

Per grammar over all real-file samples (snippets excluded), Apple M5, `--release`.

| Grammar | Corpus MB | Best parse s | ms/MB | MB/s |
| --- | ---: | ---: | ---: | ---: |
| rust | 7.88 | 0.316 | 40.1 | 24.9 |
| python | 38.31 | 1.945 | 50.8 | 19.7 |
| javascript | 5.86 | 0.229 | 39.1 | 25.6 |
| typescript | 26.03 | 0.807 | 31.0 | 32.2 |
| tsx | 3.49 | 0.168 | 48.1 | 20.8 |
| bash | 19.23 | 0.547 | 28.5 | 35.1 |

## Reproduce

1. Clone the samples above into `corpus/<name>` (sparse checkouts of `Lib/`, `src/`, `lib/`, `t/`, `packages/`) and extract `configure` and `build-aux/` from the GNU tarballs into `corpus/gnu-configure/<pkg>`.
2. Run `scripts/run.sh` to build `probe/` and write `results/json/`.
3. Run `python3 -I scripts/report.py` to write `results/summary.md` and `results/error-bytes.svg`.
4. Run `scripts/compat.sh 0.27.3 0.25.0 0.24.7` for the core version check.
