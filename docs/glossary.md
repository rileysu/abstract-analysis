# abstract-analysis

abstract-analysis computes metrics for a repo of Rust, Python, JS/TS or shell code. It exists to track how code wears down over revisions, gate CI on metric values and compare repos.

## Language

**Measure**:
A number computed for one section, from which metrics are built.

**Metric**:
A number reported to the user for a repo or one language in it, computed from measures and shown with what explains it.

**Abstract metric**:
A metric computed from source code alone, whose definition does not depend on any particular language.

**Gate**:
The check that decides whether a repo passes, by applying gate rules to its metrics.

**Gate rule**:
A condition on one metric, for one language or for all the code combined.
_Avoid_: rule, which can also mean a counting rule for CC

**Base**:
The commit whose code the current code is compared with to see whether a metric rose.
_Avoid_: baseline, base branch

**Construct**:
A kind of syntax with the same meaning in every language, such as a condition, loop or arm, which measures count in place of a grammar's own nodes.

**Evidence**:
One or more places in the code, with the figures that matter there, that a metric gives to explain its value.

**Section**:
A function or file that a measure analyses to produce one value.
_Avoid_: module, scope, unit

**Function**:
A named function, or an unnamed one with no named function around it, together with the unnamed functions inside it that belong to no other function.

**Source line**:
A line holding any code, including a line of only punctuation. SLOC is the number of source lines.

**Comment line**:
A line holding any part of a comment, docstring or doc comment. A line can be both a source line and a comment line.

**Clone**:
A block of code with the same syntax as another block and calling the same functions, where only names of other things and literal values may differ.
_Avoid_: duplicate, copy
