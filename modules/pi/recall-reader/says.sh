# shellcheck shell=bash
# Shows that the reader of one session's entries pi offers a machine
# for its node, run by its words as a node runs it, loads and says: a
# session's log as its header, each entry in the order written and one
# line that it is caught up; and a session with no log here as caught
# up with nothing. It wants each answer whole on stdout, an exit of 0
# and nothing on stderr, since a reader that can't load prints no line
# and says why there, and a node passes on only the lines. It runs with
# HOME alone, as nothing else names the logs' folder.
# Usage: says.sh WORD...
set -o errexit
set -o nounset
set -o pipefail

home=$(mktemp -d)
logs=$home/.pi/agent/sessions/a-folder
mkdir -p "$logs"
header='{"type":"session","version":3,"id":"tern","timestamp":"2026-01-01T00:00:00.000Z","cwd":"/"}'
person='{"role":"user","content":"where the harbour light stands"}'
model='{"role":"assistant","content":[{"type":"text","text":"on the far point"}]}'
first='{"type":"message","id":"e1","message":'$person'}'
second='{"type":"message","id":"e2","message":'$model'}'
printf '%s\n' "$header" "$first" "$second" >"$logs/2026-01-01T00-00-00_tern.jsonl"

# asked ASK ANSWER: the reader, asked ASK, says ANSWER and no more.
asked() {
  local errors status=0 said
  errors=$(mktemp)
  said=$(printf '%s\n' "$1" | env -i HOME="$home" "${reader[@]}" 2>"$errors") || status=$?
  if [ "$status" -ne 0 ] || [ "$said" != "$2" ] || [ -s "$errors" ]; then
    printf 'asked %s, the reader exited %s, saying:\n%s\nand on stderr:\n' \
      "$1" "$status" "$said" >&2
    cat "$errors" >&2
    exit 1
  fi
}

reader=("$@")
whole=$(printf '%s\n' \
  '{"type":"header","header":'"$header"'}' \
  '{"type":"entry","entry":'"$first"'}' \
  '{"type":"entry","entry":'"$second"'}' \
  '{"type":"caught-up","last":"e2"}')
asked '{"session":"tern"}' "$whole"
asked '{"session":"gull"}' '{"type":"caught-up"}'
