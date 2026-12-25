# Analyse every file that `.gitignore` does not exclude

A repo can hold vendored and generated code that its authors did not write, and that code can dominate a metric such as clone ratio. We analyse every file in a supported language that `.gitignore` does not exclude, and the user excludes the rest with globs in the config. The set of analysed files then follows only from rules the user can see. When `PATH` is inside a git repo, the `.gitignore` files above it apply too, up to the root of the repo, so measuring a subdirectory leaves out what git ignores there.

A file's language comes from its extension, or from its `#!` line when it has no extension. Every entry below is also in GitHub Linguist 9.8.2, the list GitHub uses to detect languages.

| Language | Extensions | `#!` programs |
| --- | --- | --- |
| Rust | `rs` | None |
| Python | `py`, `pyi`, `pyw` | `python`, with any version |
| JS/TS | `js`, `jsx`, `mjs`, `cjs`, `ts`, `tsx`, `mts`, `cts` | `node`, `deno`, `bun` |
| Shell | `sh`, `bash` | `sh`, `bash`, `dash` |

## Considered Options

- Skip known vendored and generated files as well, such as `node_modules`, `vendor/`, `*.min.js` and files marked `@generated`. Rejected because values would change whenever we edit that list, although the code did not.
- Analyse only files that git tracks. Rejected because new files would be left out until they are added to git, and a directory outside a git repo could not be measured.
- Use every entry Linguist lists, which adds `zsh`, `ksh` and `bats` to shell. Rejected because the bash grammar does not target them, and one parse error withholds every metric of shell.
- Leave out type stubs, being `pyi` and `d.ts` files. Rejected because they are source files that authors write and maintain.

## Consequences

- Vendored and generated code that is committed counts toward every metric until the user excludes it.
- Each function in a Python stub counts as a short function with CC 1, which lowers erosion and the two function shares slightly.
- Changing this set later breaks comparison with values already stored.
- An untracked file that `.gitignore` does not name counts in the current code but never in the base, so a stray file can fail a gate rule on a developer's machine and not in CI.
