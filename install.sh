#!/usr/bin/env bash
# Usage: ./install.sh. Puts fox into ~/.local/bin, its tools into ~/.local/lib/fox and, when Claude
# Code is there, the agent skill into ~/.claude/skills/fox. Run it again to upgrade.
# In a release fox lies next to this file, in the repository it is built first.
# A tool with another checksum than the tested one is never installed. Ends with `fox doctor`.
set -euo pipefail
cd "$(dirname "$0")"
bin=$HOME/.local/bin lib=$HOME/.local/lib/fox skill=$HOME/.claude/skills/fox
fail() { echo "install.sh: $*" >&2; exit 1; }
[ "$(uname -sm)" = "Linux x86_64" ] || fail "only Linux x86_64 is supported"
command -v curl >/dev/null || fail "curl is missing"
fox=fox
if [ ! -f fox ]; then
  command -v cargo >/dev/null || fail "cargo is missing. Install Rust, or take the archive of a release"
  cargo build --release --locked
  fox=target/release/fox
fi

download=$(mktemp -d)
trap 'rm -rf "$download"' EXIT
while IFS=$'\t' read -r name version _ sum url; do
  if ! sha256sum --check --status <<<"$sum  $lib/$name" 2>/dev/null; then
    echo "$name $version: downloading"
    curl -fL --progress-bar --retry 3 --max-time 600 -o "$download/$name" "$url"
    sha256sum --check --status <<<"$sum  $download/$name" ||
      fail "$url does not have the tested checksum, nothing was installed from it"
    install -Dm755 "$download/$name" "$lib/$name"
  fi
  echo "$name $version: installed"
done <tools.tsv

install -Dm755 "$fox" "$bin/fox"
echo "fox: installed in $bin"
if [ -d "$HOME/.claude" ]; then
  install -Dm644 skill/SKILL.md "$skill/SKILL.md"
  install -Dm755 examples/papers.rhai "$skill/papers.rhai"
  echo "agent skill: installed in $skill"
fi
case ":$PATH:" in
  *":$bin:"*) ;;
  *) echo "note  $bin is not on your PATH, add it there to call fox by its name" ;;
esac
"$bin/fox" doctor
