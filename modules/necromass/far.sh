# shellcheck shell=sh
# What a machine another made is asked of its pi sessions, by the machine
# that made it, so the necromass of each that ended there is written where
# the humus is kept (gather.py says when, and reads every line this prints
# as a stranger's). It is sent as `sh -c`'s script over the node's run,
# so it lives nowhere on the machine it runs on, and asks only what any
# login has: stat, head, grep, base64, zstd and date. It writes nothing.
# A run carries only so many bytes, so it goes without its comments and
# blank lines: every line here opening with `#` is one, and no line of a
# string does. Its first word says which of three it does:
#
#   lists                 where the logs lie, the machine's clock, then each
#                         log's size, last write and name, with when its
#                         header says it began and the log it carries on
#   about <session>...    the harness's record and presence of each, as a
#                         line of base64 apiece, and whether a park marked it
#   bytes <log> <size>    the log's first <size> bytes, compressed, as base64
#
# Each ends on a line saying `end`, so an answer cut short is known as one,
# and a machine that lacks what sends a log says so and ends without it.
set -u

sessions="$HOME/.pi/agent/sessions"
state="${XDG_STATE_HOME:-$HOME/.local/state}/pi/agentic-harness.pi"
# How much of a log's opening is read for its header, and of a record: more
# is no header and no record the harness wrote.
opening=65536
record=65536

lists() {
  printf 'home %s\n' "$sessions"
  now=$(date +%s) || return
  printf 'now %s\n' "$now"
  for log in "$sessions"/*.jsonl "$sessions"/*/*.jsonl; do
    # One gone since it was named is no log to list.
    found=$(stat -c '%s %Y' "$log" 2> /dev/null) || continue
    printf 'log %s %s\n' "$found" "${log#"$sessions"/}"
    # A header naming neither is one of a session nothing carries on.
    head -c "$opening" "$log" | head -n 1 |
      grep -oE '"(timestamp|parentSession)":"[^"\\]*"' || true
  done
}

about() {
  for session in "$@"; do
    printf 'about %s\n' "$session"
    for root in "$state" "$state"/realms/*; do
      if [ -e "$root/park-workflow/parked/$session.json" ]; then
        echo parked
      fi
      for kept in quest-workflow/sessions mesh-workflow/presence; do
        [ -f "$root/$kept/$session.json" ] || continue
        held=$(head -c "$record" "$root/$kept/$session.json" | base64 -w 0) || continue
        printf '%s %s\n' "${kept##*/}" "$held"
      done
    done
  done
}

bytes() {
  if ! command -v zstd > /dev/null; then
    echo 'it has no zstd to send a log with' >&2
    exit 69
  fi
  if [ ! -f "$sessions/$1" ] || ! found=$(stat -c '%s %Y' "$sessions/$1"); then
    echo gone
    return
  fi
  printf 'log %s\n' "$found"
  head -c "$2" "$sessions/$1" | zstd -q -c | base64
}

asked="$1"
shift
case "$asked" in
  lists) lists ;;
  about) about "$@" ;;
  bytes) bytes "$@" ;;
  *) exit 64 ;;
esac
echo end
