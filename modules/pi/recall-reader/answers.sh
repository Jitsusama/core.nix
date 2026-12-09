# shellcheck shell=bash
# Shows that the reader pi hands mycelium, run by its words as a node
# runs it, loads and answers: of the two sessions asked of, the one line
# its person typed that holds the word, and the other, which has no log
# here, as unread. It wants that answer whole as one line on stdout, an
# exit of 0 and nothing on stderr, since a reader that can't load prints
# no line and says why there, and a node passes back only the line. It
# runs with HOME alone, as nothing else names the logs' folder.
# Usage: answers.sh WORD...
set -o errexit
set -o nounset
set -o pipefail

home=$(mktemp -d)
logs=$home/.pi/agent/sessions/a-folder
mkdir -p "$logs"
person='{"role":"user","content":"where the harbour light stands"}'
model='{"role":"assistant","content":[{"type":"text","text":"on the far point"}]}'
printf '{"type":"message","id":"%s","message":%s}\n' e1 "$person" e2 "$model" \
  >"$logs/2026-01-01T00-00-00_tern.jsonl"
ask='{"ask":"recall","sessions":[{"id":"tern","all":["harbour"]},{"id":"gull","all":["harbour"]}]}'
line='{"entry":"e1","nth":0,"who":"person","text":"where the harbour light stands"}'
answer='{"recalled":[{"id":"tern","lines":['$line'],"older":0}],"unread":["gull"]}'
errors=$(mktemp)
status=0
said=$(printf '%s' "$ask" | env -i HOME="$home" "$@" 2>"$errors") || status=$?
if [ "$status" -ne 0 ] || [ "$said" != "$answer" ] || [ -s "$errors" ]; then
  printf 'the reader exited %s, saying:\n%s\nand on stderr:\n' "$status" "$said" >&2
  cat "$errors" >&2
  exit 1
fi
