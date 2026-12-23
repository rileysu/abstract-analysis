"""Write results/tables.md and results/variants.svg from the raw results.

Usage: python3 -I scripts/report.py results
"""
import json, math, sys
from pathlib import Path

R = Path(sys.argv[1])
pairs, corpus, sample, labels = (json.loads((R / f"{n}.json").read_text()) for n in ("pairs", "corpus", "sample", "labels"))
V = list(sample["variants"])
CLASSES = ["exact", "renamed", "literal", "command", "restyled"]
SAMPLES = ["git-t", "gnu-build-aux", "bash-completion", "oh-my-bash"]
out = []


def table(title, head, rows):
    out.append(f"## {title}\n\n| " + " | ".join(head) + " |\n|" + " --- |" * len(head))
    out.extend("| " + " | ".join(map(str, r)) + " |" for r in rows)
    out.append("")


def right(p, v): return p["matched"][v] == (p["label"] == "clone")


def wilson(k, n, z=1.96):
    p, d = k / n, 1 + z * z / n
    m, h = (p + z * z / (2 * n)) / d, z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return f"{100 * max(0, m - h):.1f} to {100 * (m + h):.1f}%"


table("Pairs classified correctly", ["Variant", *(f"{c} ({sum(p['class'] == c for p in pairs)})" for c in CLASSES), f"All ({len(pairs)})", "Wrong"],
      [[v, *(sum(right(p, v) for p in pairs if p["class"] == c) for c in CLASSES), sum(right(p, v) for p in pairs),
        " ".join(p["id"] for p in pairs if not right(p, v))] for v in V])

table("Samples", ["Sample", "Files", "Excluded", "SLOC kept", "SLOC of all files", "SLOC inside a narrow candidate", "inside a wide candidate", "inside a multi-line string"],
      [[s["sample"], s["files"], len(s["excluded"]), s["sloc"], s["sloc_all_files"],
        *(f"{100 * s[k] / s['sloc']:.1f}%" if s["sloc"] else "none" for k in ("sloc_in_narrow", "sloc_in_wide", "sloc_in_long_strings"))] for s in corpus["samples"]])

for size, name in [("3-sloc", "at least 3 SLOC (0.1.3 and the released 0.2.0)"), ("2-statements", "at least 2 body statements (scb-check a861822)"),
                   ("2-statements-and-lists", "at least 2 body statements, where each command joined by && or || counts")]:
    rows = []
    for v in V:
        rs = {r["sample"]: r for r in corpus["rows"] if r["variant"] == v and r["size"] == size}
        lines, sloc = (sum(rs[s][k] for s in SAMPLES) for k in ("clone_lines", "sloc"))
        rows.append([v, *(f"{100 * rs[s]['ratio']:.1f}% / {rs[s]['groups']}" for s in SAMPLES), f"{100 * lines / sloc:.1f}% / {sum(rs[s]['groups'] for s in SAMPLES)}"])
    table(f"Clone ratio / clone groups, {name}", ["Variant", *SAMPLES, "All, each sample matched on its own"], rows)

rows, chart = [], []
for v in V:
    d = sample["variants"][v]
    g = d["groups"]
    false = [i for i in g if i in labels and not labels[i][0]]
    differ = [i for i in g if sample["groups"][i]["distinct_texts"] > 1]
    no_gnu = [i for i in g if sample["groups"][i]["sample"] != "gnu-build-aux"]
    def by_size(s):
        n = [i for i in g if sample["groups"][i]["sizes"][s]]
        return f"{sum(i in false for i in n)}/{len(n)}"
    rows.append([v, d["pool"], f"{len(false)}/{len(g)}", wilson(len(false), len(g)), f"{len(false)}/{len(differ)}",
                 f"{sum(i in false for i in no_gnu)}/{len(no_gnu)}", by_size(0), by_size(1),
                 " ".join(f"{r}:{sum(labels[i][1] == r for i in false)}" for r in "abcde" if any(labels[i][1] == r for i in false))])
    chart.append((v, sum(not right(p, v) for p in pairs), 100 * len(false) / len(g)))
table("False matches in the sample", ["Variant", "Groups in pool", "False", "95% interval", "False among groups whose texts differ", "Without build-aux",
      "At 3 SLOC", "At 2 statements", "By rule"], rows)
(R / "tables.md").write_text("Written by scripts/report.py.\n\n" + "\n".join(out))

svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="820" height="{70 + 34 * len(V)}" font-family="sans-serif" font-size="13">',
       '<rect width="100%" height="100%" fill="#fff"/>',
       f'<text x="170" y="28" font-weight="bold">Pairs classified wrongly, of {len(pairs)}</text>',
       '<text x="500" y="28" font-weight="bold">False matches in 100 sampled groups</text>']
for i, (v, wrong, false) in enumerate(chart):
    y = 48 + 34 * i
    svg += [f'<text x="10" y="{y + 15}">{v}</text>',
            f'<rect x="170" y="{y}" width="{wrong * 9}" height="20" fill="#4477aa"/><text x="{176 + wrong * 9}" y="{y + 15}">{wrong}</text>',
            f'<rect x="500" y="{y}" width="{false * 7:.0f}" height="20" fill="#cc6677"/><text x="{506 + false * 7:.0f}" y="{y + 15}">{false:.0f}</text>']
(R / "variants.svg").write_text("\n".join(svg + ["</svg>"]))
