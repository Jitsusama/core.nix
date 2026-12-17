# shellcheck shell=bash
# Shows that the door the agents daemon runs for a line said into the
# void, run by its words as the daemon runs it, loads and answers: a
# line no cell claims, said where no node answers, is written down in
# the day's file and in the record with his words, and answered as held
# by none, whole as one line on stdout, with an exit of 0 and nothing
# on stderr, since a door that can't load prints no line and says why
# there, and the daemon passes the shell only the line. It runs with
# HOME and the clock's zone alone, as the daemon names every place.
# Usage: answers.sh WORD...
set -o errexit
set -o nounset
set -o pipefail

home=$(mktemp -d)
ask='{"does":"say","text":"where the harbour light stands","at":1797429930000,"hears":"TERN"}'
errors=$(mktemp)
status=0
said=$(printf '%s' "$ask" | env -i HOME="$home" TZ=UTC "$@" \
  --record "$home/void" --messages "$home/messages" --quests "$home/quests" \
  --node "$home/no.sock" 2>"$errors") || status=$?
day=$(cat "$home/void/2026-12-16.md" 2>/dev/null || true)
kept=$(cat "$home/void/answers.jsonl" 2>/dev/null || true)
case $said in
  '{"void":{"went":"unheld","line":"2026-12-16 14:05",'*) answered=yes ;;
  *) answered=no ;;
esac
case $kept in
  *'"event":"unheld"'*'"words":"where the harbour light stands"'*'"by":"line"'*) recorded=yes ;;
  *) recorded=no ;;
esac
if [ "$status" -ne 0 ] || [ "$answered" != yes ] || [ "$recorded" != yes ] || [ -s "$errors" ] ||
  [ "$day" != '- 14:05 where the harbour light stands → ?' ]; then
  printf 'the door exited %s, saying:\n%s\nits day file:\n%s\nits record:\n%s\nand on stderr:\n' \
    "$status" "$said" "$day" "$kept" >&2
  cat "$errors" >&2
  exit 1
fi
