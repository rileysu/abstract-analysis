# Results

## Files with a parse error

| Repo | Files | baseline | grammar | plain-text | rename-all | rename-on-error | rename-checked | `syn` rename |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| bat | 68 | 2 | 2 | 2 | 2 | 2 | 2 | 0 |
| cargo | 1396 | 532 | 48 | 48 | 48 | 48 | 48 | 0 |
| clap | 337 | 13 | 0 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | 105 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ruff | 2062 | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| serde | 208 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | 824 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

## Causes of the errors in the baseline

| Repo | Files with an error | Hold a call by `syn` | Only cause | Call and another cause | Another cause only | `syn` rejects |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| bat | 2 | 0 | 0 | 0 | 2 | 2 |
| cargo | 532 | 484 | 484 | 0 | 48 | 48 |
| clap | 13 | 13 | 13 | 0 | 0 | 0 |
| ripgrep | 0 | 0 | 0 | 0 | 0 | 0 |
| ruff | 3 | 3 | 3 | 0 | 0 | 0 |
| serde | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | 0 | 0 | 0 | 0 | 0 | 0 |

cargo: 484 files with 5518 calls, 4805 functions.

clap: 13 files with 188 calls, 435 functions.

ruff: 3 files with 383 calls, 196 functions.

## Files that differ from the `syn` rename, 500 files

| Method | Functions | CC | Cognitive | SLOC | Comment lines | Tree |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline | 0 | 0 | 0 | 0 | 0 | 500 |
| grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| plain-text | 0 | 0 | 0 | 0 | 0 | 7 |
| rename-all | 0 | 0 | 0 | 0 | 0 | 7 |
| rename-on-error | 0 | 0 | 0 | 0 | 0 | 7 |
| rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |

## Files that differ from `syn` and rustc's lexer, among files with a call (cognitive and tree not compared), 500 files

| Method | Functions | CC | Cognitive | SLOC | Comment lines | Tree |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline | 0 | 0 | 0 | 0 | 0 | 0 |
| grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| plain-text | 0 | 0 | 0 | 0 | 0 | 0 |
| rename-all | 0 | 0 | 0 | 0 | 0 | 0 |
| rename-on-error | 0 | 0 | 0 | 0 | 0 | 0 |
| rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |

## Files that differ from `syn` and rustc's lexer, among files with no call and no error (cognitive and tree not compared), 4448 files

| Method | Functions | CC | Cognitive | SLOC | Comment lines | Tree |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline | 0 | 0 | 0 | 0 | 0 | 0 |
| grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| plain-text | 0 | 0 | 0 | 0 | 0 | 0 |
| rename-all | 0 | 0 | 0 | 0 | 0 | 0 |
| rename-on-error | 0 | 0 | 0 | 0 | 0 | 0 |
| rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |

## Clean files whose tree changes in the kind of a name only

| Repo | Clean files | grammar | plain-text | rename-all | rename-on-error | rename-checked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| bat | 66 | 0 | 0 | 0 | 0 | 0 |
| cargo | 864 | 0 | 6 | 6 | 0 | 0 |
| clap | 324 | 0 | 19 | 15 | 0 | 0 |
| ripgrep | 105 | 0 | 0 | 0 | 0 | 0 |
| ruff | 2059 | 0 | 0 | 0 | 0 | 0 |
| serde | 208 | 0 | 0 | 0 | 0 | 0 |
| tokio | 824 | 0 | 0 | 0 | 0 | 0 |

## Clean files whose tree changes in any other way

| Repo | Clean files | grammar | plain-text | rename-all | rename-on-error | rename-checked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| bat | 66 | 0 | 0 | 0 | 0 | 0 |
| cargo | 864 | 0 | 0 | 0 | 0 | 0 |
| clap | 324 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | 105 | 0 | 0 | 0 | 0 | 0 |
| ruff | 2059 | 0 | 0 | 0 | 0 | 0 |
| serde | 208 | 0 | 0 | 0 | 0 | 0 |
| tokio | 824 | 0 | 0 | 0 | 0 | 0 |

## What each text match lies in, 7 repos

| Match | Macro name | Macro argument | Literal | Comment | Longer identifier | Other |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `str!` as plain text | 6163 | 320 | 0 | 0 | 440 | 0 |
| text rule | 6089 | 182 | 0 | 0 | 12 | 0 |

## Files that withhold each metric

| Repo | Method | SLOC | comment ratio | erosion | clone ratio | cognitive share | long function share |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| bat | baseline | 0 | 0 | 2 | 2 | 2 | 1 |
| bat | grammar | 0 | 0 | 2 | 2 | 2 | 1 |
| bat | plain-text | 0 | 0 | 2 | 2 | 2 | 1 |
| bat | rename-all | 0 | 0 | 2 | 2 | 2 | 1 |
| bat | rename-on-error | 0 | 0 | 2 | 2 | 2 | 1 |
| bat | rename-checked | 0 | 0 | 2 | 2 | 2 | 1 |
| cargo | baseline | 4 | 4 | 532 | 532 | 532 | 47 |
| cargo | grammar | 4 | 4 | 48 | 48 | 48 | 47 |
| cargo | plain-text | 4 | 4 | 48 | 48 | 48 | 47 |
| cargo | rename-all | 4 | 4 | 48 | 48 | 48 | 47 |
| cargo | rename-on-error | 4 | 4 | 48 | 48 | 48 | 47 |
| cargo | rename-checked | 4 | 4 | 48 | 48 | 48 | 47 |
| clap | baseline | 0 | 0 | 13 | 13 | 13 | 0 |
| clap | grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| clap | plain-text | 0 | 0 | 0 | 0 | 0 | 0 |
| clap | rename-all | 0 | 0 | 0 | 0 | 0 | 0 |
| clap | rename-on-error | 0 | 0 | 0 | 0 | 0 | 0 |
| clap | rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | baseline | 0 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | plain-text | 0 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | rename-all | 0 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | rename-on-error | 0 | 0 | 0 | 0 | 0 | 0 |
| ripgrep | rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |
| ruff | baseline | 0 | 0 | 3 | 3 | 3 | 0 |
| ruff | grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| ruff | plain-text | 0 | 0 | 0 | 0 | 0 | 0 |
| ruff | rename-all | 0 | 0 | 0 | 0 | 0 | 0 |
| ruff | rename-on-error | 0 | 0 | 0 | 0 | 0 | 0 |
| ruff | rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |
| serde | baseline | 0 | 0 | 0 | 0 | 0 | 0 |
| serde | grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| serde | plain-text | 0 | 0 | 0 | 0 | 0 | 0 |
| serde | rename-all | 0 | 0 | 0 | 0 | 0 | 0 |
| serde | rename-on-error | 0 | 0 | 0 | 0 | 0 | 0 |
| serde | rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | baseline | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | grammar | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | plain-text | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | rename-all | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | rename-on-error | 0 | 0 | 0 | 0 | 0 | 0 |
| tokio | rename-checked | 0 | 0 | 0 | 0 | 0 | 0 |

## Metric values, whether withheld or not

| Repo | Method | Functions | SLOC | Comment ratio | Erosion | Cognitive share | Long function share |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| bat | baseline | 1104 | 19572 | 0.07899 | 0.43983 | 0.13119 | 0.18277 |
| bat | grammar | 1104 | 19572 | 0.07899 | 0.43983 | 0.13119 | 0.18277 |
| bat | plain-text | 1104 | 19572 | 0.07899 | 0.43983 | 0.13119 | 0.18277 |
| bat | rename-all | 1104 | 19572 | 0.07899 | 0.43983 | 0.13119 | 0.18277 |
| bat | rename-on-error | 1104 | 19572 | 0.07899 | 0.43983 | 0.13119 | 0.18277 |
| bat | rename-checked | 1104 | 19572 | 0.07899 | 0.43983 | 0.13119 | 0.18277 |
| cargo | baseline | 10241 | 303834 | 0.08649 | 0.35864 | 0.08266 | 0.36751 |
| cargo | grammar | 10241 | 303834 | 0.08649 | 0.35864 | 0.08266 | 0.36751 |
| cargo | plain-text | 10241 | 303834 | 0.08649 | 0.35864 | 0.08266 | 0.36751 |
| cargo | rename-all | 10241 | 303834 | 0.08649 | 0.35864 | 0.08266 | 0.36751 |
| cargo | rename-on-error | 10241 | 303834 | 0.08649 | 0.35864 | 0.08266 | 0.36751 |
| cargo | rename-checked | 10241 | 303834 | 0.08649 | 0.35864 | 0.08266 | 0.36751 |
| clap | baseline | 3601 | 62376 | 0.24032 | 0.37903 | 0.09655 | 0.17948 |
| clap | grammar | 3601 | 62376 | 0.24032 | 0.37903 | 0.09655 | 0.17948 |
| clap | plain-text | 3601 | 62376 | 0.24032 | 0.37903 | 0.09655 | 0.17948 |
| clap | rename-all | 3601 | 62376 | 0.24032 | 0.37903 | 0.09655 | 0.17948 |
| clap | rename-on-error | 3601 | 62376 | 0.24032 | 0.37903 | 0.09655 | 0.17948 |
| clap | rename-checked | 3601 | 62376 | 0.24032 | 0.37903 | 0.09655 | 0.17948 |
| ripgrep | baseline | 3020 | 42494 | 0.25218 | 0.26376 | 0.07500 | 0.09043 |
| ripgrep | grammar | 3020 | 42494 | 0.25218 | 0.26376 | 0.07500 | 0.09043 |
| ripgrep | plain-text | 3020 | 42494 | 0.25218 | 0.26376 | 0.07500 | 0.09043 |
| ripgrep | rename-all | 3020 | 42494 | 0.25218 | 0.26376 | 0.07500 | 0.09043 |
| ripgrep | rename-on-error | 3020 | 42494 | 0.25218 | 0.26376 | 0.07500 | 0.09043 |
| ripgrep | rename-checked | 3020 | 42494 | 0.25218 | 0.26376 | 0.07500 | 0.09043 |
| ruff | baseline | 30392 | 676551 | 0.19211 | 0.50728 | 0.19324 | 0.31640 |
| ruff | grammar | 30392 | 676551 | 0.19211 | 0.50728 | 0.19324 | 0.31640 |
| ruff | plain-text | 30392 | 676551 | 0.19211 | 0.50728 | 0.19324 | 0.31640 |
| ruff | rename-all | 30392 | 676551 | 0.19211 | 0.50728 | 0.19324 | 0.31640 |
| ruff | rename-on-error | 30392 | 676551 | 0.19211 | 0.50728 | 0.19324 | 0.31640 |
| ruff | rename-checked | 30392 | 676551 | 0.19211 | 0.50728 | 0.19324 | 0.31640 |
| serde | baseline | 1750 | 33240 | 0.15499 | 0.30770 | 0.06416 | 0.27410 |
| serde | grammar | 1750 | 33240 | 0.15499 | 0.30770 | 0.06416 | 0.27410 |
| serde | plain-text | 1750 | 33240 | 0.15499 | 0.30770 | 0.06416 | 0.27410 |
| serde | rename-all | 1750 | 33240 | 0.15499 | 0.30770 | 0.06416 | 0.27410 |
| serde | rename-on-error | 1750 | 33240 | 0.15499 | 0.30770 | 0.06416 | 0.27410 |
| serde | rename-checked | 1750 | 33240 | 0.15499 | 0.30770 | 0.06416 | 0.27410 |
| tokio | baseline | 8125 | 112426 | 0.54383 | 0.09539 | 0.03568 | 0.04499 |
| tokio | grammar | 8125 | 112426 | 0.54383 | 0.09539 | 0.03568 | 0.04499 |
| tokio | plain-text | 8125 | 112426 | 0.54383 | 0.09539 | 0.03568 | 0.04499 |
| tokio | rename-all | 8125 | 112426 | 0.54383 | 0.09539 | 0.03568 | 0.04499 |
| tokio | rename-on-error | 8125 | 112426 | 0.54383 | 0.09539 | 0.03568 | 0.04499 |
| tokio | rename-checked | 8125 | 112426 | 0.54383 | 0.09539 | 0.03568 | 0.04499 |

Check against #17, over clean files: 52791 functions, 1589 eroded, erosion 0.473.

## Snippets

A snippet passes when its tree equals the tree of the snippet renamed by `syn`, with no error.

| Case | Snippets | baseline | grammar | plain-text | rename-all | rename-on-error | rename-checked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 17 names, 3 delimiters, expression | 51 | 0 | 51 | 3 | 51 | 51 | 51 |
| 17 names, 3 delimiters, statement | 51 | 0 | 51 | 3 | 51 | 51 | 51 |
| 17 names, 3 delimiters, item | 34 | 0 | 34 | 2 | 34 | 34 | 34 |
| 17 names, 3 delimiters, pattern | 51 | 0 | 51 | 3 | 51 | 51 | 51 |
| 17 names, 3 delimiters, type | 51 | 0 | 51 | 3 | 51 | 51 | 51 |
| 17 names, 3 delimiters, impl member | 34 | 0 | 34 | 2 | 34 | 34 | 34 |
| call in a string | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
| call in a raw string | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
| call in a comment | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
| call in a macro argument | 1 | 0 | 1 | 0 | 0 | 0 | 1 |
| longer identifier | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
| path | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
| not equal | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
| raw identifier | 1 | 0 | 1 | 1 | 1 | 1 | 1 |
| line break | 1 | 0 | 1 | 0 | 1 | 1 | 1 |
| comment before the bang | 1 | 0 | 1 | 0 | 0 | 0 | 0 |

## Time to parse 54.9 MB, one thread, best of 5

| Method | ms |
| --- | ---: |
| baseline | 2016 |
| grammar | 1806 |
| plain-text | 1830 |
| rename-all | 1877 |
| rename-on-error | 2209 |
| rename-checked | 2284 |
