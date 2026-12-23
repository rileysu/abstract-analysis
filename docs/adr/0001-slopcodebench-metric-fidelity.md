# Adapt SlopCodeBench's metrics rather than reproduce them

SlopCodeBench defines erosion and verbosity, but it counts branches by Radon's Python rules and flags verbosity partly with rules written only for Python. We keep its erosion formula with one set of branch counting rules shared by every language, and replace verbosity with a clone ratio, being clone lines over lines of code. Each metric then has one simple definition in every language we support.

## Considered Options

- Match Radon's counting on Python, so that Python erosion compares with the published means. Rejected because Python would then follow different rules from the other languages.
- Reproduce full verbosity for Python and use a clone ratio elsewhere. Rejected because the value would mean something different in Python.
- Write verbosity rules for each language. Rejected because the rules would be new work and still not reproduce the published metric.

## Consequences

- Our values do not compare with the means SlopCodeBench publishes for agent and human code.
- Changing either definition later breaks comparison with values already stored.
