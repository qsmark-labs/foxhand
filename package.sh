#!/usr/bin/env bash
# Usage: ./package.sh. Packs dist/fox and what a user needs into dist/fox-linux-x64.tar.gz.
# THIRD-PARTY holds the licences of the Rust crates inside the binary, and COPYRIGHT-library.html those of
# the standard library and of musl.
set -euo pipefail
cd "$(dirname "$0")"
name=fox-linux-x64
rm -rf "dist/$name"
mkdir -p "dist/$name/skill" "dist/$name/examples/engines"
install -m755 dist/fox install.sh "dist/$name"
install -m644 tools.tsv README.md SECURITY.md LICENSE "dist/$name"
install -m644 skill/SKILL.md "dist/$name/skill"
install -m644 "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "dist/$name"
install -m755 examples/papers.rhai "dist/$name/examples"
install -m644 examples/engines/*.toml "dist/$name/examples/engines"

# Without the crates of the tests, which are not in the binary.
inside=$(cargo tree --locked --edges normal --target x86_64-unknown-linux-musl --prefix none --format '{p}' |
  awk '{ print $1, substr($2, 2) }' | sort -u)
cargo metadata --locked --format-version 1 --filter-platform x86_64-unknown-linux-musl |
  jq -r --arg inside "$inside" '($inside | split("\n")) as $inside | .packages[] |
    select(.source and ("\(.name) \(.version)" | IN($inside[]))) | [.name, .version, .license // "-", .repository // "-", .manifest_path] | @tsv' |
  while IFS=$'\t' read -r crate version license repository manifest; do
    printf '\n==== %s %s, %s, %s\n' "$crate" "$version" "$license" "$repository"
    find "$(dirname "$manifest")" -maxdepth 1 -type f \
      \( -iname 'license*' -o -iname 'copying*' -o -iname 'notice*' -o -iname 'unlicense*' \) -print0 |
      sort -z | xargs -0 -r cat
  done >"dist/$name/THIRD-PARTY"

tar -C dist --owner=0 --group=0 --sort=name -czf "dist/$name.tar.gz" "$name"
rm -rf "dist/$name"
(cd dist && sha256sum "$name.tar.gz" >"$name.tar.gz.sha256")
echo "dist/$name.tar.gz"
