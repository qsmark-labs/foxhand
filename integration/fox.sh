#!/usr/bin/env bash
# Usage: integration/fox.sh <fox> <fixture>. Runs fox and a real browser against the local test site.
set -euo pipefail
fox=$(realpath "$1") fixture=$(realpath "$2")
work=$(mktemp -d)
unset DISPLAY WAYLAND_DISPLAY XDG_DATA_HOME AGENT_BROWSER_SESSION
export HOME=$work OBSCURA_ALLOW_PRIVATE_NETWORK=1
fail() { echo "FAIL $*" >&2; exit 1; }
is() { [ "$2" = "$3" ] || fail "$1: got '$2', want '$3'"; echo "ok   $1"; }
refused() { if "${@:2}" >"$work/out" 2>&1; then fail "$1 was not refused"; fi; echo "ok   $1 refused"; }
f() { timeout 30 "$fox" "$@"; }
sum() { sha256sum "$1" | cut -d' ' -f1; }

"$fixture" >"$work/fixture.log" 2>&1 &
site=$!
cleanup() {
  f return >/dev/null 2>&1 || true
  f close >/dev/null 2>&1 || true
  kill "$site" && wait "$site" || true
  rm -rf "$work"
}
trap cleanup EXIT
timeout 10 bash -c "until grep -q sha256 '$work/fixture.log'; do sleep 0.05; done"
url=$(sed -n 's/^url=\([^ ]*\).*/\1/p' "$work/fixture.log")
want=$(sed -n 's/.*sha256=//p' "$work/fixture.log")

cat >"$work/invoice.sh" <<'EOF'
set -euo pipefail
"$1" open "$2/invoices"
"$1" fill "#month" "$3"
"$1" click "#search"
"$1" wait .result
"$1" download "#attachment" "$4/$3.pdf"
"$1" download "#inline" "$4/$3-inline.pdf"
EOF

f open "$url/login" >/dev/null
f fill "#user" tester >/dev/null
f click "#signin" >/dev/null
f wait "#month" >/dev/null
f close >/dev/null

for month in 2026-11 2026-12; do
  timeout 60 bash "$work/invoice.sh" "$fox" "$url" "$month" "$work" >/dev/null
  is "script $month, attachment" "$(sum "$work/$month.pdf")" "$want"
  is "script $month, PDF that opens in the tab" "$(sum "$work/$month-inline.pdf")" "$want"
done

# The same login on another engine, chosen inside a script, then back to Chromium.
cat >"$work/read.sh" <<'EOF'
set -euo pipefail
"$1" --engine lightpanda open "$2/invoices" >/dev/null
"$1" get title
EOF
agent() { f eval "navigator.userAgent.includes('Lightpanda')"; }
is "script picks lightpanda, login kept" "$(bash "$work/read.sh" "$fox" "$url")" Invoices
is "the next command stays on lightpanda" "$(agent)" true
refused "take on lightpanda" f take
refused "an unknown engine" f --engine nope open "$url/invoices"
f --engine obscura open "$url/invoices" >/dev/null
is "obscura, login kept" "$(f get title)" Invoices
f --engine chrome open "$url/invoices" >/dev/null
is "back on chrome, login kept" "$(f get title)" Invoices
is "chrome is used" "$(agent)" false
nonce=$(f get text "#nonce")

cat >"$work/loop.sh" <<'EOF'
set -euo pipefail
for i in $(seq 1 1000); do "$1" fill "#note" "agent $i" >/dev/null; echo "$i"; done
EOF
bash "$work/loop.sh" "$fox" >"$work/steps" 2>"$work/loop.err" &
loop=$!
timeout 20 bash -c "until [ \$(wc -l <'$work/steps') -ge 3 ]; do sleep 0.05; done"
f take
note=$(f get value "#note")
if wait "$loop"; then fail "the script ran on during takeover"; fi
grep -q 'denied by policy' "$work/loop.err" || fail "the script stopped for another reason: $(cat "$work/loop.err")"
is "running script stopped, page unchanged after take" "$(f get value "#note")" "$note"
refused "fill while locked" f fill "#note" x
refused "eval while locked" f eval "1"
refused "replacing the lock" f --action-policy=/dev/null fill "#note" x
refused "engine change while locked" f --engine lightpanda open "$url/invoices"
refused "close --all while locked" f --session other close --all
curl -sf http://localhost:4848 >/dev/null || fail "no live page"
f return
if curl -sf http://localhost:4848 >/dev/null; then fail "the live page is still served"; fi
f fill "#note" back >/dev/null
is "agent works after return" "$(f get value "#note")" back
is "same page all along" "$(f get text "#nonce")" "$nonce"
