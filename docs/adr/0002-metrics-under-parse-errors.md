# Withhold a metric that a parse error could change

The parser returns a tree even for code it cannot fully parse, so a metric read from that tree can be wrong with no sign of it. We show a metric only when the parse error cannot change its value, and otherwise withhold it and give the user the reason. Each measure decides this from where the error is, and a withheld measure withholds every metric that needs it, so one error can withhold a repo's clone ratio and leave its SLOC.

## Considered Options

- Show values computed from the broken tree with a warning. Rejected because a file that fails as a whole can read as having no functions.
- Drop every file that contains an error. Rejected because it also removes values the error does not affect.
- Show a repo value over the files that could be measured, labelled with its coverage. Rejected because the set of files can change between revisions, so the value could move when the code did not.

## Consequences

- One file can withhold the erosion or clone ratio of its language and of the whole repo until the user excludes that file. The values of other languages stay.
- Every measure must state which errors affect it.
- A wrong tree with no error node gives no signal, so its values are still shown.
