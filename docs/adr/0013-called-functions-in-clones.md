# Match only copies that call the same functions

Clone detection renames variables so that a copy with other names still matches. We keep the names of called functions, methods, macros and shell commands, because two blocks that call different functions do different work and one shared function could not replace both. In shell, the first plain word after any command name is kept too, because it often picks what runs, such as `add` in `git add`.

A function that the compared block defines itself is renamed like a variable, so two recursive functions with different names still match.

## Considered Options

- Rename called functions, as `scb-check` does. Rejected because `a.open(x)` then matches `b.delete(y)`. The copies in 12 to 32% of the groups we measured in Rust, Python and JS/TS called different functions, depending on language and size.
- Keep the first plain word only for a list of shell commands known to have subcommands. Rejected because editing the list would change values although the code did not, and the clone ratio of our shell samples differed by only 0.1 points.
- Never keep the first plain word. Rejected although it is the simplest, because `git add` then matches `git rm`.

## Consequences

- Shell copies that differ only in an unquoted first argument, such as a path, do not match.
- Constructors written as calls count as called functions, such as `new Map()` or Rust `Some(x)`.
- Copies that should share code by taking the called function as a parameter are not found.
