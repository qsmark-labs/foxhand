# Sourced by the tests with <fox> <fixture>: an own home, the local test site and the checks.
set -euo pipefail
fox=$(realpath "$1") fixture=$(realpath "$2")
work=$(mktemp -d)
unset DISPLAY WAYLAND_DISPLAY XDG_DATA_HOME AGENT_BROWSER_SESSION
export HOME=$work
fail() { echo "FAIL $*" >&2; exit 1; }
is() { [ "$2" = "$3" ] || fail "$1: got '$2', want '$3'"; echo "ok   $1"; }
sum() { sha256sum "$1" | cut -d' ' -f1; }
until_in() { timeout 60 bash -c 'until grep -qs -- "$0" "$1"; do sleep 0.05; done' "$1" "$2" || fail "'$1' never came"; }
# `return` wants a terminal, script provides one.
human_returns() { script -qec "$fox --session $1 return" /dev/null >/dev/null 2>&1; }

"$fixture" >"$work/fixture.log" 2>&1 &
site=$!
until_in sha256 "$work/fixture.log"
url=$(sed -n 's/^url=\([^ ]*\).*/\1/p' "$work/fixture.log")
want=$(sed -n 's/.*sha256=//p' "$work/fixture.log")
