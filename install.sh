#!/usr/bin/env bash
# Usage: ./install.sh. Puts fox, the tools of tools.tsv and the agent skill into the home directory.
# A tool with another checksum than the tested one is never installed. Ends with `fox doctor`.
set -euo pipefail
cd "$(dirname "$0")"
bin=$HOME/.local/bin skill=$HOME/.claude/skills/fox
[ "$(uname -sm)" = "Linux x86_64" ] || { echo "install.sh: only Linux x86_64 is supported" >&2; exit 1; }
for need in cargo curl; do
  command -v "$need" >/dev/null || { echo "install.sh: $need is missing" >&2; exit 1; }
done
download=$(mktemp -d)
trap 'rm -rf "$download"' EXIT

while IFS=$'\t' read -r name version _ sum url; do
  if ! sha256sum --check --status <<<"$sum  $bin/$name" 2>/dev/null; then
    echo "$name $version: downloading"
    curl -fL --progress-bar --retry 3 --max-time 600 -o "$download/$name" "$url"
    sha256sum --check --status <<<"$sum  $download/$name" || {
      echo "install.sh: $url does not have the tested checksum, nothing was installed from it" >&2
      exit 1
    }
    install -Dm755 "$download/$name" "$bin/$name"
  fi
  echo "$name $version: installed"
done <tools.tsv

cargo build --release --locked
install -Dm755 target/release/fox "$bin/fox"
install -Dm644 skill/SKILL.md "$skill/SKILL.md"
install -Dm755 examples/papers.rhai "$skill/papers.rhai"
echo "fox: installed"
"$bin/fox" doctor
