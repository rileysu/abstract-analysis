#!/usr/bin/env bash
# Builds the probe, writes file lists per sample, runs the probe on each.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
c="$root/corpus"
lists="$root/results/lists"
mkdir -p "$lists" "$root/results/json"
cargo build --release --manifest-path "$root/probe/Cargo.toml" -q
probe="$root/probe/target/release/probe"
"$probe" --abi > "$root/results/abi.txt"

f() { find "$@" -type f | LC_ALL=C sort; }
f "$c/ripgrep" -name '*.rs'                                   > "$lists/rust__ripgrep.txt"
f "$c/tokio" -name '*.rs'                                     > "$lists/rust__tokio.txt"
f "$c/cpython/Lib" -name '*.py' -not -path '*/Lib/test/*'     > "$lists/python__cpython-lib-excl-test.txt"
f "$c/cpython/Lib/test" -name '*.py'                          > "$lists/python__cpython-lib-test.txt"
f "$c/typescript/src" -name '*.ts'                            > "$lists/typescript__typescript-src.txt"
f "$c/excalidraw/packages" -name '*.ts'                       > "$lists/typescript__excalidraw.txt"
f "$c/excalidraw/packages" -name '*.tsx'                      > "$lists/tsx__excalidraw.txt"
f "$c/node/lib" \( -name '*.js' -o -name '*.mjs' \)           > "$lists/javascript__node-lib.txt"
f "$c/bash-completion" \( -path '*/completions-core/*.bash' -o -path '*/completions-fallback/*.bash' -o -name bash_completion \) > "$lists/bash__bash-completion.txt"
f "$c/oh-my-bash" \( -name '*.sh' -o -name '*.bash' \)        > "$lists/bash__oh-my-bash.txt"
f "$c/git/t" -name '*.sh'                                     > "$lists/sh__git-t.txt"
f "$c/gnu-configure" -name configure                          > "$lists/sh__gnu-configure.txt"
# build-aux helpers with an sh shebang that are not perl/tex polyglots
for p in $(f "$c/gnu-configure" -path '*/build-aux/*'); do
  head -1 "$p" | grep -Eq '^#! ?/bin/sh' && ! grep -q 'exec perl\|exec \$PERL\|perl -' "$p" && echo "$p"
done > "$lists/sh__gnu-build-aux.txt" || true
f "$root/snippets/rust" -name '*.rs'                          > "$lists/rust__snippets.txt"
f "$root/snippets/python" -name '*.py'                        > "$lists/python__snippets.txt"
f "$root/snippets/typescript" -name '*.ts'                    > "$lists/typescript__snippets.txt"
f "$root/snippets/tsx" -name '*.tsx'                          > "$lists/tsx__snippets.txt"
f "$root/snippets/javascript" -name '*.js'                    > "$lists/javascript__snippets.txt"
f "$root/snippets/sh" -name '*.sh'                            > "$lists/sh__snippets.txt"

for l in "$lists"/*.txt; do
  n="$(basename "$l" .txt)"; lang="${n%%__*}"; [ "$lang" = sh ] && lang=bash
  [ -s "$l" ] || { echo "empty $n"; continue; }
  "$probe" "$lang" "$l" --detail | sed "s|$root/||g" > "$root/results/json/$n.json"
  echo "done $n"
done
