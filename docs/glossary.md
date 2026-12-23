# abstract-analysis

abstract-analysis computes metrics for a repo of Rust, Python, JS/TS or shell code. It exists to track how code wears down over revisions, gate CI on metric values and compare repos.

## Language

**Abstract metric**:
A number computed from source code alone, whose definition does not depend on any particular language.

**Section**:
A function, file or repo that a metric analyses to produce one value.
_Avoid_: module, scope, unit
