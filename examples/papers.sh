#!/usr/bin/env bash
# Usage: papers.sh <list.tsv> <directory>
# Downloads one PDF per line of the list: file name, page URL, selector of the download button (tabs between).
# Runs alone first. Then it asks a human once per site that failed, and tries that site again.
# Run it again to continue: files that are already there are skipped.
set -euo pipefail
list=$1 dir=$2
export AGENT_BROWSER_SESSION=papers
mapfile -t papers < <(grep -v '^[[:space:]]*$' "$list")
# The names may come from web pages, so none may point outside the directory.
for paper in "${papers[@]}"; do
  case ${paper%%$'\t'*} in
  '' | . | .. | */*) echo "bad file name in: $paper" >&2; exit 1 ;;
  esac
done
mkdir -p "$dir"
# Fails here when a human still has the session of an earlier run.
fox close >/dev/null
new=$(mktemp -d "$dir/.new.XXXXXX")
# The return matters after Ctrl-C during a handoff.
trap 'rm -rf "$new"; fox return >/dev/null 2>&1; fox close >/dev/null 2>&1' EXIT

download() { # file, url, button
  fox open "$2" >/dev/null 2>&1 && fox download "$3" "$new/pdf" >/dev/null 2>&1 &&
    [ "$(head -c 5 "$new/pdf")" = "%PDF-" ] && mv -fT -- "$new/pdf" "$dir/$1" && echo "saved  $1"
}
site() { cut -d/ -f3 <<<"$1"; }

failed=()
for paper in "${papers[@]}"; do
  IFS=$'\t' read -r file url button <<<"$paper"
  [ -e "$dir/$file" ] || download "$file" "$url" "$button" || { echo "later  $file"; failed+=("$paper"); }
done

declare -A asked
missing=0
for paper in ${failed[@]+"${failed[@]}"}; do
  IFS=$'\t' read -r file url button <<<"$paper"
  if [ -z "${asked[$(site "$url")]:-}" ]; then
    asked[$(site "$url")]=1
    fox open "$url" >/dev/null 2>&1 || true
    fox handoff "$(site "$url") did not give $file. Sign in there if it asks."
  fi
  download "$file" "$url" "$button" || { echo "FAILED $file $url"; missing=$((missing + 1)); }
done
echo "$((${#papers[@]} - missing)) of ${#papers[@]} papers are in $dir"
[ "$missing" -eq 0 ]
