"""Split a shell script at blank lines into the smallest chunks `bash -n` accepts, parse each with
tree-sitter-bash, and print the chunks that hold ERROR/MISSING nodes. Locates the construct behind a whole-file ERROR."""
import subprocess, sys, tempfile, os, re
probe, path = sys.argv[1:3]
lines = open(path, "rb").read().split(b"\n")
def write(ls):
    t = tempfile.NamedTemporaryFile(delete=False); t.write(b"\n".join(ls) + b"\n"); t.close(); return t.name
def valid(name):
    r = subprocess.run(["/bin/bash", "-n", name], capture_output=True, cwd=tempfile.gettempdir(), env={})
    return r.returncode == 0 and not r.stderr  # stderr warns on unterminated here-documents
start, found, pending = 0, 0, []
for i, l in enumerate(lines):
    if pending:  # inside a here-document: never split here
        if l.lstrip(b"\t") == pending[0]: pending.pop(0)
        continue
    pending = [m.group(2) for m in re.finditer(rb"<<(-?)\s*['\"\\]?([A-Za-z_][A-Za-z0-9_]*)", l)]
    if pending: continue
    if l.strip() != b"" and i != len(lines) - 1:
        continue
    chunk = lines[start:i + 1]
    name = write(chunk)
    if valid(name):
        out = subprocess.run([probe, "--deep", "bash", name], capture_output=True, text=True).stdout
        errs = [o for o in out.splitlines() if not o.startswith("orphan") and '"\\"\\n\\"*"' not in o]
        if errs and found < int(os.environ.get("MAX", "6")):
            found += 1
            print(f"--- lines {start+1}-{i+1}: {errs[0][:140]}")
            print(b"\n".join(chunk).decode(errors="replace")[:1500])
        start = i + 1
    os.unlink(name)
