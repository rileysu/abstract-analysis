# Can v1 measure Rust files that use the str macro

Throwaway prototype for #24. `tree-sitter-rust` 0.24.2 rejects a macro named after a primitive type, such as `str![...]`. This compares ways to parse those files over 5,000 Rust files in 7 repos.

**Answer:** yes, with a one-line grammar change, in `patches/primitive-macro-names.patch`. All 500 files whose only error is this macro then parse, and no other tree changes.

## Methods

| Method | Macro-only files that still fail | Of 500 files, trees that differ from the reference | Clean files with a changed tree |
| --- | ---: | ---: | ---: |
| Unchanged grammar | 500 | 500 | n/a |
| Changed grammar | 0 | 0 | 0 |
| Plain `str!` to `xtr!`, all files | 0 | 7 | 25 |
| Text rule, all files | 0 | 7 | 21 |
| Text rule, failing files only | 0 | 7 | 0 |
| Text rule, failing files only, then checked | 0 | 0 | 0 |

The reference renames each macro that `syn` finds. Functions, CC, Cognitive Complexity, SLOC and comment lines equal the reference in every method, including the unchanged grammar.

## Files with a parse error

| Repo | Unchanged grammar | Each method | Cause of the rest |
| --- | ---: | ---: | --- |
| cargo | 532 | 48 | 47 hold cargo script frontmatter, 1 has no comma after a `match` arm |
| clap | 13 | 0 | None |
| ruff | 3 | 0 | None |
| bat | 2 | 2 | A missing `)`, and a file of terminal escape codes |

`results/results.md` holds every table, and `results/error-files.tsv` lists each failing file.

## Run

1. Clone the 7 repos into one directory at bat `61398f0`, cargo `09f5d23`, clap `275db34`, ripgrep `3e85c6c`, ruff `00c6fda`, serde `0233d41` and tokio `dd77de2`.
2. Clone `tree-sitter-rust` at `77a3747`, apply the patch and run `tree-sitter generate`. CLI 0.26.7 was used, and `tree-sitter test` passed 151 of 151.
3. From `probe/`, run `PATCHED_GRAMMAR=<patched grammar> cargo run --release -- <clones> ../results`.

A second run gave the same results, except for parse times.
