"""Greedy line-removal minimiser: keep removing lines while the parse still has an ERROR/MISSING node."""
import subprocess, sys, tempfile, os
probe, lang, path = sys.argv[1:4]
lines = open(path, "rb").read().split(b"\n")
def bad(ls):
    with tempfile.NamedTemporaryFile(delete=False) as t:
        t.write(b"\n".join(ls) + b"\n")
    out = subprocess.run([probe, "--deep", lang, t.name], capture_output=True, text=True).stdout
    # Syntax check only (-n: read commands, execute none) so truncations that break the script are rejected.
    valid = subprocess.run(["/bin/bash", "-O", "extglob", "-n", t.name], capture_output=True, cwd=tempfile.gettempdir(), env={}).returncode == 0
    os.unlink(t.name)
    if not valid: return False
    return ("\nERROR L1-" in "\n" + out) if os.environ.get("ROOT") else out.strip() != ""
assert bad(lines)
changed = True
while changed:
    changed = False
    i = 0
    while i < len(lines):
        trial = lines[:i] + lines[i + 1:]
        if bad(trial): lines, changed = trial, True
        else: i += 1
print(b"\n".join(lines).decode(errors="replace"))
