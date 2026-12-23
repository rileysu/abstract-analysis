# abstract-analysis

abstract-analysis computes metrics for a repo of Rust, Python, JS/TS or shell code. It exists to track how code wears down over revisions, gate CI on metric values and compare repos.

## Language

**Measure**:
A number computed for one section, from which metrics are built.

**Metric**:
A number reported to the user for a repo or one language in it, computed from measures and shown with what explains it.

**Abstract metric**:
A metric computed from source code alone, whose definition does not depend on any particular language.

**Section**:
A function or file that a measure analyses to produce one value.
_Avoid_: module, scope, unit
