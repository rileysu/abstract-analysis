# Keep syntax knowledge in one module per language

Each grammar names its nodes differently, and every measure needs to find the same things in all of them. One module per language reads each node in its context and returns a construct with its details, such as an arm that is a catch-all. Measures are written once over constructs and never name a grammar's nodes, so a new measure and a new language do not change each other.

Clone detection is the one exception. It compares whole syntax trees, so it walks the full tree and asks the language module which nodes are names, literals or blocks to compare.

## Considered Options

- Let each measure name the nodes it needs in every language, as `rust-code-analysis` does. Rejected because each measure then repeats the same lists of nodes. Its fork `big-code-analysis` traced 55 of 72 reviewed problems to such lists, and moved to one table per language.
- Map each node name to a construct with a plain lookup table. Rejected because `else if`, catch-all arms, docstrings and the names of arrow functions depend on the nodes around them.
- Convert every language to one full common syntax tree, as SonarSource's SLang does. Rejected because measures need only a few constructs, and clone detection needs the detail that a common tree drops.

## Consequences

- A measure that needs a new construct changes every language module.
- A mistake in a language module is wrong in every measure that reads the construct, so the same test cases run in every language.
