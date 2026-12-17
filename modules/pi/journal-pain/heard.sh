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
# it already writes that are pains, each by the program's identifier and
# the fixed words the line holds, with what the count is told of it. The
# journal is followed for those programs' lines too, and a line is a pain
# where it holds every word of a row.
#
# default.nix runs it for as long as the account's session lasts, with the
# count's script, journalctl and the table, each named so its check can
# stand others in. It keeps the cursor of the last pain it handled, and
# begins after it, so a pain written while it was down is still said; with
# no cursor kept it begins at now. One program's one pain is said six times in an hour of the
# clock at most, one more than makes it sore, since each saying starts a
# node. A line asked wrongly is passed over and said so, and the count
# failing fails nothing. It ends as journalctl ended, having forgotten a
# cursor journalctl couldn't read. Its help and failures take the shape
# every command of ours does (docs/commands.md), by hand.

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
  pi-journal-pain own-pain.ts journalctl lines.json

EXIT
  0   the journal's follower ended well
  1   it ended failing, or its cursor couldn't be read
  64  asked wrongly
  66  the table can't be read
EOF
    exit 0
    ;;
  *) ;;
  esac
fi

if [ "$#" -ne 3 ]; then
  printf '%s\n' "pi-journal-pain takes the count's script, journalctl and the table" \
    "  try  pi-journal-pain --help" >&2
  exit 64
fi

script="$1"
journalctl="$2"
table="$3"

# The programs the table names, whose lines are followed beside the lines
# that carry the field: journalctl takes either side of a `+`.
if ! named=$(jq --raw-output '[.[].program] | unique | join(" ")' "$table"); then
  printf '%s\n' "pi-journal-pain can't read its table at $table" \
    "  try  pi-journal-pain --help" >&2
  exit 66
fi
asked=(OWN_PAIN=failed OWN_PAIN=refused)
if [ -n "$named" ]; then
  asked+=(+)
  for program in $named; do
    asked+=("SYSLOG_IDENTIFIER=$program")
  done
fi

# Where the last line handled is kept. With no folder to keep it in, each
# start begins at now.
kept="${XDG_STATE_HOME:-$HOME/.local/state}/pi-journal-pain"
mkdir -p "$kept" || kept=""
from=(--lines=0)
if [ -n "$kept" ] && [ -s "$kept/cursor" ]; then
  from=("--after-cursor=$(< "$kept/cursor")")
fi

# How often each program's each pain was said this hour of the clock.
declare -A times
hour=""

# Says one line of the journal into the count, or says why it is passed over.
say() {
  local kind=$1 program=$2 words=$3 now key
  case "$kind" in
  failed | refused) ;;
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
  printf -v now '%(%Y%m%d%H)T' -1
  if [ "$now" != "$hour" ]; then
    times=()
    hour=$now
  fi
  key="$kind $program $words"
  if [ "${times[$key]:-0}" -ge 6 ]; then
    return
  fi
  times[$key]=$((${times[$key]:-0} + 1))
  # The count's own input is nothing: the journal's lines are this loop's.
  node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON "$script" \
    met "$kind" "$program" "${words:0:160}" < /dev/null ||
    echo "The count couldn't be told of a pain of $program."
}

# Each line as its cursor and the pain it is: its kind, its program and its
# words, a tab between. A line that carries the field is the pain it says.
# Any other is the first row of the table that names its program and whose
# every word its MESSAGE holds, or of kind `none`. A field that is no text,
# as one journald gave as bytes, reads as empty.
# shellcheck disable=SC2016 # The dollars name jq's own values, not the shell's.
fields='def text: if type == "string" then gsub("[\\t\\n\\r]"; " ") else "" end;
  (.SYSLOG_IDENTIFIER | text) as $program
  | (.MESSAGE | text) as $said
  | (if (.OWN_PAIN | type) == "string" then
      [.OWN_PAIN, $program, (.OWN_PAIN_WORDS | text)]
    else
      (first(
        $table[0][]
        | select(.program == $program and all(.holds[]; . as $held | $said | contains($held)))
      ) // null)
      | if . == null then ["none", $program, ""] else [.kind, .program, .words] end
    end) as $pain
  | [(.__CURSOR | text)] + $pain
  | map(if . == "" then "-" else . end)
  | @tsv'

# The shell default.nix wraps this in fails a pipeline whose follower
# failed, which is how its ending is read here.
ended=0
# shellcheck disable=SC2312 # pipefail hands the follower's failing to the pipeline.
"$journalctl" --user --follow --output=json "${from[@]}" "${asked[@]}" |
  jq --unbuffered --raw-output --slurpfile table "$table" "$fields" |
  while IFS=$'\t' read -r cursor kind program words; do
    [ "$kind" != none ] || continue
    [ "$words" != - ] || words=""
    say "$kind" "$program" "$words"
    if [ -n "$kept" ] && [ "$cursor" != - ]; then
      printf '%s\n' "$cursor" > "$kept/cursor"
    fi
  done || ended=$?
if [ "$ended" -ne 0 ] && [ -n "$kept" ]; then
  # A cursor journalctl can't seek to would fail every start alike.
  rm -f "$kept/cursor"
fi
exit "$ended"
