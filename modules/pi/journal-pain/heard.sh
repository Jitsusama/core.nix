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
# put it to the network.
#
# A program that writes plain lines and speaks no fields, as the node does,
# changes nothing: a table (lines.nix, given here as JSON) names the lines
# it already writes that are pains. Such a line is known by what the
# journal itself says of its writer, the process's name and the unit it
# runs in, and never by its identifier, which a unit started through a
# script files under the script's name and any program may set. It is a
# pain where it opens as its row says and holds every word of the row.
#
# A line with the fields written from among the sessions' own units is
# passed over: a session's commands run fenced from where the count is
# kept, and the journal must not be a way round that. A session's pain is
# the call it made, which the harness counts itself. So is a line the
# journal couldn't say the place of, as one whose writer was gone before
# the journal looked: it could have been written from anywhere.
#
# default.nix runs it for as long as the account's session lasts, with the
# count's script, journalctl, the table and the reading of a line
# (pain-of.jq), each named so its check can stand others in. It keeps the
# cursor of the last pain it handled, and begins after it, so a pain
# written while it was down is still said; with no cursor kept, or one
# the journal no longer reads, it begins at now. A
# pain read more than an hour after it was written is passed over, since
# the count would take it as happening now. Each saying starts a node, so
# in an hour one pain is said six times at most, one more than makes it
# sore, one program twelve and all of them thirty, which is all the count
# keeps of programs in an hour. A line asked wrongly is passed over and
# said so, and the count failing fails nothing. It ends as journalctl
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

# Where the last pain handled is kept. With no folder to keep it in, each
# start begins at now. A kept cursor is tried before it is followed from:
# one the journal can't seek to would fail every start alike.
kept="${XDG_STATE_HOME:-$HOME/.local/state}/pi-journal-pain"
mkdir -p "$kept" || kept=""
from=(--lines=0)
if [ -n "$kept" ] && [ -s "$kept/cursor" ]; then
  after="--after-cursor=$(< "$kept/cursor")"
  if "$journalctl" --user --quiet --lines=0 "$after" > /dev/null 2>&1; then
    from=("$after")
  else
    echo "The journal no longer reads the cursor kept, so it is followed from now."
    rm -f "$kept/cursor"
  fi
fi

# How often each pain, each program and all of them were said in the hour
# the lines now read were written in.
declare -A times
hour=""
passed=""

# Whether one more saying under `key` is within `most` this hour, counting it
# where it is.
within() {
  local key=$1 most=$2
  [ "${times[$key]:-0}" -lt "$most" ] || return 1
  times[$key]=$((${times[$key]:-0} + 1))
}

# Says one line of the journal, written in the hour `at`, into the count, or
# says why it is passed over.
say() {
  local at=$1 kind=$2 program=$3 words=$4 real
  case "$kind" in
  failed | refused) ;;
  session | unplaced)
    if [ -z "$passed" ]; then
      echo "A pain written from among the sessions, or from no place the journal" \
        "could say, isn't counted."
      passed=said
    fi
    return
    ;;
  *)
    echo "A line's OWN_PAIN was neither failed nor refused, so it isn't counted."
    return
    ;;
  esac
  case "$program" in
  "" | -* | *[!A-Za-z0-9_.-]*)
    echo "A pain's SYSLOG_IDENTIFIER is no name the count takes, so it isn't counted."
    return
    ;;
  *) ;;
  esac
  if [ "${#program}" -gt 60 ] || [ -z "$words" ]; then
    echo "A pain of $program came without words, or under too long a name, so it isn't counted."
    return
  fi
  if [ "$at" = stale ]; then
    echo "A pain of $program was read over an hour after it was written, so it isn't counted."
    return
  fi
  if [ "$at" != "$hour" ]; then
    times=()
    hour=$at
  fi
  # The narrowest bound first, so a pain past its own uses up none of its
  # program's or of all of theirs.
  if ! within "$kind $program $words" 6 || ! within "of $program" 12 || ! within all 30; then
    return
  fi
  # The script as it really lies: an older harness's does nothing when it is
  # started through the link to it.
  real=$(realpath -- "$script") || real=$script
  # The count's own input is nothing: the journal's lines are this loop's.
  # A node that never ends would stop every pain after it.
  timeout 120 node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$real" \
    met "$kind" "$program" "${words:0:160}" < /dev/null ||
    echo "The count couldn't be told of a pain of $program."
}

# What each line of the journal is, pain-of.jq reads, and says what it
# gives.
ended=0
"$journalctl" --user --follow --output=json "${from[@]}" "${asked[@]}" |
  jq --unbuffered --raw-output --slurpfile table "$table" --from-file "$reading" |
  while IFS=$'\t' read -r cursor at kind program words; do
    [ "$kind" != =none ] || continue
    say "${at#=}" "${kind#=}" "${program#=}" "${words#=}"
    if [ -n "$kept" ] && [ "$cursor" != = ]; then
      # Written whole beside it and moved over it, so a stop midway leaves
      # the cursor before and never half of one.
      printf '%s\n' "${cursor#=}" > "$kept/cursor.new" &&
        mv -f "$kept/cursor.new" "$kept/cursor"
    fi
  done || ended=$?
exit "$ended"
