# Compare only blocks of at least 4 SLOC as clones

Clone detection needs a minimum size, because very short blocks match each other without being worth sharing. The minimum is 4 SLOC in every language, using the same source lines as every other metric. At 3 SLOC, Rust and JS/TS mostly match blocks that hold one short statement, such as an early return or a getter. In 4 Rust and 4 JS/TS repos, 44% and 42% of the groups found at 3 SLOC were gone at 4, against 19% in 4 Python repos and 15% in shell.

## Considered Options

- 3 lines without counting lines of only punctuation, as `scb-check` does. Rejected because it needs a second definition of a line.
- 6 SLOC, the size SIG uses for identical code. Rejected because it also drops copies worth sharing, such as a 5 line `match` that maps the same errors.
- 2 statements in the body, as a later version of `scb-check` does. Rejected because it never compares a shell pipeline, which has no body, and skips a shell function whose body is one `&&` chain.

## Consequences

- An `if` with 2 one-line statements can be a clone in Rust and not in Python, because the closing brace is a source line.
- The size depends on how code is laid out, so a copy written on one line does not match the same code on 4 lines.
- Changing the minimum later breaks comparison with values already stored, so users cannot configure it.
