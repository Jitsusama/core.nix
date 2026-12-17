# shellcheck shell=bash
# Follows the account's journal for the pains its programs write there, and
# says each into the machine's count of its own pains, which the harness's
# scripts/own-pain.ts keeps. A program of core's may name nothing built on
# it, and may run where no harness is laid, so it can't run that script
# itself. What it can always do is write a line to the journal. A line is a
# pain where it carries two fields of its own: OWN_PAIN, which is `failed`
# or `refused`, and OWN_PAIN_WORDS, the fixed words of what happened, with
# no name, id or number in them. The program's name is the line's
# SYSLOG_IDENTIFIER. Whatever MESSAGE says is the program's own business and
# is never read, so it can be reworded freely. Five alike in a day make the
# pain sore, and the next pi session on the machine to end a call is told to
# put it to the network. A line with any other kind is never asked of the
# journal, so nothing is said of it.
#
# A program that writes plain lines and speaks no fields, as the node does,
# changes nothing: a table (lines.nix, given here as JSON) names the lines
# it already writes that are pains. Such a line is known by what the
# journal itself says of its writer, the process's name, the unit it runs
# in and that unit's place, and never by its identifier, which a unit
# started through a script files under the script's name and any program
# may set. It is a pain where it opens as its row says and holds every
# word of the row. A row whose program counted the thing to a bar of its
# own before writing the line is said to the count as `counted`, so the
# one line is sore; a harness from before that word takes none of it,
# which is said here as the count not having been told, and why. Such a
# line is the only one its program writes of that pain, so where it is
# passed over as read too late, or the count isn't told, that is said as
# a whole pain unsaid, by its words. In place of its writer's and the
# whole's bounds it is held to six an hour of its writer's counted
# lines. Known wrong: one written while this was down for over an hour,
# or before its first cursor was kept, is never read and nothing is said.
#
# A line with the fields written from one of the units the machine runs
# its agents in (places.nix) is passed over: an agent's commands run
# fenced from where the count is kept, and the journal must not be a way
# round that. An agent's pain is the call it made, which the harness
# counts itself. So is a line the journal couldn't say the place of: its
# writer was gone before the journal looked, so it could have been written
# from anywhere. That is the lot of a program that writes one line and
# exits, some of the time, so such a program says its pain with the
# harness's own-pain command instead, and this door is for a program that
# stays. Either is said once an hour for a program, by its name.
#
# default.nix runs it for as long as the account's session lasts, with the
# count's script, journalctl, the table and the reading of a line
# (pain-of.jq), each named so its check can stand others in. It keeps the
# cursor of the last line it handled beside the count, in pi's own state,
# which an agent's fenced command can't write, and begins after it, so a
# pain written while it was down is still said. A cursor over an hour old
# is not followed from: the journal is asked for the last hour, since a
# pain read more than an hour after it was written is passed over anyway,
# the count taking it as happening now. With no cursor kept, or one that
# can't be read or the journal won't take, it begins at now, and the next
# line handled writes over it.
#
# Each saying starts a node, so in an hour one pain is said six times at
# most, one more than makes it sore; one writer twelve, a writer being the
# unit or process the journal names and never the name a line gives itself;
# and all of them twenty, which leaves a third of what the count keeps of
# programs in an hour to the units and the command that say into it beside
# this, but for a writer's counted lines, six more of each. The first
# line past a bound is said, and the rest of that hour's aren't. A line asked wrongly is passed over and said so once an hour for
# each way, and the count failing fails nothing. It ends as journalctl
# ended. Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

if [ "$#" -eq 1 ]; then
  case "$1" in
  -h | --help)
    cat << 'EOF'
pi-journal-pain  say the journal's pains into the count

  Follows the account's journal for lines that carry
  OWN_PAIN=failed or OWN_PAIN=refused with OWN_PAIN_WORDS,
  and keeps each in the count pi's sessions keep of their
  own pains, under the line's SYSLOG_IDENTIFIER. A line
  that holds the words of a row of the table is kept too.

EXAMPLES
  pi-journal-pain own-pain.ts journalctl lines.json \
    pain-of.jq

EXIT
  0   the journal's follower ended well
  1   the journal's follower ended failing
  64  asked wrongly
  66  the table can't be read
EOF
    exit 0
    ;;
  *) ;;
  esac
fi

if [ "$#" -ne 4 ]; then
  printf '%s\n' \
    "pi-journal-pain takes the count's script, journalctl, the table and the reading" \
    "  try  pi-journal-pain --help" >&2
  exit 64
fi

# A follower that failed fails the pipeline it heads, which is how its
# ending is read below. The shell default.nix wraps this in sets as much;
# said here too, so the file reads alone as it runs.
set -o pipefail

script="$1"
journalctl="$2"
table="$3"
reading="$4"

# The processes the table names, whose lines are followed beside the lines
# that carry the field: journalctl takes either side of a `+`.
if ! named=$(jq --raw-output '[.lines[].comm] | unique | join(" ")' "$table"); then
  printf '%s\n' "pi-journal-pain can't read its table at $table" \
    "  try  pi-journal-pain --help" >&2
  exit 66
fi
asked=(OWN_PAIN=failed OWN_PAIN=refused)
if [ -n "$named" ]; then
  asked+=(+)
  for comm in $named; do
    asked+=("_COMM=$comm")
  done
fi

# Where the last line handled is kept. With no folder to keep it in, or a
# link standing at either name it is written by, none is kept and each
# start begins at now: a link there would be written through.
kept="${XDG_STATE_HOME:-$HOME/.local/state}/pi/journal-pain"
mkdir -p "$kept" || kept=""
if [ -n "$kept" ] && { [ -L "$kept/cursor" ] || [ -L "$kept/cursor.new" ]; }; then
  echo "A link stands where the cursor is kept, so none is kept or followed from."
  kept=""
fi
from=(--lines=0)
if [ -n "$kept" ] && [ -f "$kept/cursor" ] && [ -s "$kept/cursor" ]; then
  old=$(find "$kept/cursor" -mmin +60) || old=""
  if [ -n "$old" ]; then
    # Everything between it and an hour ago would be passed over as stale.
    from=(--since=-1h)
  elif ! read -r last < "$kept/cursor" ||
    ! "$journalctl" --user --quiet --lines=0 "--after-cursor=$last" > /dev/null 2>&1; then
    # Left where it is: a journal that can't be read just now refuses a
    # good cursor too, and the next line handled writes over a bad one.
    echo "The cursor kept can't be read or the journal won't take it, so it is followed from now."
  else
    from=("--after-cursor=$last")
  fi
fi

# How often each pain, each writer and all of them were said in the hour
# the lines now read were written in, and what was said once of that hour.
declare -A times once
hour=""

# Says the words after `key` where nothing was said under it yet this hour.
first() {
  local key=$1
  shift
  [ -z "${once[$key]:-}" ] || return 0
  once[$key]=said
  echo "$*"
}

# Whether one more saying under `key` is within `most` this hour, counting it
# where it is, and saying `full` at the first that isn't.
within() {
  local key=$1 most=$2 full=$3
  if [ "${times[$key]:-0}" -lt "$most" ]; then
    times[$key]=$((${times[$key]:-0} + 1))
    return 0
  fi
  first "full $key" "$full $most times this hour, so no more of it is counted until the next."
  return 1
}

# Says one line of the journal, written in the hour `at` by `writer`, into
# the count as `told` says, or says why it is passed over.
say() {
  local at=$1 kind=$2 program=$3 words=$4 writer=$5 alike=$6 told=$7 real whole="" status=0
  if [ "$at" != stale ] && [ "$at" != "$hour" ]; then
    times=()
    once=()
    hour=$at
  fi
  case "$kind" in
  failed | refused) ;;
  session)
    first "session $program" \
      "A pain of ${program:-no name} was written from one of the agents' own units," \
      "so it isn't counted."
    return
    ;;
  unplaced)
    first "unplaced $program" \
      "A pain of ${program:-no name} came from no place the journal could say, so it isn't counted."
    return
    ;;
  *)
    first kind "A line's OWN_PAIN was neither failed nor refused, so it isn't counted."
    return
    ;;
  esac
  case "$program" in
  "" | -* | *[!A-Za-z0-9_.-]*)
    first name "A pain's SYSLOG_IDENTIFIER is no name the count takes, so it isn't counted."
    return
    ;;
  *) ;;
  esac
  if [ "${#program}" -gt 60 ] || [ -z "$words" ]; then
    first "wordless ${program:0:60}" \
      "A pain of ${program:0:60} came without words, or under too long a name, so it isn't counted."
    return
  fi
  # A line its program counted is the only one it writes of that pain, so
  # where one is passed over a whole pain goes with it, and that is said
  # of each such pain by its words, which its row and a name's letters
  # make.
  if [ "$told" = counted ]; then
    whole=" Its program had counted it, so a whole pain went unsaid: $words."
  fi
  if [ "$at" = stale ]; then
    first "stale $program${whole:+ $alike}" \
      "A pain of $program was read over an hour after it was written, so it isn't counted.$whole"
    return
  fi
  # The narrowest bound first, so a pain past its own uses up none of its
  # writer's or of all of theirs. A counted line is held to a bound of
  # its own in place of the other two: they are for a pain said over and
  # over, and would drop the one line a day its program writes behind a
  # noisy hour, yet lines that each name another thing must not start a
  # node apiece without end.
  if ! within "$kind $program $alike" 6 "A pain of $program was said"; then
    return
  fi
  if [ "$told" = counted ]; then
    if ! within "counted by $writer" 6 "Pains $writer had counted were said"; then
      return
    fi
  elif ! within "of $writer" 12 "Pains written by $writer were said" ||
    ! within all 20 "Pains from the journal were said"; then
    return
  fi
  # The script as it really lies: an older harness's does nothing when it is
  # started through the link to it.
  real=$(realpath -- "$script") || real=$script
  # The count's own input is nothing: the journal's lines are this loop's.
  # A node that never ends would stop every pain after it.
  timeout 120 node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$real" \
    "$told" "$kind" "$program" "${words:0:160}" < /dev/null || status=$?
  [ "$status" -ne 0 ] || return 0
  # The count ends so only where it was asked wrongly, which of a counted
  # line means it is from before that word.
  [ -z "$whole" ] || [ "$status" -ne 2 ] ||
    whole+=" A harness from before the word counted takes none of it."
  echo "The count couldn't be told of a pain of $program.$whole"
}

# What each line of the journal is, pain-of.jq reads, and says what it
# gives.
ended=0
"$journalctl" --user --follow --output=json "${from[@]}" "${asked[@]}" |
  jq --unbuffered --raw-output --slurpfile table "$table" --from-file "$reading" |
  while IFS=$'\t' read -r cursor at kind program words writer alike told; do
    [ "$kind" != =none ] || continue
    say "${at#=}" "${kind#=}" "${program#=}" "${words#=}" "${writer#=}" "${alike#=}" \
      "${told#=}"
    if [ -n "$kept" ] && [ "$cursor" != = ]; then
      # Written whole beside it and moved over it, so a stop midway leaves
      # the cursor before and never half of one.
      printf '%s\n' "${cursor#=}" > "$kept/cursor.new" &&
        mv -f "$kept/cursor.new" "$kept/cursor"
    fi
  done || ended=$?
exit "$ended"
