# Withhold a metric that a parse error could change

The parser returns a tree even for code it cannot fully parse, so a metric read from that tree can be wrong with no sign of it. We show a metric only when the parse error cannot change its value, and otherwise withhold it and give the user the reason. Each measure names the type of input it reads, such as the lines of a file or the constructs in a function. Shared code builds that input only when no parse error could affect it, so a measure never sees code that was not checked. A withheld measure withholds every metric that needs it, so one error can withhold a repo's clone ratio and leave its SLOC.

Known exceptions are parse errors that we measured and found to change no value, and they withhold nothing. They are on by default, and a setting in the config turns them off. The only one is a Rust macro named after a primitive type, such as `str![...]`, which the official grammar rejects. Without it, common Rust repos such as clap and ruff would lose metrics that are correct.

## Considered Options

- Show values computed from the broken tree with a warning. Rejected because a file that fails as a whole can read as having no functions.
- Drop every file that contains an error. Rejected because it also removes values the error does not affect.
- Show a repo value over the files that could be measured, labelled with its coverage. Rejected because the set of files can change between revisions, so the value could move when the code did not.
- Formerly each measure stated which errors affect it, changed because that rule can disagree with what the measure reads, and nothing would show it.
- Let each measure return either a value or the errors that stopped it. Rejected because a measure that forgets to check returns a wrong value.
- Make every known gap in a grammar an exception, including Rust frontmatter and shell scripts that fail as a whole. Rejected because those files can read as having no functions.

## Consequences

- One file can withhold the erosion or clone ratio of its language and of the whole repo until the user excludes that file. The values of other languages stay.
- Every type of input has one rule for which errors affect it, and a measure that uses an existing type needs no rule of its own.
- A wrong rule still lets a wrong value through, so each type of input needs tests on broken code.
- A grammar update can change what an exception does to the tree, so each exception needs a test that its values stay correct.
- A wrong tree with no error node gives no signal, so its values are still shown.
