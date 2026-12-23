# Report a gate rule on a withheld metric as undecided

A parse error can withhold the metric that a gate rule names, so the gate cannot tell whether the rule holds. The rule is then reported as undecided, with the file and line that caused it, and the run exits with code 3 when no other rule failed. CI stops without the output claiming that the code got worse.

A tool error exits with 2 and ranks first, then a failed rule with 1, then an undecided rule with 3. A failed rule ranks above an undecided one because the code that cannot be parsed does not change its result. A user can then allow code 3 in CI without also allowing a failed rule.

## Considered Options

- Pass, as SonarQube and Codecov do by default when a value is missing. Rejected because one file that cannot be parsed would turn the rule off for its language.
- Fail with the same exit code as a failed rule. Rejected because the user could not tell worse code from code that could not be measured.

## Consequences

- One file with a parse error can stop CI until the user excludes the file or removes the rule.
- A ratio that has no value because its denominator is 0 is not withheld, so its rule passes with a note.
- GitHub Actions cannot allow a single exit code, so its users need a line of shell to allow code 3.
