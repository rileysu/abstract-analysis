# Report each metric per language and combined

A repo often holds several languages. Each metric reports one value per language, and one combined value that applies the same formula to all the code together. The per-language values show where a change came from, and the combined value gives one number for the repo, as established tools do. Values in different languages can be compared only roughly, because a shared definition does not make typical values the same, so any output that sets languages side by side or combines them carries a warning.

## Considered Options

- Report only per-language values. Rejected because every tool and model we surveyed that covers several languages forms a combined value.
- Report only a combined value. Rejected because it hides which language changed, and one file that cannot be parsed would withhold the only value.
- Combine by averaging the language values, weighted by SLOC. Rejected because the combined value would then follow a different formula from the metric.

## Consequences

- The combined value can move when the mix of languages changes and the code in each language does not.
- A CI gate never compares one language with another.
