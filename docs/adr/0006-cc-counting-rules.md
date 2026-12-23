# Count only the decisions an author writes

McCabe and NIST define CC as the number of paths through a function, which tells how many tests it needs. We use CC only to find functions that are hard to maintain, so we count the decisions a reader has to follow. An operator that only passes an error or a missing value on adds nothing, such as Rust `?` or JS `?.`. Everything else follows McCabe, so a `match`, `switch` or `case` adds one less than its number of outcomes, the same as an equal `if` chain.

## Considered Options

- Count every path, including `?`, `?.` and `assert`. Rejected because a Rust function with 10 uses of `?` would pass the erosion limit, while the same Python function scores 1 because its exceptions pass on with no syntax.
- Count a whole `match` as 1, as `scb-check` does in Rust. Rejected because the same choice would then score lower as a `match` than as an `if` chain, however much its arms do. Long lookups are handled by an exemption in erosion instead.
- Count JS default values, as ESLint does, since they also run under a condition. Rejected because they belong to the signature, and similar defaults in Python and shell add nothing.

## Consequences

- Our CC is lower than the standard value on code that uses `?`, `?.` or `assert`, and does not say how many tests a function needs.
- Shell code that joins its commands with `&&` has high CC, because each `&&` and `||` counts as in the other languages.
