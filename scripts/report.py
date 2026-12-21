"""Turn results/json/*.json into results/summary.md tables and results/error-bytes.svg."""
import json
import pathlib
import sys

root = pathlib.Path(__file__).resolve().parent.parent
rows = []
for p in sorted((root / "results/json").glob("*.json")):
    d = json.loads(p.read_text())
    d["sample"] = p.stem
    rows.append(d)

out = ["| Sample | Grammar | Files | Files with ERROR/MISSING | Files >=50% in ERROR | MB | Bytes in ERROR | ERROR nodes | MISSING nodes | ms/MB |",
       "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |"]
for d in rows:
    collapsed = sum(1 for f in d["failed_files"] if 2 * f["error_bytes"] >= f["bytes"])
    d["collapsed"] = collapsed
    snip = d["sample"].endswith("snippets")
    out.append(
        f"| {d['sample'].replace('__', ' / ')} | {d['lang']} | {d['files']} | "
        f"{d['files_with_issue']} ({100*d['files_with_issue']/d['files']:.2f}%) | {collapsed} | "
        f"{d['bytes']/1048576:.2f} | {100*d['error_bytes']/d['bytes']:.3f}% | "
        f"{d['error_nodes']} | {d['missing_nodes']} | {'n/a' if snip else f'{d[chr(109)+"s_per_mb"]:.1f}'} |")
out += ["", "| Grammar | Corpus MB | Best parse s | ms/MB | MB/s |", "| --- | ---: | ---: | ---: | ---: |"]
for g in ["rust", "python", "javascript", "typescript", "tsx", "bash"]:
    ds = [d for d in rows if d["lang"] == g and not d["sample"].endswith("snippets")]
    mb = sum(d["bytes"] for d in ds) / 1048576
    secs = sum(d["best_parse_secs"] for d in ds)
    out.append(f"| {g} | {mb:.2f} | {secs:.3f} | {1000*secs/mb:.1f} | {mb/secs:.1f} |")
(root / "results/summary.md").write_text("\n".join(out) + "\n")
print("\n".join(out))

if "--failed" in sys.argv:
    for d in rows:
        for f in d["failed_files"][: int(sys.argv[-1]) if sys.argv[-1].isdigit() else 10]:
            print(f"\n## {d['sample']} {f['path']} bytes={f['bytes']} err={f['error_bytes']} n={f['error_nodes']} m={f['missing_nodes']}")
            for i in f["issues"][:4]:
                print(f"  {i['kind']} L{i['line']} {i['bytes']}B {i['text'][:100]!r}")

# Bar chart of error-byte share per sample (corpora only, not snippets).
corp = [d for d in rows if not d["sample"].endswith("snippets")]
w, bar_h, gap, left = 760, 22, 8, 260
h = 50 + len(corp) * (bar_h + gap)
mx = max(100 * d["error_bytes"] / d["bytes"] for d in corp) or 1
mx = max(mx, 0.5)
svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" font-family="sans-serif" font-size="12">',
       f'<text x="10" y="20" font-size="14">Share of bytes inside ERROR nodes per sample (tree-sitter 0.27.3; sh samples use tree-sitter-bash)</text>']
for i, d in enumerate(corp):
    y = 40 + i * (bar_h + gap)
    v = 100 * d["error_bytes"] / d["bytes"]
    bw = (w - left - 90) * v / mx
    svg.append(f'<text x="{left-8}" y="{y+15}" text-anchor="end">{d["sample"].replace("__", " / ")}</text>')
    svg.append(f'<rect x="{left}" y="{y}" width="{max(bw, 1):.1f}" height="{bar_h}" fill="#4a7ab5"/>')
    svg.append(f'<text x="{left+max(bw,1)+6:.1f}" y="{y+15}">{v:.3f}%</text>')
svg.append("</svg>")
(root / "results/error-bytes.svg").write_text("\n".join(svg) + "\n")

if "--texts" in sys.argv:
    from collections import Counter
    for d in rows:
        c = Counter()
        for f in d["failed_files"]:
            for i in f["issues"]:
                c[(i["kind"], i["text"][:40])] += 1
        if c:
            print(d["sample"], c.most_common(6))
