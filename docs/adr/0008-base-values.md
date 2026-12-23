# Measure the base in the same run as the current code

A gate rule can fail when a metric got worse, so the gate needs the metric's value at an earlier commit. The tool checks out the commit where the current branch split from the base branch, and measures it in the same run as the current code. One version of the tool then measures both with the same config and exclusions, so a changed metric definition or setting cannot look like worse code.

## Considered Options

- Commit a file of base values to the repo, as Betterer does. Rejected because two branches that change a value conflict in the file, and neither side is the value of the merged code. The stored values also stop being comparable when a metric's definition changes.
- Compare with the newest commit on the base branch. Rejected because a branch that changed nothing fails when the base branch has improved since the split.

## Consequences

- The tool uses git to find and check out one commit, but no metric is computed from git history.
- CI must fetch enough history to reach the commit where the branch split off, and otherwise the run ends with a tool error.
- A run on the base branch itself compares with the commit before the current one.
- A run that needs a base measures the repo twice.
