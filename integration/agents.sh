#!/usr/bin/env bash
# Usage: integration/agents.sh <fox> <fixture>. Agents and scripts side by side, their shared login, status and doctor.
source "$(dirname "$0")/lib.sh"
data=$work/.local/share/fox
cleanup() {
  for agent in one two three four five; do human_returns "agent-$agent" || true; as "$agent" close >/dev/null 2>&1 || true; done
  kill "$site" ${run:+"$run"} 2>/dev/null || true
  wait || true
  rm -rf "$work"
}
trap cleanup EXIT
# The session name comes from the id that Claude Code gives to its commands.
as() { CLAUDE_CODE_SESSION_ID=$1-rest timeout 60 "$fox" "${@:2}"; }

is "status without a browser" "$("$fox" status)" "no browser is open"
as one open "$url/login" >/dev/null
as two open "$url/login?two" >/dev/null
is "each agent has its own page" "$(as one get url) $(as two get url)" "$url/login $url/login?two"
"$fox" status >"$work/status"
is "status lists both" "$(grep -cE '^agent-(one|two) +chrome +[1-9][0-9]+ MB +agent +http' "$work/status")" 2

# Both log in at once, each to another site: localhost and 127.0.0.1 share no cookies.
other=${url/127.0.0.1/localhost}
as two open "$other/login" >/dev/null
for agent in one two; do
  as "$agent" fill "#user" tester >/dev/null
  as "$agent" click "#signin" >/dev/null
  as "$agent" wait "#month" >/dev/null
  as "$agent" take >/dev/null
done
"$fox" status >"$work/status"
is "status says how to give a page back" "$(grep -c 'waits for you: .*http://localhost:4848/[0-9a-f]*/' "$work/status")" 2
is "the started logins are private" "$(stat -c %a "$work/.agent-browser/sessions")" 700
human_returns agent-one
human_returns agent-two
as one close >/dev/null
as two close >/dev/null
is "a closed browser leaves only the encrypted logins" "$(cd "$data" && echo *)" "live.lock logins.enc logins.lock"
if grep -qaE 'cookies|session|127\.0\.0\.1' "$data/logins.enc"; then fail "the logins are readable"; fi
echo "ok   the logins are not readable"
as three open "$url/invoices" >/dev/null
"$fox" doctor >"$work/doctor" 2>&1 || true
is "doctor names the kept sites" "$(grep -c '^ok    kept logins: 127.0.0.1, localhost' "$work/doctor")" 1
is "another agent has the first login" "$(as three get title)" Invoices
as three open "$other/invoices" >/dev/null
is "and the second one" "$(as three get title)" Invoices
as three cookies clear >/dev/null
as three close >/dev/null
as three open "$url/invoices" >/dev/null
is "an agent cannot lose a shared login" "$(as three get title)" Invoices
is "no readable login stays outside either" "$(find "$work/.agent-browser" -name "*.json*" | wc -l)" 1
mkdir "$work/cron"
XDG_RUNTIME_DIR=$work/cron as four open "$url/login" >/dev/null 2>"$work/err"
is "a caller with another environment leaves the others alone" "$(as three get title) $(grep -c removing "$work/err" || true)" "Invoices 0"
is "and its browser is still found" "$(as four get url)" "$url/login"
as four close >/dev/null
kill -9 "$(cat "$XDG_RUNTIME_DIR/agent-browser/agent-three.pid")"
as four close >/dev/null
as four open "$url/invoices" >/dev/null 2>"$work/err"
is "a crashed session is removed by name" "$(grep -c 'removing .*agent-three, left by a crashed run' "$work/err")" 1
if pgrep -f "$data/agent-three/" >/dev/null; then fail "the browser of a crashed session runs on"; fi
echo "ok   and its browser is stopped"
as four close >/dev/null

# An older session that holds a stale cookie of a site must not write over a newer login there.
as one open "$url/login" >/dev/null
as two open "$url/login" >/dev/null
as one cookies set session fresh --url "$url" >/dev/null
as two cookies set session stale --url "$url" >/dev/null
as two open "$other/login" >/dev/null
for agent in one two; do as "$agent" take >/dev/null; human_returns "agent-$agent"; as "$agent" close >/dev/null; done
as one open "$url/login" >/dev/null
is "a newer login of another site stays" "$(as one cookies get --json | jq -r --arg host 127.0.0.1 '.data.cookies[] | select(.name == "session" and .domain == $host) | .value')" fresh
as one close >/dev/null

# A human signs out, and forgets a site.
kept() { as five open "$1/invoices" >/dev/null 2>&1; as five get text body | grep -c 'login required' || true; as five close >/dev/null; }
is "both sites are kept" "$(kept "$url") $(kept "$other")" "0 0"
as five open "$url/invoices" >/dev/null
as five cookies clear >/dev/null
as five take >/dev/null
is "return names the site" "$(human --session agent-five return | tr -d '\r' | tail -1)" "Kept for all sessions: 127.0.0.1"
as five close >/dev/null
is "signing out counts for all, on that site only" "$(kept "$url") $(kept "$other")" "1 0"
if "$fox" forget localhost 2>/dev/null; then fail "an agent can forget a login"; fi
is "forget names what is gone" "$(human forget localhost | tr -d '\r' | head -1)" "Forgotten: localhost"
is "a forgotten login is gone" "$(kept "$other")" 1
if human forget localhost >/dev/null; then fail "nothing was forgotten without a word"; fi

as five open "$url/login" >/dev/null
for step in "set later yes --url $url" clear; do
  # shellcheck disable=SC2086
  as five cookies $step >/dev/null
  as five take >/dev/null
  human_returns agent-five
done
as five close >/dev/null
as five open "$url/login" >/dev/null
is "a login made and ended in one browser is gone" "$(as five cookies get | grep -c later || true)" 0
as one open "$url/login" >/dev/null
as one fill "#user" tester >/dev/null
as one click "#signin" >/dev/null
as one wait "#month" >/dev/null
as one take >/dev/null
human_returns agent-one
as one close >/dev/null
as five close >/dev/null

cat >"$work/many.rhai" <<'EOF'
let seen = parallel([3, 1, 2, 4], 2, |page, number| {
    page.open(`${args[0]}/invoices`);
    `${number} ${page.title()}`
});
print(seen);
try {
    parallel([1, 2, 3, 4], 2, |page, number| { if number % 2 == 1 { throw "odd"; } append(args[1], `${number}`); });
} catch (error) { print(error); }
try { parallel([1], 0, |page, number| number); } catch (error) { print(error); }
EOF
is "parallel keeps the order and reports every error" "$("$fox" run "$work/many.rhai" "$url" "$work/new/even.txt" | sed 's/ (line.*//; s/Runtime error: //')" \
  '["3 Invoices", "1 Invoices", "2 Invoices", "4 Invoices"]
2 of 4 failed:
1: odd
3: odd
parallel needs at least 1 browser'
is "the other items ran and kept their lines" "$(sort "$work/new/even.txt" | xargs)" "2 4"
is "parallel leaves nothing" "$(cd "$data" && echo *)" "live.lock logins.enc logins.lock"

echo 'parallel([1, 2, 3], 3, |page, n| { page.open(args[0]); print("up"); page.wait(3000); });' >"$work/stop.rhai"
"$fox" run "$work/stop.rhai" "$url/login" >"$work/steps" 2>&1 &
run=$!
until_in up "$work/steps"
kill "$run"
if timeout 40 tail --pid="$run" -f /dev/null; then :; else fail "a stopped parallel script ran on"; fi
if wait "$run"; then fail "a stopped parallel script reported success"; fi
run=
is "a stopped parallel script leaves nothing" "$(cd "$data" && echo *)" "live.lock logins.enc logins.lock"

as one open "$url/login" >/dev/null
as one take >/dev/null
kill -9 "$(cat "$XDG_RUNTIME_DIR/agent-browser/agent-one.pid")"
if as one open "$url/login" 2>"$work/err" >/dev/null; then fail "a crash opened the lock"; fi
is "a crash does not open the lock" "$(grep -c 'a human has control' "$work/err")" 1
if human_returns agent-one; then fail "a login lost in a crash was not reported"; fi
is "return cleans up after the crash" "$(cd "$data" && echo *)" "live.lock logins.enc logins.lock"

# Without the key nothing is written over the old logins, and the login still works in the open browser.
as one open "$url/login" >/dev/null
as one take >/dev/null
mv "$work/.config/fox/key" "$work/nokey"
script -qec "$fox --session agent-one return" /dev/null >"$work/out" 2>&1 && fail "a lost login was not reported"
grep -q 'fox/key.*To start without them, delete' "$work/out" || fail "the fix is not named: $(cat "$work/out")"
is "the agent goes on" "$(as one get url)" "$url/login"
as one close >/dev/null
if as one open "$url/login" 2>"$work/err" >/dev/null; then fail "kept logins were skipped without a word"; fi
echo "ok   kept logins without their key are an error"
"$fox" doctor >"$work/doctor" 2>&1 && fail "doctor passed without a key"
# It tries the engines without the kept logins.
is "doctor names the missing key" "$(grep -c ^FAIL "$work/doctor") $(grep -c "^FAIL.*fox/key" "$work/doctor")" "1 1"
mv "$work/nokey" "$work/.config/fox/key"
"$fox" doctor >"$work/doctor" 2>&1 || fail "doctor: $(cat "$work/doctor")"
is "doctor" "$(grep -c '^ok' "$work/doctor")" 5
