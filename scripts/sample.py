"""Draw the clone groups to label.

Usage: python3 -I scripts/sample.py <samples dir> <results dir>

Groups are ranked by sha256(seed, sample, first member). Each variant takes its first N, which is a
uniform random sample. Variants that find the same group rank it alike, so the samples overlap
and each group is read once.
"""
import hashlib, json, sys
from collections import defaultdict
from pathlib import Path

SEED, N = "issue-19", 100
root, results = Path(sys.argv[1]), Path(sys.argv[2])
groups = json.loads((root / "groups.json").read_text())
lines = {}


def text(m):
    """A member's source, without indentation, blank lines and comment lines."""
    if m["file"] not in lines:
        lines[m["file"]] = (root / m["file"]).read_bytes().decode("utf8", "replace").split("\n")
    body = [l.strip() for l in lines[m["file"]][m["start"] - 1:m["end"]]]
    return "\n".join(l for l in body if l and not l.startswith("#"))


by_variant = defaultdict(list)
for g in groups:
    first = g["members"][0]
    key = f"{SEED}|{g['sample']}|{first['file']}:{first['start']}:{first['kind']}"
    g["rank"] = hashlib.sha256(key.encode()).hexdigest()
    g["texts"] = {}
    for m in g["members"]:
        g["texts"].setdefault(text(m), m)
    ids = "\n".join(sorted(f"{m['file']}:{m['start']}-{m['end']}" for m in g["members"]))
    g["id"] = hashlib.sha256(ids.encode()).hexdigest()[:10]
    by_variant[g["variant"]].append(g)

drawn, unique = {}, {}
for variant, gs in by_variant.items():
    gs.sort(key=lambda g: g["rank"])
    drawn[variant] = {"pool": len(gs), "pool_identical_text": sum(len(g["texts"]) == 1 for g in gs),
                      "groups": [g["id"] for g in gs[:N]]}
    for g in gs[:N]:
        unique[g["id"]] = g
(results / "sample.json").write_text(json.dumps({"seed": SEED, "n": N, "variants": drawn, "groups": {
    i: {"sample": g["sample"], "members": len(g["members"]), "distinct_texts": len(g["texts"]),
        "sizes": [sum(m["passes"][s] for m in g["members"]) >= 2 for s in range(2)],
        "locations": [f"{m['file']}:{m['start']}-{m['end']}" for m in g["members"][:6]]}
    for i, g in sorted(unique.items())}}, indent=1))
for v, d in drawn.items():
    print(v, d["pool"], d["pool_identical_text"], sum(len(unique[i]["texts"]) == 1 for i in d["groups"]))
todo = [g for g in unique.values() if len(g["texts"]) > 1]
print("unique", len(unique), "to read", len(todo))
with open(root / "read.txt", "w") as f:
    for g in sorted(todo, key=lambda g: (g["sample"], g["members"][0]["file"], g["members"][0]["start"])):
        vs = [v[:2] for v, d in drawn.items() if g["id"] in d["groups"]]
        f.write(f"\n######## {g['id']} {','.join(vs)} members={len(g['members'])} texts={len(g['texts'])}\n")
        for t, m in list(g["texts"].items())[:12]:
            f.write(f"--- {m['file']}:{m['start']}-{m['end']}\n{t}\n")
