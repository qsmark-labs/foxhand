#!/usr/bin/env bash
# Usage: integration/engines.sh <fox> <fixture>. Browsers added by a file: Firefox, and a Chromium that fox starts and agent-browser attaches to.
source "$(dirname "$0")/lib.sh"
examples=$(realpath "$(dirname "$0")/../examples/engines")
data=$work/.local/share/fox engines=$work/.config/fox/engines
cleanup() {
  human_returns default || true
  "$fox" close >/dev/null 2>&1 || true
  agent-browser --session viewer close >/dev/null 2>&1 || true
  kill "$site" 2>/dev/null || true
  wait || true
  rm -rf "$work"
}
trap cleanup EXIT
f() { timeout 60 "$fox" "$@"; }
fails() { if f "$@" >"$work/out" 2>&1; then fail "'$*' did not fail"; fi; }

fails --engine attached open "$url/login"
is "an unknown engine names the known ones and the file to add" \
  "$(grep -c "engines: chrome, lightpanda. A file adds one: $engines/<name>.toml" "$work/out")" 1
mkdir -p "$engines"
printf 'driver = "chrome"\nprogramm = "x"\n' >"$engines/typo.toml"
fails --engine typo open "$url/login"
grep -q 'unknown field .programm' "$work/out" || fail "a typo in a file: $(cat "$work/out")"
printf 'driver = "cdp"\nprogram = "true"\n' >"$engines/noport.toml"
fails --engine noport open "$url/login"
grep -q 'needs a program, and args with {port}' "$work/out" || fail "a missing port: $(cat "$work/out")"
printf 'driver = "cdp"\nprogram = "sh"\nargs = ["-c", "echo no display for {port}; exit 3"]\n' >"$engines/ends.toml"
fails --engine ends open "$url/login"
grep -q 'no display for [0-9]' "$work/out" || fail "an engine that ends: $(cat "$work/out")"
fails --engine ../fox open "$url/login"
echo "ok   a wrong file is an error that says why"
rm "$engines"/*.toml
is "a failed start leaves nothing" "$(f status)$(cd "$data" && find . -mindepth 1 -type d)" "no browser is open"

chrome=$(command -v google-chrome || command -v chromium)
# A runner forbids the sandbox of Chrome, see the AppArmor of Ubuntu.
printf 'driver = "cdp"\nprogram = "%s"\nargs = ["--headless", "--remote-debugging-port={port}", "--user-data-dir={profile}"%s]\n' \
  "$chrome" "${CI:+, \"--no-sandbox\"}" >"$engines/attached.toml"
f open "$url/login" >/dev/null
f fill "#user" tester >/dev/null
f click "#signin" >/dev/null
f wait "#month" >/dev/null
f --engine attached open "$url/invoices" >/dev/null 2>"$work/err"
is "the login moves to an attached engine" "$(f get title)" Invoices
is "nothing is said about its start" "$(cat "$work/err")" ""
f status >"$work/status"
is "status shows it with its memory" "$(grep -cE '^default +attached +[1-9][0-9]{2,} MB' "$work/status")" 1
f fill "#month" 2026-12 >/dev/null
f click "#search" >/dev/null
f wait .result >/dev/null
fails download "#attachment" "$work/a.pdf"
is "what it cannot do is refused with the ones that can" "$(cat "$work/out")" \
  "fox: attached cannot download. These can: chrome, lightpanda"
engine=$(cat "$data/default/engine.pid")
f take >/dev/null
viewer() { AGENT_BROWSER_SESSION=viewer agent-browser "$@"; }
viewer open http://localhost:4848 >/dev/null 2>&1
is "a human sees its page" "$(viewer eval "(async () => {
  const {port} = (await (await fetch('/api/sessions')).json()).find((s) => s.session === 'default');
  const socket = new WebSocket('/api/session/' + port + '/stream');
  const frame = new Promise((done) => socket.onmessage = (m) => m.data.includes('frame') && done('frame'));
  await new Promise((done, bad) => { socket.onopen = done; socket.onerror = () => bad(new Error('socket')); });
  return await Promise.race([frame, new Promise((done) => setTimeout(() => done('nothing'), 8000))]);
})()" 2>/dev/null)" '"frame"'
viewer close >/dev/null 2>&1
human_returns default
f close >/dev/null
if [ -e "/proc/$engine/exe" ]; then fail "the attached engine runs on after close"; fi
echo "ok   close stops the attached engine"
f open "$url/invoices" >/dev/null
is "its login is kept for all" "$(f get title)" Invoices
f --engine attached open "$url/invoices" >/dev/null
engine=$(cat "$data/default/engine.pid")
kill -9 "$(cat "$XDG_RUNTIME_DIR/agent-browser/default.pid")"
f open "$url/invoices" >"$work/out" 2>&1 || fail "a start after a crash: $(cat "$work/out")"
if [ -e "/proc/$engine/exe" ]; then fail "the engine of a crashed session runs on"; fi
echo "ok   a crash leaves no attached engine"

# An engine that does not start costs the page, not the login.
echo 'driver = "cdp"
program = "not-here"
args = ["{port}"]' >"$engines/gone.toml"
as() { AGENT_BROWSER_SESSION=own f "$@"; }
as open "$url/login" >/dev/null
as cookies set only mine --url "$url" >/dev/null
if as --engine gone open "$url/login" >"$work/out" 2>&1; then fail "an engine that is not there started"; fi
is "a failed change goes back to the old engine" "$(tail -1 "$work/out")" "Session 'own' goes on in chrome with an empty page"
is "with the login of the agent" "$(as open "$url/login" >/dev/null; as cookies get | grep -c only=mine)" 1
as close >/dev/null
rm "$engines/gone.toml"

f --engine attached open "$url/invoices" >/dev/null
kill -9 "$(cat "$data/default/engine.pid")"
fails get title
is "an engine that died is a page that is not open" "$(grep -c 'no open page' "$work/out")" 1
f --engine attached open "$url/invoices" >/dev/null
kill -9 "$(cat "$data/default/engine.pid")"
f take >/dev/null
human_returns default
is "a takeover starts it again" "$(f get url)" about:blank
f close >/dev/null

f doctor attached >"$work/out" 2>&1 || fail "doctor attached: $(cat "$work/out")"
is "doctor finds out what it can" "$(grep -cE '^ok    (login|takeover)$|^no    (download|pdf): ' "$work/out")" 4
echo 'can = ["login", "download"]' >>"$engines/attached.toml"
fails doctor attached
is "and says what to write into the file" "$(tail -1 "$work/out")" 'can = ["login", "takeover"]'
is "doctor leaves nothing" "$(f status)" "no browser is open"

command cp "$examples/firefox.toml" "$engines/"
f doctor firefox >"$work/out" 2>&1 || fail "Firefox: $(cat "$work/out")"
is "Firefox does what its example says" "$(grep -cE '^ok    (login|download|takeover)$|^no    pdf: ' "$work/out")" 4
