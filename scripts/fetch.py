"""Download the pinned shell samples of #10 and write one file list per sample.

Usage: python3 -I scripts/fetch.py <new empty directory outside the repo>

The samples are untrusted. Nothing in them is run. Only regular files that match the
patterns below are extracted, each archive into its own directory.
"""
import hashlib, re, subprocess, sys, tarfile
from pathlib import Path

GITHUB = "https://codeload.github.com/{repo}/tar.gz/{sha}"
REPOS = {
    "git-t": ("git/git", "03b41523c576f26ad34085378717a0c1b287470f", r"t/.*\.sh"),
    "bash-completion": ("scop/bash-completion", "9fc2ebb1b93a4b4547cf33c2db06738ec0976651",
                        r"(.*/)?bash_completion|completions-(core|fallback)/.*\.bash"),
    "oh-my-bash": ("ohmybash/oh-my-bash", "94c2977eda06f230aafa9628fcd869123f01896b", r".*\.(sh|bash)"),
}
GNU = ["hello-2.12.2.tar.gz", "sed-4.9.tar.xz", "grep-3.12.tar.xz", "make-4.4.1.tar.gz",
       "coreutils-9.7.tar.xz", "tar-1.35.tar.xz"]


def fetch(url, dest):
    subprocess.run(["curl", "-fsSL", "--retry", "3", "-A", "Mozilla/5.0", "-o", str(dest), url], check=True)
    print(url, hashlib.sha256(dest.read_bytes()).hexdigest())


def extract(archive, dest, pattern):
    dest.mkdir(parents=True)
    with tarfile.open(archive) as tar:
        for m in tar:
            inner = m.name.split("/", 1)[-1]
            if m.isfile() and re.fullmatch(pattern, inner):
                m.name = inner
                tar.extract(m, dest, filter="data")


def write_list(root, name, files):
    files = sorted(str(f.relative_to(root)) for f in files)
    (root / "lists" / f"{name}.txt").write_text("\n".join(files) + "\n")
    print(name, len(files))


def main():
    root = Path(sys.argv[1]).resolve()
    assert root.is_dir() and not any(root.iterdir()), "needs a new empty directory"
    (root / "lists").mkdir(); (root / "archives").mkdir()
    for name, (repo, sha, pattern) in REPOS.items():
        archive = root / "archives" / f"{name}.tar.gz"
        fetch(GITHUB.format(repo=repo, sha=sha), archive)
        extract(archive, root / name, pattern)
        write_list(root, name, [f for f in (root / name).rglob("*") if f.is_file()])
    for file in GNU:
        pkg = file.split(".tar")[0]
        archive = root / "archives" / file
        fetch(f"https://ftp.gnu.org/gnu/{pkg.rsplit('-', 1)[0]}/{file}", archive)
        extract(archive, root / "gnu" / pkg, r"configure|build-aux/.*")
    gnu = [f for f in (root / "gnu").rglob("*") if f.is_file()]
    write_list(root, "gnu-configure", [f for f in gnu if f.name == "configure"])
    perl = re.compile(rb"exec perl|exec \$PERL|perl -")
    write_list(root, "gnu-build-aux", [
        f for f in gnu if "build-aux" in f.parts
        and re.match(rb"#! ?/bin/sh", f.read_bytes()) and not perl.search(f.read_bytes())])


main()
