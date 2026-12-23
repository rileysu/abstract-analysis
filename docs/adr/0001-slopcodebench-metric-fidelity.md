# Adapt SlopCodeBench's metrics rather than reproduce them

SlopCodeBench defines erosion and verbosity, but it counts branches by Radon's Python rules and flags verbosity partly with rules written only for Python. We keep its erosion formula with one set of branch counting rules shared by every language, and replace verbosity with a clone ratio, being clone lines over lines of code. Each metric then has one simple definition in every language we support.

Erosion has one exemption. A function whose only decision is one `match`, `switch` or `case` is never counted as eroded, however high its CC. Such a function is a lookup. Each arm can be read and changed without the others, so a longer list does not make it harder to maintain. NIST allows the same exemption from a CC limit for the same reason. The function's mass still counts in the total. The exemption does not apply once the function has any other decision, such as a guard, an `if` inside an arm or a second `match`, because its arms may then no longer be simple.

## Considered Options

- Match Radon's counting on Python, so that Python erosion compares with the published means. Rejected because Python would then follow different rules from the other languages.
- Reproduce full verbosity for Python and use a clone ratio elsewhere. Rejected because the value would mean something different in Python.
- Write verbosity rules for each language. Rejected because the rules would be new work and still not reproduce the published metric.
- Apply the limit of 10 to lookups as well, as SlopCodeBench does. Rejected because long lookups then dominate erosion. In 7 Rust repos it raised erosion from 0.473 to 0.600, and two lookup tables held 10% of all mass.

## Consequences

- Our values do not compare with the means SlopCodeBench publishes for agent and human code.
- Changing either definition later breaks comparison with values already stored.
- Adding one `if` to a long lookup makes its whole mass count as eroded at once.
- A function with several long matches gets no exemption, so it can count as eroded for their length alone.
