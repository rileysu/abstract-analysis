# Match only copies that call the same functions

Clone detection renames variables so that a copy with other names still matches. We keep the names of called functions, methods, macros and shell commands, because two blocks that call different functions do different work and one shared function could not replace both. In shell, the first plain word after any command name is kept too, because it often picks what runs, such as `add` in `git add`.

A function that the compared block defines itself is renamed like a variable, so two recursive functions with different names still match.

A Python f-string or JS/TS template string is one literal value, so a function called inside it is not compared. Shell keeps the commands and variables inside a string, because most shell arguments are strings that hold them.

## Considered Options

- Rename called functions, as `scb-check` does. Rejected because `a.open(x)` then matches `b.delete(y)`. The copies in 12 to 32% of the groups we measured in Rust, Python and JS/TS called different functions, depending on language and size.
- Keep the first plain word only for a list of shell commands known to have subcommands. Rejected because editing the list would change values although the code did not, and the clone ratio of our shell samples differed by only 0.1 points.
- Never keep the first plain word. Rejected although it is the simplest, because `git add` then matches `git rm`.
- Compare the code inside Python and JS/TS strings too. Rejected because it needs a rule beyond the list of literals and changed only 98 of 4,291 clone groups in 8 repos. In 4 of the 5 we read, it missed a real copy, such as one message translated with its values in another order.

## Consequences

- Shell copies that differ only in an unquoted first argument, such as a path, do not match.
- Constructors written as calls count as called functions, such as `new Map()` or Rust `Some(x)`.
- Copies that should share code by taking the called function as a parameter are not found.
- Python and JS/TS blocks that differ only in a function called inside a string match, such as `f"{save(x)}"` and `f"{delete(x)}"`.
