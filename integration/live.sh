#!/usr/bin/env bash
# Usage: integration/live.sh <fox> <fixture>. A human works on the live page: a second browser with a real mouse and keyboard.
source "$(dirname "$0")/lib.sh"
cleanup() {
  human_returns default || true
  human_returns second || true
  human_returns framed || true
  "$fox" close --all >/dev/null 2>&1 || true
  viewer close >/dev/null 2>&1 || true
  finish
}
trap cleanup EXIT
f() { timeout 60 "$fox" "$@"; }
viewer() { AGENT_BROWSER_SESSION=viewer timeout 40 agent-browser "$@" 2>/dev/null; }
code() { curl -s -o /dev/null -w '%{http_code}' "$@"; }
# Where a point of the page is in the window of the human.
click() {
  local at
  at=$(viewer eval "(() => { const box = screen_.getBoundingClientRect(); return Math.round(box.left + $1 * box.width / screen_.width) + ' ' + Math.round(box.top + $2 * box.height / screen_.height); })()" | tr -d '"')
  # shellcheck disable=SC2086
  viewer mouse move $at >/dev/null
  viewer mouse down >/dev/null
  viewer mouse up >/dev/null
}
# The agent cannot read during a takeover, so the test asks the site what arrived.
sees() { timeout 20 bash -c 'until curl -s "$0/seen" | grep -qxF -- "$1"; do sleep 0.1; done' "$url" "$1" || fail "$2: the site saw '$(curl -s "$url/seen")', not '$1'"; echo "ok   $2"; }

f open "$url/form" >/dev/null
f take >"$work/taken"
page=$(address_of "$work/taken")
is "take prints a secret address" "${#page}" 55
is "status shows it too" "$(f status | grep -c "$page")" 1
is "without the secret there is nothing" "$(code http://localhost:4848/) $(code http://localhost:4848/00000000000000000000000000000000/)" "404 404"
is "only a few orders are known" "$(code -d 'eval 1' "${page}do") $(code -d 'open --help' "${page}do")" "500 500"

viewer open "$page" >/dev/null
viewer eval "globalThis.screen_ = document.getElementById('screen'); 1" >/dev/null
viewer wait 1500 >/dev/null
is "the human sees the page of the agent" "$(viewer eval "(() => { const c = screen_.getContext('2d').getImageData(1000, 600, 1, 1).data; return c[0] < 9 && c[2] < 9 && Math.abs(c[1] - 128) < 9; })()")" true
click 100 30
viewer keyboard type 'Ab 1@' >/dev/null
sees 'Ab 1@' "a real keyboard types"
viewer press Backspace >/dev/null
sees 'Ab 1' "and its other keys work"
# The keyboard of a phone changes the text and sends no keys.
viewer eval "(() => { const keys = document.getElementById('keys'); keys.focus();
  const put = (text) => { keys.value = text; keys.dispatchEvent(new InputEvent('input')); };
  const start = keys.value; put(start + 'žluť'); put(start + 'žlu'); put(start + 'žlutý'); put(start + 'žlut'); return 1; })()" >/dev/null
sees 'Ab 1žlut' "the keyboard of a phone types, corrects and deletes"
viewer eval "(() => { const keys = document.getElementById('keys'); const start = keys.value;
  const put = (text) => { keys.value = text; keys.dispatchEvent(new InputEvent('input')); };
  put(start + '😀'); put(start); return 1; })()" >/dev/null
viewer eval "type('!')" >/dev/null
sees 'Ab 1žlut!' "an emoji is one letter"
viewer eval "(() => { const data = new DataTransfer(); data.setData('text', 'x y');
  document.getElementById('keys').dispatchEvent(new ClipboardEvent('paste', {clipboardData: data, cancelable: true})); return 1; })()" >/dev/null
sees 'Ab 1žlut!x y' "pasting works"
click 100 90
sees clicked "a click arrives"
viewer eval "(async () => { const box = screen_.getBoundingClientRect(); const go = (type, y) => screen_.dispatchEvent(new PointerEvent(type, {pointerId: 7, pointerType: 'touch', clientX: box.left + 100, clientY: box.top + y, bubbles: true}));
  go('pointerdown', 300); for (let y = 280; y > 40; y -= 20) { go('pointermove', y); await new Promise((r) => setTimeout(r, 20)); } go('pointerup', 40); return 1; })()" >/dev/null
sees scrolled "a finger scrolls"


# A finger that taps. The human sees the keyboard when the hidden field has the focus.
tap() {
  viewer eval "(async () => { const box = screen_.getBoundingClientRect();
    const at = {bubbles: true, cancelable: true, clientX: box.left + $1 * box.width / screen_.width, clientY: box.top + $2 * box.height / screen_.height};
    screen_.dispatchEvent(new PointerEvent('pointerdown', {pointerId: 8, pointerType: 'touch', ...at}));
    screen_.dispatchEvent(new PointerEvent('pointerup', {pointerId: 8, pointerType: 'touch', ...at}));
    for (const type of ['mousedown', 'mouseup', 'click']) screen_.dispatchEvent(new MouseEvent(type, at));
    await new Promise((done) => setTimeout(done, 1500));
    return document.activeElement.id === 'keys'; })()"
}
viewer eval "document.activeElement.blur(), order('open $url/form'), 1" >/dev/null
viewer wait 1500 >/dev/null
is "a tap into a text field opens the keyboard" "$(tap 100 30)" true
is "a tap beside it closes the keyboard" "$(tap 600 400)" false
is "a tap on a button opens none" "$(tap 100 90)" false

viewer eval "(() => { const a = document.getElementById('address'); a.focus(); a.value = '$url/login'; a.dispatchEvent(new KeyboardEvent('keydown', {key: 'Enter'})); return 1; })()" >/dev/null
until_address() { timeout 20 bash -c 'until [ "$(AGENT_BROWSER_SESSION=viewer agent-browser eval "document.activeElement.blur(), document.getElementById(\"address\").value" 2>/dev/null)" = "\"$0\"" ]; do sleep 0.2; done' "$1" || fail "$2"; echo "ok   $2"; }
until_address "$url/login" "the address bar opens a page"
viewer click '[data-do=back]' >/dev/null
until_address "$url/form" "back goes back"

# While a button works, its kind of command passes, so wait for its end.
viewer eval "(async () => { while (message.textContent === '…') await new Promise((done) => setTimeout(done, 50)); return 1; })()" >/dev/null
is "the agent cannot go to another page meanwhile" "$(agent-browser --session default open "$url/login" 2>&1 | grep -c 'denied by policy')" 1

# The agent works in a frame, and the human taps a field outside of it.
f --session framed open "$url/form" >/dev/null
f --session framed eval "const inner = document.createElement('iframe'); inner.id = 'inner'; inner.srcdoc = 'x'; document.body.append(inner); document.getElementById('text').focus()" >/dev/null
f --session framed frame '#inner' >/dev/null
f --session framed take >"$work/framed"
is "a field outside of the agent's frame counts" "$(curl -s -X POST "$(address_of "$work/framed")focus")" '"field"'
human_returns framed
f --session framed close >/dev/null

# Two humans at once, each on an own address.
f --session second open "$url/login" >/dev/null
f --session second take >"$work/second"
is "each session has its own address" "$(code "$(address_of "$work/second")ping") $([ "$(address_of "$work/second")" != "$page" ] && echo other)" "200 other"
human_returns second
is "giving one back ends only that one" "$(code "$(address_of "$work/second")ping") $(code "${page}ping")" "404 200"
f --session second close >/dev/null

# Done twice at once, and buttons after the browser died.
f --session twice open "$url/login" >/dev/null
f --session twice take >"$work/twice"
curl -s -X POST "$(address_of "$work/twice")return" >"$work/first" &
first=$!
curl -s -X POST "$(address_of "$work/twice")return" >"$work/last"
wait "$first"
is "Done twice at once gives back once" "$(cat "$work/first" "$work/last" | grep -c 'The agent has control')" 1
is "and the other one breaks nothing" "$(cat "$work/first" "$work/last" | grep -cE 'nobody took|was given back')" 1
f --session twice take >"$work/twice"
daemon=$(cat "$(find "$work" "${XDG_RUNTIME_DIR:-$work}" -name twice.pid 2>/dev/null | head -1)")
kill "$daemon"
timeout 20 bash -c 'while [ -e "/proc/$0/exe" ]; do sleep 0.1; done' "$daemon" || fail "the daemon did not end"
is "a button starts no new browser" "$(curl -s -d "open $url/form" "$(address_of "$work/twice")do")" "the browser is gone"
human_returns twice || true

viewer click '#done' >/dev/null
timeout 20 bash -c 'until AGENT_BROWSER_SESSION=viewer agent-browser get text "#over" 2>/dev/null | grep -q "The agent has control"; do sleep 0.2; done' || fail "Done says nothing: $(viewer get text '#over')"
echo "ok   Done gives the page back"
is "the agent goes on in the same page" "$(f get url)" "$url/form"
is_free "the port is free again"
is "nothing of fox runs on" "$(pgrep -fc 'fox serve-live-pages' || true)" 0

# A script waits for the button.
echo 'let page = open(args[0]); page.handoff("Press the button"); print("went on in " + page.url());' >"$work/wait.rhai"
"$fox" run "$work/wait.rhai" "$url/form" >"$work/out" 2>&1 &
run=$!
until_in "Press Done there" "$work/notes"
page=$(address_of "$work/notes")
is "the human reads what to do" "$(curl -s "$page" | grep -c 'Press the button</div>')" 1
is "Done answers" "$(curl -s -X POST "${page}return" | head -1)" "The agent has control of session 'wait'."
wait "$run" || fail "the script did not go on: $(cat "$work/out")"
is "a script goes on after Done" "$(tail -1 "$work/out")" "went on in $url/form"
is_free "the live page ends after the last Done"
