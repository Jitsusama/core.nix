# shellcheck shell=sh
# What a machine another made is asked of its pi sessions, by the machine
# that made it, so the necromass of each that ended there is written there,
# where its log lies, and only its line goes to where the humus outlives
# the machine (gather.py says when, and reads every line this prints as a
# stranger's). No log leaves the machine. With the lines goes what the
# harness summed of each closed day's idle cells there, a small file a day. It is sent as `sh -c`'s script
# over the node's run, so it lives nowhere on the machine it runs on, and
# asks what any login has (ls, stat, head, tail, date, base64, readlink,
# nice and timeout) and the one program the machine's image
# carries for this: necromass, by that name on its login's path. A machine
# without it says `bare` and is asked nothing more. Only `reads` writes,
# and only by necromass's own hand, into the machine's own humus. A run
# carries only so many bytes, so it goes without its comments and blank
# lines: every line here opening with `#` is one, and no line of a string
# does. Its first word says which of four it does:
#
#   lists                 which necromass it has, where the logs lie, the
#                         machine's clock, then each log's size, last
#                         write and name, then the newest days the
#                         harness summed its idle cells for, by their
#                         files' names; or `bare`
#   sums <day>...         each of those days' sums the machine holds,
#                         as a line of base64 apiece: the file's first
#                         2,049 bytes, one past what a sum may be, so
#                         one too long is told from one that fits
#   about <session>...    the harness's record and presence of each, as a
#                         line of base64 apiece, and whether a park marked
#                         it; then how the machine's node says they stand,
#                         where it says, as one line of base64
#   reads <log> <size> exact|grown <seconds> <machine> [<word>...]
#                         has necromass read the one log where it lies and
#                         write its line into the humus here, <machine>'s
#                         folder, with the words after it; then says the
#                         log's size and last write, necromass's answer,
#                         how it ended and the last of what it complained
#                         of, as base64
#
# One `reads` is one log, at the lowest priority, stopped once it has run
# the seconds it was given, so a machine's backlog is read a log at a time
# beside whatever works there and never in one run. A log written since it
# was listed is left unread, unless it grew and `grown` was said, as of a
# machine being let go. Each ends on a line saying `end`, so an answer cut
# short is known as one.
set -u

sessions="$HOME/.pi/agent/sessions"
state="${XDG_STATE_HOME:-$HOME/.local/state}/pi/agentic-harness.pi"
humus="${XDG_STATE_HOME:-$HOME/.local/state}/humus"
# Where the harness writes what it summed of a closed day's idle cells, a
# file a day named for it, which is all of the machine's own that crosses
# beside its sessions' lines.
idle="$state/idle-day"
# How much of a record is read: more is no record the harness wrote. How
# much of a day's sum is, one past what one may be. And how much of what
# necromass complained of last is said.
record=65536
summed=2049
complaint=4096

lists() {
  # Named by the program it is, so what is kept of a log it failed on
  # stands only while that necromass is the one the machine has.
  if ! reader=$(command -v necromass) || ! reader=$(readlink -f "$reader"); then
    echo bare
    return
  fi
  printf 'reader %s\n' "$reader"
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
  done
  # Only files named as a day is, and the last eight of them: a week of
  # closed days and the one still open.
  set -- "$idle"/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9].json
  while [ $# -gt 8 ]; do
    shift
  done
  for day in "$@"; do
    if [ -f "$day" ]; then
      printf 'sum %s\n' "${day##*/}"
    fi
  done
}

sums() {
  for day in "$@"; do
    case "$day" in
      [0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]) ;;
      *) exit 64 ;;
    esac
    [ -f "$idle/$day.json" ] || continue
    held=$(head -c "$summed" "$idle/$day.json" | base64 -w 0) || continue
    printf 'sum %s %s\n' "$day" "$held"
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
  # Who asked a session's end is the node's alone to say: an end asked
  # through its hold reaches pi as a signal, and no log names its asker.
  # A machine with no node to ask, or one that doesn't say, says nothing.
  stood=$(mycelium stands "$@" -o json 2> /dev/null | head -c "$record" | base64 -w 0)
  if [ -n "$stood" ]; then
    printf 'stands %s\n' "$stood"
  fi
}

reads() {
  if ! command -v necromass > /dev/null; then
    echo 'it has no necromass to read a log with' >&2
    exit 69
  fi
  for count in "$2" "$4"; do
    case "$count" in
      '' | *[!0-9]*) exit 64 ;;
      *) ;;
    esac
  done
  case "$5" in
    '' | . | .. | -* | *[!A-Za-z0-9._-]*) exit 64 ;;
    *) ;;
  esac
  log="$sessions/$1"
  if [ ! -f "$log" ] || ! found=$(stat -c '%s %Y' "$log"); then
    echo gone
    return
  fi
  printf 'log %s\n' "$found"
  size="${found%% *}"
  if [ "$size" -ne "$2" ] && { [ "$3" != grown ] || [ "$size" -lt "$2" ]; }; then
    return
  fi
  seconds="$4"
  machine="$5"
  shift 5
  # What necromass answers goes out as it says it, and what it complains
  # of is held here with how it ended, which is the last line of it.
  {
    last=$(
      nice -n 19 timeout "$seconds" necromass write "$log" --machine "$machine" \
        --state "$state" --humus "$humus" --format json "$@" 2>&1 >&3 3>&-
      echo "ended $?"
    )
  } 3>&1
  printf 'ended %s\n' "${last##*ended }"
  said=$(printf '%s' "${last%ended *}" | tail -c "$complaint" | base64 -w 0) || said=
  printf 'said %s\n' "$said"
}

asked="$1"
shift
case "$asked" in
  lists) lists ;;
  about) about "$@" ;;
  sums) sums "$@" ;;
  reads) reads "$@" ;;
  *) exit 64 ;;
esac
echo end
