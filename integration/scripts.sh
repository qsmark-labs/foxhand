#!/usr/bin/env bash
# Usage: integration/scripts.sh <fox> <fixture>. Runs Rhai scripts, one with a login done through the live view.
source "$(dirname "$0")/lib.sh"
script=$(realpath "$(dirname "$0")/../examples/papers.rhai")
cleanup() {
  human_returns papers || true
  fox --session papers close >/dev/null 2>&1 || true
  human_returns loop || true
  fox --session loop close >/dev/null 2>&1 || true
  agent-browser --session human close >/dev/null 2>&1 || true
  kill "$site" ${run:+"$run"} 2>/dev/null || true
  wait || true
  rm -rf "$work"
}
trap cleanup EXIT

cat >"$work/api.rhai" <<'EOF'
let page = open(`${args[0]}/login`, "lightpanda");
page.fill("#user", "tester");
page.click("#signin");
page.wait("#month");
open(`${args[0]}/invoices`, "chrome");
page.fill("#month", args[1]);
page.click("#search");
page.wait(".result");
let seen = page.js("({n: [1, 2], text: document.querySelector('.result').textContent})");
print(`${page.title()} | ${page.text(".result")} | ${page.value("#month")} | ${seen.n[1] + 1} | ${seen.text}`);
print(page.run(["get", "count", "input"]));
try { page.click("#none"); } catch (error) { print("caught"); }
print(page.js("'tab\\t, \\b and \"quotes\"'").len());
for words in [["--session", "other", "get", "url"], ["--action-policy=x", "get", "url"]] {
    try { page.run(words); print("not refused"); } catch (error) { }
}
EOF
is "script calls, engine change with the login kept" "$(AGENT_BROWSER_SESSION=wrong fox --input-mode instant run "$work/api.rhai" "$url" --engine 2>/dev/null)" \
  "Invoices | Invoice --engine | --engine | 3 | Invoice --engine
2
caught
20"
browser_of() { pgrep -f "$work/.local/share/fox/$1/profile" >/dev/null; }
if browser_of api; then fail "the script left its browser running"; fi
echo "ok   the browser is closed at the end"

cat >"$work/loop.rhai" <<'EOF'
let page = open(args[0]);
for i in 0..1000 { try { page.title(); print(i); } catch (error) { print("swallowed"); } }
EOF
start_loop() {
  fox run "$work/loop.rhai" "$url/login" >"$work/steps" 2>"$work/loop.err" &
  run=$!
  until_in 2 "$work/steps"
}
start_loop
fox --session loop take >/dev/null
if wait "$run"; then fail "the script ran on during takeover"; fi
if grep -q swallowed "$work/steps"; then fail "catch swallowed the takeover"; fi
browser_of loop || fail "the script closed the browser of the human"
echo "ok   a takeover ends the script past catch, the page stays"
if fox run "$work/loop.rhai" "$url/login" 2>/dev/null; then fail "a script started during a takeover"; fi
grep -q 'a human has control' "$work/loop.err" || fail "the reason is missing: $(cat "$work/loop.err")"
echo "for i in 0..9 { try { open(args[0]).run(args[1].split(' ')); print(i); } catch { } }" >"$work/other.rhai"
is "a script cannot touch the human's page of another session" \
  "$(fox run "$work/other.rhai" "$url/login" 'dashboard stop' 2>/dev/null; fox run "$work/other.rhai" "$url/login" 'close --all' 2>/dev/null)" ""
human_returns loop
echo 'let page = open(args[0]); print("waiting"); page.wait(3000);' >"$work/slow.rhai"
fox --session loop run "$work/slow.rhai" "$url/login" >"$work/steps" 2>&1 &
run=$!
until_in waiting "$work/steps"
fox --session loop take >/dev/null &
taken=$!
until_in deny "$work/.local/share/fox/loop/policy.json"
kill "$run"
wait "$run" || true
wait "$taken"
browser_of loop || fail "a signal closed the page a human had taken"
if fox --session loop get url >/dev/null 2>&1; then fail "a signal ended the takeover"; fi
echo "ok   a signal does not end a takeover"
human_returns loop

start_loop
if fox run "$work/loop.rhai" "$url/login" 2>/dev/null; then fail "two scripts shared a session"; fi
if fox --engine lightpanda run "$work/loop.rhai" "$url/login" 2>/dev/null; then fail "two scripts shared a session"; fi
browser_of loop || fail "a refused script closed the browser of the running one"
echo "ok   a second script on the session is refused"
kill "$run"
if wait "$run"; then fail "a stopped script reported success"; fi
if browser_of loop; then fail "a stopped script left its browser running"; fi
echo "ok   a stopped script closes its browser"
echo 'open(args[0]).handoff("wait"); print("went on");' >"$work/wait.rhai"
fox --session loop run "$work/wait.rhai" "$url/login" >"$work/steps" 2>&1 &
run=$!
until_in "^--app-name.*wait" "$work/notes"
kill "$run"
if wait "$run"; then fail "a handoff stopped by a signal reported success"; fi
if browser_of loop || curl -sf http://localhost:4848 >/dev/null; then fail "a stopped handoff left something running"; fi
fox --session loop open about:blank >/dev/null 2>&1 || fail "a stopped handoff left the session locked"
fox --session loop close >/dev/null 2>&1
echo "ok   a stopped handoff cleans up"
fox --session loop open "$url/login" >/dev/null 2>&1
fox --session loop handoff "from a shell" >/dev/null 2>&1 &
run=$!
until_in "from a shell" "$work/notes"
kill "$run"
wait "$run" || true
if browser_of loop; then fail "a stopped shell handoff left its browser running"; fi
fox --session loop open about:blank >/dev/null 2>&1 || fail "a stopped shell handoff left the session locked"
fox --session loop close >/dev/null 2>&1
echo "ok   a stopped shell handoff cleans up"
(fox run "$work/loop.rhai" "$url/login" 2>/dev/null || true) | head -1 >/dev/null
if browser_of loop; then fail "a closed output left the browser running"; fi
echo "ok   a closed output ends the script and its browser"

start_loop
kill -9 "$run"
wait "$run" 2>/dev/null || true
browser_of loop || fail "the browser of a killed script is gone before the check"
fox --session next open about:blank >/dev/null 2>"$work/err"
fox --session next close >/dev/null
if browser_of loop; then fail "the browser of a killed script runs on"; fi
is "the browser of a killed script is closed by name" "$(grep -c "session 'loop', left by a killed script" "$work/err")" 1

printf 'file\turl\tbefore\tbutton\n' >"$work/list.tsv"
for kind in attachment covered tab member-1 member-2 broken; do
  printf '%s.pdf\t%s/paper/%s\t#accept\t#pdf\n' "$kind" "$url" "$kind"
done >>"$work/list.tsv"
printf 'direct.pdf\t%s/public-inline\t\t\n' "$url" >>"$work/list.tsv"
if "$script" "$work/list.tsv" "$work/alone" 0 >"$work/log" 2>&1; then fail "missing papers were not reported"; fi
is "a run without a person asks nobody" "$(cd "$work/alone" && echo *.pdf) $(grep -c "did not give" "$work/notes" || true)" \
  "attachment.pdf covered.pdf direct.pdf tab.pdf 0"

printf 'file\turl\tbefore\tbutton\n../escape.pdf\t%s/paper/attachment\t\t#pdf\n' "$url" >"$work/bad.tsv"
printf 'file\turl\tbefore\tbutton\na.pdf\tx\t\ty\na.pdf\tx\t\ty\n' >"$work/twice.tsv"
printf 'file\turl\tbefore\tbutton\n\tx\t\ty\n' >"$work/empty.tsv"
printf 'file\turl\tbefore\tbutton\na.pdf\tdoi.org/10.1000/x\t\ty\n' >"$work/url.tsv"
for list in twice empty url; do
  if "$script" "$work/$list.tsv" "$work/out" >/dev/null 2>&1; then fail "the $list list was accepted"; fi
done
if "$script" "$work/bad.tsv" "$work/out" 2>/dev/null; then fail "a name outside the directory was accepted"; fi
[ ! -e "$work/escape.pdf" ] || fail "a file was written outside the directory"
echo "ok   a name outside the directory is refused"

"$script" "$work/list.tsv" "$work/out" >"$work/log" 2>&1 &
run=$!
until_in "did not give" "$work/notes"
is "public papers came without a human" "$(cd "$work/out" && echo *.pdf)" "attachment.pdf covered.pdf direct.pdf tab.pdf"
if fox --session papers get text body 2>/dev/null; then fail "the agent can read during the handoff"; fi
if fox --session papers return 2>/dev/null; then fail "the agent can end the handoff"; fi

# The human: a click sent from the live page, over the same socket the live page uses.
curl -sSf --retry 20 --retry-connrefused --retry-delay 1 http://localhost:4848 >/dev/null
viewer() { AGENT_BROWSER_SESSION=human agent-browser "$@"; }
viewer open http://localhost:4848 >/dev/null 2>&1
viewer eval "(async () => {
  const {port} = (await (await fetch('/api/sessions')).json()).find((s) => s.session === 'papers');
  const socket = new WebSocket('/api/session/' + port + '/stream');
  await new Promise((done, bad) => { socket.onopen = done; socket.onerror = () => bad(new Error('socket')); });
  for (const eventType of ['mousePressed', 'mouseReleased'])
    socket.send(JSON.stringify({type: 'input_mouse', eventType, button: 'left', clickCount: 1, x: 20, y: 20}));
  await new Promise((done) => setTimeout(done, 500));
})()" >"$work/human" 2>&1 || fail "the live page: $(cat "$work/human")"
kill -0 "$run" || fail "the script did not wait for the human"
human_returns papers

if wait "$run"; then fail "the script hid the broken paper"; fi
for file in attachment covered tab member-1 member-2; do
  is "$file" "$(sum "$work/out/$file.pdf")" "$want"
done
is "one handoff for the site" "$(grep -c "did not give" "$work/notes")" 1
grep -q '^fox: .*missing: .*broken.pdf' "$work/log" || fail "the broken paper is not named: $(cat "$work/log")"
is "summary" "$(grep " papers are in " "$work/log")" "6 of 7 papers are in $work/out"
run=
