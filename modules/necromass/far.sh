# shellcheck shell=sh
# What a machine another made is asked of its pi sessions, by the machine
# that made it, so the necromass of each that ended there is written where
# the humus is kept (gather.py says when, and reads every line this prints
# as a stranger's). It is sent as `sh -c`'s script over the node's run,
# so it lives nowhere on the machine it runs on, and asks only what any
# login has: ls, mkdir, stat, head, tail, grep, base64, zstd, date and flock. Only
# `lay` writes, and only the one day's file it names in the machine's own
# humus, which it reaches through no link. A run
# carries only so many bytes, so it goes without its comments and blank
# lines: every line here opening with `#` is one, and no line of a string
# does. Its first word says which of four it does:
#
#   lists                 where the logs lie, the machine's clock, then each
#                         log's size, last write and name, with when its
#                         header says it began and the log it carries on
#   about <session>...    the harness's record and presence of each, as a
#                         line of base64 apiece, and whether a park marked it
#   bytes <log> <size>    the log's first <size> bytes, compressed, as base64
#   lay <machine> <day> <log> <size> <line>
#                         appends the line, sent compressed as base64, to
#                         the humus here, <machine>/<day>, unless that
#                         folder has a line of that log at that size, and
#                         says which it did: `laid` or `held`
#
# Each ends on a line saying `end`, so an answer cut short is known as one,
# and a machine that lacks what packs a log or a line, or what locks a
# folder, says so and ends without it.
set -u

sessions="$HOME/.pi/agent/sessions"
state="${XDG_STATE_HOME:-$HOME/.local/state}/pi/agentic-harness.pi"
# How much of a log's opening is read for its header, and of a record: more
# is no header and no record the harness wrote.
opening=65536
record=65536

lists() {
  # A fence that hides the logs shows their folder and lets nothing list
  # it, which no test of the folder says: only listing it does.
  if [ -d "$sessions" ] && ! ls "$sessions" > /dev/null 2>&1; then
    echo 'it lets this run read none of its session logs' >&2
    exit 69
  fi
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

packs() {
  if ! command -v zstd > /dev/null; then
    echo 'it has no zstd to send a log or take a line with' >&2
    exit 69
  fi
}

bytes() {
  packs
  if [ ! -f "$sessions/$1" ] || ! found=$(stat -c '%s %Y' "$sessions/$1"); then
    echo gone
    return
  fi
  printf 'log %s\n' "$found"
  head -c "$2" "$sessions/$1" | zstd -q -c | base64
}

# The line of a cell that ended here, given back to this machine's own
# humus, where the next cell on its quest reads it: the harness reads every
# folder of the humus, so the one the machine that made this names it by
# serves whatever this machine calls itself. Whether it is held and its
# append are one step under the folder's lock, waited on a minute, so two
# lays never lay one end twice; the machine's own sweep takes no lock, and
# a line of its beside this one is one more, of which a reader takes the
# newest. A line that doesn't unpack whole lays nothing and makes no file,
# one laid after a line a crash cut short starts on a line of its own, and
# it is `laid` only once it is written. No word of it names a place past
# the machine's own folder there, or a file that is no day's, or reads as a
# flag, and a link where the humus, the folder or the day should be is
# refused before anything is made past it, since it could lead the line
# anywhere this login writes; it is the name itself that is tested, and
# no folder above the humus. Each refusal says why as it ends, since a
# line is laid once and those words are all that is ever said of it.
lay() {
  packs
  if ! command -v flock > /dev/null; then
    echo 'it has no flock to take a line under' >&2
    exit 69
  fi
  for word in "$1" "$3"; do
    case "$word" in
      '' | . | .. | -* | *[!A-Za-z0-9._-]*) exit 64 ;;
      *) ;;
    esac
  done
  case "$2" in
    [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].jsonl) ;;
    *) exit 64 ;;
  esac
  case "$4" in
    '' | *[!0-9]*) exit 64 ;;
    *) ;;
  esac
  humus="${XDG_STATE_HOME:-$HOME/.local/state}/humus"
  folder="$humus/$1"
  day="$folder/$2"
  if [ -L "$humus" ]; then
    echo 'its humus is a link' >&2
    exit 1
  fi
  mkdir -p "$folder" || exit 1
  if [ -L "$folder" ]; then
    echo 'its folder of the humus is a link' >&2
    exit 1
  fi
  (
    if ! flock -w 60 9; then
      echo 'its humus stayed locked a minute' >&2
      exit 1
    fi
    if grep -hsF -- "/$3\"" "$folder"/*.jsonl | grep -qE -- "\"log_bytes\": $4[,}]"; then
      echo held
    else
      if ! line=$(printf '%s' "$5" | base64 -d | zstd -d -q -c) || [ -z "$line" ]; then
        echo 'the line came unpacked to nothing' >&2
        exit 1
      fi
      if [ -L "$day" ]; then
        echo 'its file for that day is a link' >&2
        exit 1
      fi
      if [ -s "$day" ]; then
        last=$(tail -c 1 "$day") || exit 1
        if [ -n "$last" ]; then
          echo >> "$day" || exit 1
        fi
      fi
      printf '%s\n' "$line" >> "$day" || exit 1
      echo laid
    fi
  ) 9< "$folder" || exit
}

asked="$1"
shift
case "$asked" in
  lists) lists ;;
  about) about "$@" ;;
  bytes) bytes "$@" ;;
  lay) lay "$@" ;;
  *) exit 64 ;;
esac
echo end
