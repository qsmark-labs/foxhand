#!/usr/bin/env bash
# Usage: integration/fox.sh <fox> <fixture>. Runs fox and a real browser against the local test site.
source "$(dirname "$0")/lib.sh"
refused() { if "${@:2}" >"$work/out" 2>&1; then fail "$1 was not refused"; fi; echo "ok   $1 refused"; }
f() { timeout 30 "$fox" "$@"; }
cleanup() {
  [ -z "${loop:-}" ] || kill "$loop" 2>/dev/null || true
  human_returns default || true
  f close >/dev/null 2>&1 || true
  finish
}
trap cleanup EXIT

cat >"$work/invoice.sh" <<'EOF'
set -euo pipefail
"$1" open "$2/invoices"
"$1" fill "#month" "$3"
"$1" click "#search"
"$1" wait .result
"$1" download "#attachment" "$4/$3.pdf"
"$1" download "#inline" "$4/$3-inline.pdf"
EOF

is "fox tells its own version" "$(f --version)" "fox $(sed -n 's/^version = "\(.*\)"/\1/p' "$(dirname "$0")/../Cargo.toml")"
is "and its own help" "$(f handoff --help | head -1 | cut -c1-22 | xargs)" "fox [--session <name>]"
f get url >"$work/out" 2>&1 && fail "a command without a page started a browser"
is "a command without a page says so" "$(grep -c 'no open page' "$work/out")" 1
is "help needs no page" "$(f click --help | grep -c '^Usage')" 1
refused "a browser of somebody else" f connect 9222
f read "$url/login" >/dev/null
is "read leaves nothing running" "$(f status)" "no browser is open"
f open "$url/login" >/dev/null 2>"$work/err"
is "no noise about the start" "$(cat "$work/err")" ""
refused "a browser of somebody else, in a batch" f batch --bail "connect 9222"
grep -q 'there is no connect' "$work/out" || fail "connect was refused for another reason: $(cat "$work/out")"
f fill "#user" tester >/dev/null
f click "#signin" >/dev/null
f wait "#month" >/dev/null
f take >/dev/null
human_returns default
f close >/dev/null

for month in 2026-11 2026-12; do
  timeout 60 bash "$work/invoice.sh" "$fox" "$url" "$month" "$work" >/dev/null
  is "script $month, attachment" "$(sum "$work/$month.pdf")" "$want"
  is "script $month, PDF that opens in the tab" "$(sum "$work/$month-inline.pdf")" "$want"
done

is "the key is private" "$(stat -c '%a %s' "$work/.config/fox/key")" "600 32"
f download-url "$url/inline" "$work/direct.pdf" >/dev/null
is "a file by its address, with the login" "$(sum "$work/direct.pdf")" "$want"
f open "$url/inline" >"$work/out" 2>&1 && fail "a file opened as a page"
is "a file is not a page, and fox says what to do" "$(grep -c 'fox download-url' "$work/out")" 1
f open "data:text/html,<a id=x href='data:text/csv,no' download=x>x</a>" >/dev/null
refused "something else than a PDF" f download "#x" "$work/no.pdf"
[ ! -e "$work/no.pdf" ] || fail "the wrong file was kept"
[ ! -e "$work/Downloads" ] || fail "a file was dropped into the home directory"
refused "the cookies of no browser" f --session none cookies get
refused "an address without http" f download-url file:///etc/passwd "$work/passwd"
f open 'data:text/html,<p id=p></p><script>p.textContent = "a\x1b]52;c;eA==\x07b\x9bc"</script>' >/dev/null
is "a page cannot control the terminal" "$(f get text "#p" | od -An -c | tr -d ' \n')" 'a]52;c;eA==bc\n'
printf '{"json": true}' >"$work/agent-browser.json"
f open 'data:text/html,<input id=d type=date>' >/dev/null
(cd "$work" && f fill "#d" 2026-12-31 >/dev/null)
is "a project's settings do not change what fox reads" "$(f get value "#d")" 2026-12-31
# Settings that start a browser differ here, and agent-browser would start it again with an empty page.
printf '{"userAgent": "x", "colorScheme": "dark"}' >"$work/agent-browser.json"
f eval 'window.kept = "here"' >/dev/null
(cd "$work" && f status >/dev/null && f take >/dev/null && human_returns default)
is "status, take and return leave the page alone anywhere" "$(f eval 'window.kept')" '"here"'
rm "$work/agent-browser.json"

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
refused "an unknown input mode" f --input-mode humna get url
refused "an unknown engine" f --engine nope open "$url/invoices"
f --engine chrome open "$url/invoices" >/dev/null
is "back on chrome, login kept" "$(f get title)" Invoices
is "chrome is used" "$(agent)" false

# Input like a person: a pointer path and uneven letters.
f open 'data:text/html,<input id=t value=old><input id=d type=date><textarea id=a></textarea>
  <button id=b style="position:absolute;left:600px;top:400px">x</button><script>
  moves = 0; at = []; b.onclick = () => done = moves; onmousemove = () => moves++;
  t.oninput = () => at.push(performance.now())</script>' >/dev/null
f click "#b" >/dev/null
is "the pointer travels to a click" "$(f eval "done > 10")" true
text='Žluťoučký "kůň" \ --x'
f fill "#t" "$text" >/dev/null
is "typed text" "$(f get value "#t")" "$text"
is "letters come one by one, unevenly" "$(f eval "new Set(at.slice(1).map((t, i) => Math.round((t - at[i]) / 10))).size > 3 && at.length >= ${#text}")" true
f type "#t" -- --engine >/dev/null
is "type adds text, also text like a flag" "$(f get value "#t")" "$text--engine"
f fill "#d" 2026-12-26 >/dev/null
is "a date field" "$(f get value "#d")" 2026-12-26
f fill "#a" $'two\nlines' >/dev/null
is "text with more lines" "$(f get value "#a")" $'two\nlines'
refused "typing into a missing field" f fill "#none" x
f --input-mode instant click "#b" >/dev/null
f --engine lightpanda open "$url/invoices" >/dev/null
f quit >/dev/null
f open "$url/invoices" >/dev/null
is "quit forgets the engine too" "$(agent)" false
f --session light --engine lightpanda open "$url/login" >/dev/null
light=$(pgrep -f "lightpanda.*serve" | while read -r pid; do grep -qzF "$work" "/proc/$pid/environ" 2>/dev/null && echo "$pid"; done | head -1)
is "lightpanda sends no telemetry" "$(tr '\0' '\n' <"/proc/$light/environ" | grep TELEMETRY)" LIGHTPANDA_DISABLE_TELEMETRY=true
f --session light close >/dev/null
# A program that only names the profile is not a browser.
bash -c 'sleep 60; : "$0"' "--user-data-dir=$work/.local/share/fox/other/profile" >/dev/null 2>&1 &
innocent=$!
f --session other open about:blank >/dev/null
f --session other close >/dev/null
kill "$innocent" || fail "a program that only names the profile was killed"
echo "ok   only browsers are stopped"
nonce=$(f get text "#nonce")

# A foreign program on the port of the live page.
"$fixture" -addr 127.0.0.1:4848 >/dev/null 2>&1 &
squatter=$!
until curl -s http://127.0.0.1:4848/login >/dev/null; do sleep 0.05; done
f take >"$work/out" 2>&1 && fail "take did not notice another program on its port"
is "take notices another program on its port" "$(grep -c 'another program uses port 4848' "$work/out")" 1
kill "$squatter"
human_returns default

cat >"$work/loop.sh" <<'EOF'
set -euo pipefail
for i in $(seq 1 1000); do "$1" fill "#note" "agent $i" >/dev/null; echo "$i"; done
EOF
bash "$work/loop.sh" "$fox" >"$work/steps" 2>"$work/loop.err" &
loop=$!
timeout 20 bash -c "until [ \$(wc -l <'$work/steps') -ge 3 ]; do sleep 0.05; done"
f take >"$work/taken"
if wait "$loop"; then fail "the script ran on during takeover"; fi
grep -qE 'a human has control|denied by policy' "$work/loop.err" || fail "the script stopped for another reason: $(cat "$work/loop.err")"
echo "ok   running script stopped"
for command in 'fill #note x' 'get value #note' snapshot screenshot 'eval 1' close return 'dashboard stop' \
  '--headed get url' '--engine lightpanda get url' '--action-policy=/dev/null get url'; do
  # shellcheck disable=SC2086
  refused "locked: $command" f $command
  grep -qE 'a human has control|is set by fox|only a human' "$work/out" || fail "$command was refused for another reason: $(cat "$work/out")"
done
refused "locked: close --all from another session" f --session other close --all
refused "locked: dashboard stop from another session" f --session other dashboard stop
refused "locked: batch from another session" f --session other batch "close --all"
refused "locked: the live page from another session" f --session other open http://localhost:4848
is "agent-browser itself refuses to read" "$(agent-browser --session default get value "#note" 2>&1 | grep -c 'denied by policy')" 1
curl -sf "$(address_of "$work/taken")" >/dev/null || fail "no live page"
human_returns default
if curl -s http://localhost:4848 >/dev/null; then fail "the live page is still served"; fi
f fill "#note" back >/dev/null
FOX_NOTIFY="printf '%s|%s' \"\$1\" \"\$2\" >'$work/own'; exit 3" "$fox" --session own handoff "it's here" 1 >"$work/out" 2>&1 &
loop=$!
until_in "Press Done there" "$work/own"
is "an own command gets the message" "$(head -1 "$work/own" | sed 's/[0-9a-f]\{32\}/key/')" "it's here|http://localhost:4848/key/"
until_in "nobody was notified: FOX_NOTIFY" "$work/out"
if wait "$loop"; then fail "a handoff nobody answered reported success"; fi
loop=
is "a handoff ends after its minutes" "$(grep -c 'nobody gave the page back in time' "$work/out")" 1
is "and leaves nothing" "$(f status | grep -c own || true)" 0
is "agent works after return" "$(f get value "#note")" back
is "same page all along" "$(f get text "#nonce")" "$nonce"

# A caller such as cron has another folder for the sockets.
XDG_RUNTIME_DIR=$work/cron f --session cron open about:blank >/dev/null
f close --all --help >/dev/null
is "asking for help closes nothing" "$(f status | grep -c '^cron ')" 1
# A browser that fox did not start, in a folder that is left over.
mkdir "$work/.local/share/fox/foreign"
agent-browser --session foreign open about:blank >/dev/null 2>&1
f close --all >/dev/null
is "close --all closes every session" "$(f status)" "no browser is open"
