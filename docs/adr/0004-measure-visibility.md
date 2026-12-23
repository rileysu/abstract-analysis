# Show users metrics and keep measures internal

Metrics are built from measures, such as erosion from the CC and SLOC of each function. The CLI and the library's public API give users only metrics, and each metric's definition says which measures it shows to explain its value. Each metric then controls how it is explained, and a measure can change without breaking users.

## Considered Options

- Expose measures beside metrics, so that a user can read the CC of any function directly. Rejected because users would then depend on values that exist only to build metrics.

## Consequences

- A gate on a single function, such as its highest allowed CC, needs a metric that reports it.
- A new metric must define how it explains its value.
