# Withhold a metric that a parse error could change

The parser returns a tree even for code it cannot fully parse, so a metric read from that tree can be wrong with no sign of it. One parse error in any analysed file of a language therefore withholds every metric of that language and the combined value, and the user gets the file and line of each error. Measures read a language's code only through a type that cannot be built while such an error exists, so no measure can see code that was not checked.

Every metric is withheld because an error can affect all of them. Erosion, Cognitive Complexity share and long function share divide by a sum over all functions, and an error can hide a function or change its length or complexity. A clone can sit in any file. SLOC and comment ratio change when an error hides where a string, comment or docstring ends.

Known exceptions are parse errors that we measured and found to change no value, and they withhold nothing. They are on by default, and a setting in the config turns them off. Each one is matched by the error's text and the tokens beside it.

- A Rust macro named after a primitive type, such as `str![...]`, whose brackets hold only string literals or nothing. Other content is parsed as code and can change CC, so it is an ordinary error. The brackets are `str![]` or `str!()`. A `str!{}` with braces is an ordinary error, since the grammar can read the braces as a block.
- The word `lazy` before a Python `import` or `from`, which is new in Python 3.15.

Without them, repos such as clap, ruff and CPython would lose metrics that are correct.

## Considered Options

- Show values computed from the broken tree with a warning. Rejected because a file that fails as a whole can read as having no functions. In files broken by one token, CC was wrong in 6 to 10% of Rust, Python and JS/TS files and in 42% of shell files.
- Drop every file that contains an error. Rejected because the set of files can change between revisions, so the value could move when the code did not.
- Show a repo value over the files that could be measured, labelled with its coverage. Rejected for the same reason.
- Formerly each type of input, such as the lines of a file or the constructs in a function, had its own rule for which errors affect it, so an error could leave SLOC shown. Changed because the separate rules helped in few cases. Of 16 languages with parse errors across 15 repos, a rule for lines kept SLOC and comment ratio in 6, and a rule for functions kept long function share in 1. The files with errors must be excluded anyway to get the other metrics back.
- Let each measure return either a value or the errors that stopped it. Rejected because a measure that forgets to check returns a wrong value.
- Make every known gap in a grammar an exception, including Rust frontmatter and shell scripts that fail as a whole. Rejected because those files can read as having no functions.

## Consequences

- One file can withhold every metric of its language and every combined value until the user excludes that file. The values of other languages stay.
- Shell loses the most, because its grammar fails on the most code. Excluding `nvm.sh` leaves 12% of nvm's shell code to measure.
- A grammar update can change what an exception does to the tree, so each exception needs a test that its values stay correct.
- A wrong tree with no error gives no signal, so its values are still shown.
