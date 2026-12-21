"""Find the smallest line prefix of a file whose parse root is a whole-file ERROR node."""
import subprocess, sys, tempfile, os
probe, lang, path = sys.argv[1:4]
lines = open(path, "rb").read().split(b"\n")
def collapsed(n):
    with tempfile.NamedTemporaryFile(delete=False, suffix=".sh") as t:
        t.write(b"\n".join(lines[:n]) + b"\n")
    out = subprocess.run([probe, "--deep", lang, t.name], capture_output=True, text=True).stdout
    os.unlink(t.name)
    return out.startswith("ERROR L1-")
lo, hi = 1, len(lines)
assert collapsed(hi)
while lo < hi:
    mid = (lo + hi) // 2
    if collapsed(mid): hi = mid
    else: lo = mid + 1
print(f"collapse first at line {lo}")
for i in range(max(0, lo - 12), lo):
    print(f"{i+1}: {lines[i].decode(errors='replace')}")
