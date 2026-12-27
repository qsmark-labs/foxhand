# Sourced by the tests with <fox> <fixture>: an own home, the local test site and the checks.
set -euo pipefail
fox=$(realpath "$1") fixture=$(realpath "$2")
work=$(mktemp -d)
unset DISPLAY WAYLAND_DISPLAY XDG_DATA_HOME AGENT_BROWSER_SESSION CLAUDE_CODE_SESSION_ID
export HOME=$work
# A stand-in for the keyring, and a notification that is recorded instead of shown.
mkdir "$work/bin"
echo "a key for tests" >"$work/bin/key"
printf '#!/bin/sh\n[ "$1 $2 $3" = "pipe fox-logins --" ] || exit 2\nshift 3\n"$@" <"%s/bin/key"\n' "$work" >"$work/bin/qsm-secrets"
printf '#!/bin/sh\necho "$@" >>"%s/notes"\n' "$work" >"$work/bin/notify-send"
chmod +x "$work/bin/qsm-secrets" "$work/bin/notify-send"
ln -s "$fox" "$work/bin/fox"
export PATH=$work/bin:$PATH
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
