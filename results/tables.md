Written by scripts/report.py.

## Pairs classified correctly

| Variant | exact (9) | renamed (11) | literal (14) | command (20) | restyled (7) | All (61) | Wrong |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V1-port | 6 | 9 | 11 | 4 | 2 | 32 | e7 e8 e9 r10 r11 l8 l11 l14 c1 c2 c3 c4 c5 c6 c7 c8 c9 c11 c14 c15 c17 c18 c19 c20 s1 s3 s4 s5 s6 |
| V2-commands | 6 | 9 | 11 | 8 | 2 | 36 | e7 e8 e9 r10 r11 l8 l11 l14 c3 c4 c5 c6 c7 c8 c9 c11 c15 c18 c19 c20 s1 s3 s4 s5 s6 |
| V3-options | 6 | 10 | 12 | 13 | 1 | 42 | e7 e8 e9 r10 l11 l14 c4 c5 c6 c7 c8 c18 c19 s1 s2 s3 s4 s5 s6 |
| V4-first-word | 6 | 9 | 10 | 18 | 6 | 49 | e7 e8 e9 r4 r10 l3 l4 l11 l14 c18 c19 s6 |
| V5-subcommand-list | 6 | 10 | 12 | 17 | 6 | 51 | e7 e8 e9 r10 l11 l14 c7 c18 c19 s6 |
| V6-words | 6 | 10 | 4 | 18 | 1 | 39 | e7 e8 e9 r10 l3 l4 l7 l8 l9 l10 l11 l12 l13 l14 c18 c19 s1 s2 s3 s4 s5 s6 |
| V7-variables-only | 6 | 10 | 0 | 20 | 0 | 36 | e7 e8 e9 r10 l1 l2 l3 l4 l5 l6 l7 l8 l9 l10 l11 l12 l13 l14 s1 s2 s3 s4 s5 s6 s7 |
| V8-list-wide | 9 | 11 | 13 | 17 | 6 | 56 | l11 c7 c18 c19 s6 |

## Samples

| Sample | Files | Excluded | SLOC kept | SLOC of all files | SLOC inside a narrow candidate | inside a wide candidate | inside a multi-line string |
| --- | --- | --- | --- | --- | --- | --- | --- |
| git-t | 1232 | 3 | 266384 | 270305 | 13.6% | 13.7% | 84.8% |
| gnu-build-aux | 78 | 0 | 38876 | 38876 | 90.5% | 91.1% | 4.5% |
| gnu-configure | 6 | 6 | 0 | 234819 | none | none | none |
| bash-completion | 541 | 48 | 21005 | 27873 | 97.0% | 97.0% | 7.3% |
| oh-my-bash | 235 | 13 | 17645 | 23194 | 88.4% | 88.4% | 6.1% |

## Clone ratio / clone groups, at least 3 SLOC (0.1.3 and the released 0.2.0)

| Variant | git-t | gnu-build-aux | bash-completion | oh-my-bash | All, each sample matched on its own |
| --- | --- | --- | --- | --- | --- |
| V1-port | 3.3% / 315 | 89.0% / 440 | 20.5% / 164 | 31.4% / 280 | 15.4% / 1199 |
| V2-commands | 3.0% / 302 | 89.0% / 443 | 17.7% / 170 | 27.5% / 287 | 14.9% / 1202 |
| V3-options | 1.9% / 226 | 89.0% / 458 | 15.7% / 154 | 23.7% / 259 | 13.7% / 1097 |
| V4-first-word | 1.9% / 228 | 88.9% / 455 | 15.6% / 153 | 23.7% / 256 | 13.7% / 1092 |
| V5-subcommand-list | 2.0% / 232 | 89.0% / 456 | 16.0% / 158 | 24.0% / 260 | 13.8% / 1106 |
| V6-words | 1.4% / 188 | 87.8% / 471 | 12.5% / 120 | 21.1% / 220 | 12.9% / 999 |
| V7-variables-only | 0.5% / 103 | 87.5% / 484 | 7.3% / 75 | 12.4% / 168 | 11.4% / 830 |
| V8-list-wide | 2.1% / 253 | 89.1% / 492 | 16.1% / 164 | 24.0% / 262 | 13.9% / 1171 |

## Clone ratio / clone groups, at least 2 body statements (scb-check a861822)

| Variant | git-t | gnu-build-aux | bash-completion | oh-my-bash | All, each sample matched on its own |
| --- | --- | --- | --- | --- | --- |
| V1-port | 1.3% / 102 | 85.6% / 290 | 13.7% / 96 | 22.0% / 143 | 12.7% / 631 |
| V2-commands | 1.3% / 96 | 85.6% / 291 | 11.6% / 90 | 19.3% / 140 | 12.4% / 617 |
| V3-options | 0.8% / 73 | 85.6% / 297 | 11.0% / 83 | 17.1% / 124 | 11.8% / 577 |
| V4-first-word | 0.8% / 82 | 85.6% / 296 | 10.9% / 81 | 17.0% / 121 | 11.8% / 580 |
| V5-subcommand-list | 0.8% / 77 | 85.6% / 296 | 11.2% / 85 | 17.2% / 124 | 11.9% / 582 |
| V6-words | 0.6% / 67 | 84.4% / 306 | 8.9% / 63 | 15.5% / 108 | 11.4% / 544 |
| V7-variables-only | 0.2% / 36 | 84.1% / 315 | 5.5% / 40 | 7.4% / 70 | 10.4% / 461 |
| V8-list-wide | 0.8% / 84 | 85.8% / 316 | 11.2% / 85 | 17.2% / 124 | 11.9% / 609 |

## Clone ratio / clone groups, at least 2 body statements, where each command joined by && or || counts

| Variant | git-t | gnu-build-aux | bash-completion | oh-my-bash | All, each sample matched on its own |
| --- | --- | --- | --- | --- | --- |
| V1-port | 1.8% / 190 | 85.7% / 296 | 13.9% / 100 | 22.2% / 148 | 13.1% / 734 |
| V2-commands | 1.7% / 162 | 85.7% / 297 | 11.8% / 94 | 19.4% / 143 | 12.7% / 696 |
| V3-options | 1.1% / 121 | 85.6% / 303 | 11.2% / 86 | 17.2% / 127 | 12.1% / 637 |
| V4-first-word | 1.0% / 128 | 85.7% / 302 | 11.1% / 84 | 17.1% / 124 | 12.0% / 638 |
| V5-subcommand-list | 1.1% / 125 | 85.7% / 302 | 11.3% / 88 | 17.3% / 127 | 12.1% / 642 |
| V6-words | 0.8% / 105 | 84.5% / 312 | 9.0% / 65 | 15.7% / 111 | 11.5% / 593 |
| V7-variables-only | 0.3% / 65 | 84.2% / 321 | 5.5% / 42 | 7.5% / 73 | 10.5% / 501 |
| V8-list-wide | 1.2% / 146 | 85.9% / 340 | 11.4% / 91 | 17.3% / 127 | 12.2% / 704 |

## False matches in the sample

| Variant | Groups in pool | False | 95% interval | False among groups whose texts differ | Without build-aux | At 3 SLOC | At 2 statements | By rule |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| V1-port | 1203 | 33/100 | 24.6 to 42.7% | 33/54 | 31/62 | 33/100 | 17/53 | a:13 b:5 c:9 d:6 |
| V2-commands | 1206 | 23/100 | 15.8 to 32.2% | 23/52 | 21/64 | 23/100 | 11/48 | a:1 b:6 c:9 d:6 e:1 |
| V3-options | 1101 | 10/100 | 5.5 to 17.4% | 10/46 | 10/62 | 10/100 | 2/44 | b:6 d:4 |
| V4-first-word | 1096 | 4/100 | 1.6 to 9.8% | 4/46 | 4/60 | 4/100 | 0/47 | b:1 d:3 |
| V5-subcommand-list | 1110 | 7/100 | 3.4 to 13.7% | 7/47 | 7/61 | 7/100 | 1/45 | b:3 d:4 |
| V6-words | 1003 | 2/100 | 0.6 to 7.0% | 2/36 | 2/55 | 2/100 | 0/47 | d:2 |
| V7-variables-only | 832 | 0/100 | 0.0 to 3.7% | 0/15 | 0/41 | 0/100 | 0/52 |  |
| V8-list-wide | 1188 | 7/100 | 3.4 to 13.7% | 7/48 | 7/62 | 7/98 | 1/45 | b:3 d:4 |
