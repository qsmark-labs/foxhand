# Sourced by the tests with <fox> <fixture>: an own home, the local test site and the checks.
set -euo pipefail
# Only an agent has no terminal, and the tests are one.
exec </dev/null
fox=$(realpath "$1") fixture=$(realpath "$2")
work=$(mktemp -d)
unset DISPLAY WAYLAND_DISPLAY XDG_DATA_HOME AGENT_BROWSER_SESSION CLAUDE_CODE_SESSION_ID
export HOME=$work
unset XDG_CONFIG_HOME FOX_NOTIFY
# A notification that is recorded instead of shown.
mkdir "$work/bin"
printf '#!/bin/sh\necho "$@" >>"%s/notes"\n' "$work" >"$work/bin/notify-send"
chmod +x "$work/bin/notify-send"
ln -s "$fox" "$work/bin/fox"
export PATH=$work/bin:$PATH
fail() { echo "FAIL $*" >&2; exit 1; }
is() { [ "$2" = "$3" ] || fail "$1: got '$2', want '$3'"; echo "ok   $1"; }
sum() { sha256sum "$1" | cut -d' ' -f1; }
until_in() { timeout 60 bash -c 'until grep -qs -- "$0" "$1"; do sleep 0.05; done' "$1" "$2" || fail "'$1' never came"; }
# The live page ends soon after the last one was given back.
is_free() { timeout 5 bash -c 'while curl -s http://localhost:4848 >/dev/null; do sleep 0.1; done' || fail "$1"; echo "ok   $1"; }
# The end of every cleanup.
finish() {
  kill "$site" ${run:+"$run"} 2>/dev/null || true
  wait || true
  rm -rf "$work"
}
# What only a human does wants a terminal, script provides one.
human() { script -qec "$fox $*" /dev/null 2>&1; }
human_returns() { human --session "$1" return >/dev/null; }

"$fixture" >"$work/fixture.log" 2>&1 &
site=$!
until_in sha256 "$work/fixture.log"
url=$(sed -n 's/^url=\([^ ]*\).*/\1/p' "$work/fixture.log")
want=$(sed -n 's/.*sha256=//p' "$work/fixture.log")
# The secret address of the live page, the last one a file names.
address_of() { grep -oE 'http://localhost:4848/[0-9a-f]{32}/' "$1" | tail -1; }
