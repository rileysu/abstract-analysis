# Count the decisions an author writes, and a whole match as one

McCabe and NIST define CC as the number of paths through a function, which tells how many tests it needs. We use CC only to find functions that are hard to maintain, so we count the decisions a reader has to follow. An operator that only passes an error or a missing value on adds nothing, such as Rust `?` or JS `?.`. A `match`, `switch` or `case` adds 1 however many arms it has, because it looks up one value in a list and each arm can be read without the others. Guards and branches inside an arm are decisions of their own and still count.

## Considered Options

- Count every path, including `?`, `?.` and `assert`. Rejected because a Rust function with 10 uses of `?` would pass the erosion limit, while the same Python function scores 1 because its exceptions pass on with no syntax.
- Count each arm, as McCabe, NIST and most tools do. Rejected because long lookups then dominate erosion. In 7 Rust repos it raised erosion from 0.458 to 0.600, and two lookup tables held 10% of all mass.
- Count each arm but never flag a function that is only one flat match, as NIST allows. Rejected because a function with several long matches would still be flagged for their length.
- Count JS default values, as ESLint does, since they also run under a condition. Rejected because they belong to the signature, and similar defaults in Python and shell add nothing.

## Consequences

- Our CC is lower than the standard value on code that uses these constructs, and does not say how many tests a function needs.
- Rewriting an `if` chain as a `match` lowers CC, although the paths stay the same.
- Shell code that joins its commands with `&&` has high CC, because each `&&` and `||` counts as in the other languages.
