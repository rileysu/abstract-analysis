"""Bisect over valid-chunk boundaries for the smallest prefix whose root is a whole-file ERROR,
then the largest start so that the window [start, end] still collapses."""
import subprocess, sys, tempfile, os, re
probe, path = sys.argv[1:3]
lines = open(path, "rb").read().split(b"\n")
bounds, pending = [], []
for i, l in enumerate(lines):
    if pending:
        if l.lstrip(b"\t") == pending[0]: pending.pop(0)
        continue
    pending = [m.group(2) for m in re.finditer(rb"<<(-?)\s*['\"\\]?([A-Za-z_][A-Za-z0-9_]*)", l)]
    if not pending and l.strip() == b"": bounds.append(i + 1)
bounds.append(len(lines))
def collapsed(a, b):
    t = tempfile.NamedTemporaryFile(delete=False); t.write(b"\n".join(lines[a:b]) + b"\n"); t.close()
    out = subprocess.run([probe, "--deep", "bash", t.name], capture_output=True, text=True).stdout
    os.unlink(t.name)
    return "\nERROR L1-" in "\n" + out
lo, hi = 0, len(bounds) - 1
assert collapsed(0, bounds[hi])
while lo < hi:
    m = (lo + hi) // 2
    if collapsed(0, bounds[m]): hi = m
    else: lo = m + 1
end = bounds[lo]
lo2, hi2 = 0, lo
while lo2 < hi2:
    m = (lo2 + hi2 + 1) // 2
    if collapsed(bounds[m], end): lo2 = m
    else: hi2 = m - 1
start = bounds[lo2] if lo2 > 0 else 0
print(f"collapsing window lines {start+1}-{end} ({end-start} lines)")
print(b"\n".join(lines[start:end]).decode(errors="replace")[:3000])
