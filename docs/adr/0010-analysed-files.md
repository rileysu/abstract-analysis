# Analyse every file that `.gitignore` does not exclude

A repo can hold vendored and generated code that its authors did not write, and that code can dominate a metric such as clone ratio. We analyse every file in a supported language that `.gitignore` does not exclude, and the user excludes the rest with globs in the config. The set of analysed files then follows only from rules the user can see.

## Considered Options

- Skip known vendored and generated files as well, such as `node_modules`, `vendor/`, `*.min.js` and files marked `@generated`. Rejected because values would change whenever we edit that list, although the code did not.
- Analyse only files that git tracks. Rejected because new files would be left out until they are added to git, and a directory outside a git repo could not be measured.

## Consequences

- Vendored and generated code that is committed counts toward every metric until the user excludes it.
- Changing this set later breaks comparison with values already stored.
- An untracked file that `.gitignore` does not name counts in the current code but never in the base, so a stray file can fail a gate rule on a developer's machine and not in CI.
