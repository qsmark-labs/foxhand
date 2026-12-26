#!/usr/bin/env bash
# Usage: integration/papers.sh <fox> <fixture>. Runs examples/papers.sh, with a login done through the live view.
set -euo pipefail
fox=$(realpath "$1") fixture=$(realpath "$2") script=$(realpath "$(dirname "$0")/../examples/papers.sh")
work=$(mktemp -d)
unset DISPLAY WAYLAND_DISPLAY XDG_DATA_HOME AGENT_BROWSER_SESSION
mkdir "$work/bin"
ln -s "$fox" "$work/bin/fox"
# Records the desktop notification instead of showing it.
printf '#!/bin/sh\necho "$@" >>"%s/notes"\n' "$work" >"$work/bin/notify-send"
chmod +x "$work/bin/notify-send"
export HOME=$work PATH=$work/bin:$PATH
fail() { echo "FAIL $*" >&2; exit 1; }
is() { [ "$2" = "$3" ] || fail "$1: got '$2', want '$3'"; echo "ok   $1"; }
paper() { fox --session papers "$@" 2>/dev/null; }

"$fixture" >"$work/fixture.log" 2>&1 &
site=$!
cleanup() {
  fox --session papers return >/dev/null 2>&1 || true
  fox --session papers close >/dev/null 2>&1 || true
  fox --session human close >/dev/null 2>&1 || true
  kill "$site" ${run:+"$run"} 2>/dev/null || true
  wait || true
  rm -rf "$work"
}
trap cleanup EXIT
timeout 10 bash -c "until grep -q sha256 '$work/fixture.log'; do sleep 0.05; done"
url=$(sed -n 's/^url=\([^ ]*\).*/\1/p' "$work/fixture.log")
want=$(sed -n 's/.*sha256=//p' "$work/fixture.log")

for kind in attachment tab member-1 member-2 broken; do
  printf '%s.pdf\t%s/paper/%s\t#pdf\n' "$kind" "$url" "$kind"
done >"$work/list.tsv"

printf '../escape.pdf\t%s/paper/attachment\t#pdf\n' "$url" >"$work/bad.tsv"
if "$script" "$work/bad.tsv" "$work/out" 2>/dev/null; then fail "a name outside the directory was accepted"; fi
[ ! -e "$work/escape.pdf" ] || fail "a file was written outside the directory"
echo "ok   a name outside the directory is refused"

"$script" "$work/list.tsv" "$work/out" >"$work/log" 2>&1 &
run=$!
timeout 80 bash -c "until grep -qs 'did not give' '$work/notes'; do sleep 0.1; done" || fail "no handoff: $(cat "$work/log")"
is "public papers came without a human" "$(cd "$work/out" && echo *.pdf)" "attachment.pdf tab.pdf"
if paper click "#signin"; then fail "the script side can act during the handoff"; fi

# The human: a click sent from the live page, over the same socket the live page uses.
curl -sSf --retry 20 --retry-connrefused --retry-delay 1 http://localhost:4848 >/dev/null
box=$(paper get box "#signin" --json | jq -c '.data | {x: (.x + .width / 2), y: (.y + .height / 2)}')
fox --session human open http://localhost:4848 >/dev/null 2>&1
fox --session human eval "(async () => {
  const {port} = (await (await fetch('/api/sessions')).json()).find((s) => s.session === 'papers');
  const socket = new WebSocket('/api/session/' + port + '/stream');
  await new Promise((done, bad) => { socket.onopen = done; socket.onerror = () => bad(new Error('socket')); });
  for (const eventType of ['mousePressed', 'mouseReleased'])
    socket.send(JSON.stringify({type: 'input_mouse', eventType, button: 'left', clickCount: 1, ...$box}));
  await new Promise((done) => setTimeout(done, 500));
})()" >"$work/human" 2>&1 || fail "the live page: $(cat "$work/human")"
is "the human signed in through the live view" "$(paper get title)" Invoices
kill -0 "$run" || fail "the script did not wait for the human"
fox --session papers return >/dev/null

if wait "$run"; then fail "the script hid the broken paper"; fi
for file in attachment tab member-1 member-2; do
  is "$file" "$(sha256sum "$work/out/$file.pdf" | cut -d' ' -f1)" "$want"
done
is "one handoff for the site" "$(grep -c "did not give" "$work/notes")" 1
grep -q '^FAILED broken.pdf' "$work/log" || fail "the broken paper is not named: $(cat "$work/log")"
is "summary" "$(tail -1 "$work/log")" "4 of 5 papers are in $work/out"
run=
