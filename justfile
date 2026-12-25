# Commands run by hand. CI does not use this file.

dir := justfile_directory() / "target/compare"

cccc_tag := "v1.10.3"
# cccc needs a newer compiler than `rust-toolchain.toml` pins.
cccc_toolchain := "1.100.1"
scc_version := "4.1.0"

# Compare the measures with cccc and scc on real repos.
compare: compare-cccc compare-scc compare-repos
    cargo test --release -p abstract-analysis --locked compare_with_cccc_and_scc -- --ignored --nocapture

# The crate named cccc on crates.io is an unrelated project.
[private]
compare-cccc:
    cargo +{{ cccc_toolchain }} install cccc-cli --locked --root "{{ dir }}/tools" \
        --git https://github.com/moznion/cccc --tag {{ cccc_tag }}

[private]
compare-scc:
    #!/usr/bin/env bash
    set -euo pipefail
    tools="{{ dir }}/tools/bin"
    if [ "$("$tools/scc" --version 2>/dev/null)" = "scc version {{ scc_version }}" ]; then
        exit
    fi
    # The SHA-256 sums that the release publishes in `checksums.txt`.
    case "$(uname -s)_$(uname -m)" in
        Darwin_arm64) name=Darwin_arm64 sum=7201c7aa4aace058d43308462cba72adb18f6094c08c0741727455976d0a0747 ;;
        Darwin_x86_64) name=Darwin_x86_64 sum=7f705031228add7e55edded409179a60de6b538d41f153ba2922dee95adda50d ;;
        Linux_aarch64) name=Linux_arm64 sum=6e0d2a1f8d3540ba7df185477dec40bb7340f1b214bfd303147de5cad2bd7b8b ;;
        Linux_x86_64) name=Linux_x86_64 sum=c7328436d3027f4357d3d7853f7dc3ac2bbcb4ca08f1adad91a27c593884079b ;;
        *) echo "no scc checksum for this system" >&2; exit 1 ;;
    esac
    mkdir -p "$tools" "{{ dir }}/download"
    download="$(mktemp -d "{{ dir }}/download/scc.XXXXXX")"
    trap 'rm -rf "$download"' EXIT
    archive="$download/scc.tar.gz"
    curl -fsSL -o "$archive" \
        "https://github.com/boyter/scc/releases/download/v{{ scc_version }}/scc_$name.tar.gz"
    echo "$sum  $archive" | shasum -a 256 -c -
    tar -xzf "$archive" -C "$tools" scc

# Each repo at one commit. Its files are only ever read.
[private]
compare-repos:
    #!/usr/bin/env bash
    set -euo pipefail
    while read -r repo commit; do
        clone="{{ dir }}/repos/${repo#*/}"
        if [ "$(git -C "$clone" rev-parse HEAD 2>/dev/null)" = "$commit" ]; then
            continue
        fi
        rm -rf "$clone"
        git init -q "$clone"
        git -C "$clone" fetch -q --depth 1 "https://github.com/$repo" "$commit"
        git -C "$clone" checkout -q FETCH_HEAD
    done <<'REPOS'
    BurntSushi/ripgrep 3e85c6c148fdce38a99ceeb9d2780dc7b03b4a4f
    rust-lang/cargo 64e6e5bc50d9a2a6f93436bba4e16e6e9bc8ed80
    django/django bb4be85f88aa6535bcebf2cf2f7ea5661d8b45b5
    psf/requests 76dfda3dbbe33933fa68700320ad889a3b97aa6a
    expressjs/express 43fca52d28a422c8be48fd489cbd4f2d6152bab6
    excalidraw/excalidraw c2afe49b0c37eef1983e65fc6a4a15d873a1fd0c
    vitejs/vite 744c1c3c6a98234674b51a081467c4c17e16337f
    nvm-sh/nvm c8b5c2ece5bd683d94467b208a48e4462e4ba5b3
    scop/bash-completion dc94fc006f368b9f520c05e586c67a108f96abb6
    ohmybash/oh-my-bash 94c2977eda06f230aafa9628fcd869123f01896b
    REPOS
