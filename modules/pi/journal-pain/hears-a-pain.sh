#!/usr/bin/env bash
# Holds heard.sh to what its unit needs of it: a line of the journal that
# carries the two fields said into the count under its program's name, as
# failed or refused, with its fixed words and nothing of its MESSAGE; a
# line with another kind, no words, no name or a name the count wouldn't
# take passed over, saying so, and the lines after it still said; a plain
# line of a program the table names said as its row tells where it holds
# every word of the row, and passed over in silence where it doesn't; the
# journal asked for the account's lines with either kind and the table's
# programs' lines, from now where no cursor is kept and after the kept one
# where it is; the cursor of the last pain handled kept, counted or not;
# one program's one pain said six
# times in an hour and another beside it; the count failing failing
# nothing; a follower that ended failing ending it alike with its cursor
# forgotten; 64 for a wrong asking and 66 for a table that can't be read.
#
# Usage: hears-a-pain.sh PI-JOURNAL-PAIN
#
# The count's script and the journalctl here are stand-ins: the one adds
# the words it was given to a file, the other keeps what it was asked and
# prints the lines the case laid, as the journal gives them. The table is
# one row of the node's.
set -euo pipefail

hears=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
said="$work/said"
export XDG_STATE_HOME="$work/state"
export SAID="$said" ASKED="$work/asked" LINES="$work/lines"

cat > "$work/own-pain.mjs" << 'EOF'
import { appendFileSync, readFileSync } from "node:fs";
const read = readFileSync(0, "utf8").length;
appendFileSync(process.env.SAID, `${process.argv.slice(2).join("|")}|${read}\n`);
process.exit(Number(process.env.COUNT_ENDS ?? 0));
EOF
# A build's sandbox has no env to find bash by, so the line names it.
bash=$(command -v bash)
printf '#!%s\n' "$bash" > "$work/journalctl"
cat >> "$work/journalctl" << 'EOF'
printf '%s\n' "$*" > "$ASKED"
cat "$LINES"
exit "${JOURNAL_ENDS:-0}"
EOF
chmod +x "$work/journalctl"
cat > "$work/lines.json" << 'EOF'
[{"program": "mycelium", "holds": ["told ", " lanes ended with no end asked"],
  "kind": "failed", "words": "Lanes ended with no end asked"}]
EOF
echo '[]' > "$work/no-lines.json"

fail() {
  echo "hears-a-pain: $*" >&2
  exit 1
}

# A line as the journal gives one: its cursor, then a field and its value
# in turn, a value of `null` standing for a field journald gave as bytes.
line() {
  local cursor=$1 out
  shift
  out="{\"__CURSOR\":\"$cursor\",\"MESSAGE\":\"over 0AB12C its join failed after 61 s\""
  while [ "$#" -gt 0 ]; do
    if [ "$2" = null ]; then out+=",\"$1\":[1,2]"; else out+=",\"$1\":\"$2\""; fi
    shift 2
  done
  printf '%s}\n' "$out"
}
# A pain of the portal's, as it would write one.
portal() {
  line "$1" OWN_PAIN "$2" SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "$3"
}
# A plain line a program wrote: its cursor, its program and what it said.
plain() {
  printf '{"__CURSOR":"%s","SYSLOG_IDENTIFIER":"%s","MESSAGE":"%s"}\n' "$1" "$2" "$3"
}

# Runs it over the lines laid, with the table or the one named, and holds
# that it ended `want`.
run() {
  local want=$1 table=${2:-lines.json} ended=0
  rm -f "$said"
  "$hears" "$work/own-pain.mjs" "$work/journalctl" "$work/$table" > "$work/out" 2>&1 ||
    ended=$?
  [ "$ended" -eq "$want" ] || fail "it ended $ended, not $want; what it said is in $work/out"
}
# Holds what the count was given to these lines, each ending in how much
# of the journal's lines the count's own input held: none.
counted() {
  local want got=""
  want=$(printf '%s\n' "$@")
  [ ! -e "$said" ] || got=$(< "$said")
  [ "$got" = "$want" ] || fail "the count was given [$got], not [$want]"
}
# Holds what the last run printed to holding these words.
printed() {
  grep -qF "$1" "$work/out" || fail "the last run didn't print [$1]"
}

# Each kind is said under the program's name, with its words alone.
{
  portal c1 failed "A join did not begin again"
  portal c2 refused "A window was refused"
} > "$LINES"
run 0
counted "met|failed|portal|A join did not begin again|0" "met|refused|portal|A window was refused|0"
# With no cursor kept it asked from now, for the account's lines of either
# kind and the lines of the table's program.
asked=$(< "$ASKED")
either="OWN_PAIN=failed OWN_PAIN=refused"
want="--user --follow --output=json --lines=0 $either + SYSLOG_IDENTIFIER=mycelium"
[ "$asked" = "$want" ] || fail "the journal was asked [$asked], not [$want]"
# The last line's cursor is kept, and the next start begins after it.
[ "$(< "$XDG_STATE_HOME/pi-journal-pain/cursor")" = c2 ] || fail "the last cursor wasn't kept"
portal c3 failed "A join did not begin again" > "$LINES"
run 0 no-lines.json
asked=$(< "$ASKED")
want="--user --follow --output=json --after-cursor=c2 $either"
[ "$asked" = "$want" ] || fail "with a cursor kept the journal was asked [$asked], not [$want]"

# A plain line of the table's program is said as its row tells where it
# holds every word of the row. One that holds some, one of another
# program and one of no row are passed over in silence, their cursors
# not kept.
{
  plain t1 mycelium "told 0AB12C of 3 lanes ended with no end asked, 2 of them confirmed"
  plain t2 mycelium "told 0AB12C of what it asked"
  plain t3 portal "told 0AB12C of 3 lanes ended with no end asked"
  plain t4 mycelium "the link over ssh tern failed: no route"
} > "$LINES"
run 0
counted "met|failed|mycelium|Lanes ended with no end asked|0"
[ ! -s "$work/out" ] || fail "a plain line passed over was spoken of: $(< "$work/out")"
[ "$(< "$XDG_STATE_HOME/pi-journal-pain/cursor")" = t1 ] || fail "a plain line moved the cursor"

# A line asked wrongly is passed over, said so, and its cursor still kept;
# the line after it is said.
{
  line w1 OWN_PAIN mended SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "A window came back"
  line w2 OWN_PAIN failed SYSLOG_IDENTIFIER portal
  line w3 OWN_PAIN failed OWN_PAIN_WORDS "A join did not begin again"
  line w4 OWN_PAIN failed SYSLOG_IDENTIFIER "--help" OWN_PAIN_WORDS "A window failed"
  line w5 OWN_PAIN failed SYSLOG_IDENTIFIER "a b" OWN_PAIN_WORDS "A window failed"
  line w6 OWN_PAIN failed SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS null
  line w7 OWN_PAIN failed SYSLOG_IDENTIFIER "$(printf 'p%.0s' {1..61})" OWN_PAIN_WORDS "Too long"
  portal w8 failed "A window failed"
  line w9 OWN_PAIN mended SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "A window came back"
} > "$LINES"
run 0
counted "met|failed|portal|A window failed|0"
printed "neither failed nor refused"
printed "no name the count takes"
printed "came without words"
last=$(< "$XDG_STATE_HOME/pi-journal-pain/cursor")
[ "$last" = w9 ] || fail "a passed-over line's cursor wasn't kept"

# Words are said a hundred and sixty letters long at most, a tab in them a space.
long=$(printf 'w%.0s' {1..200})
{
  portal l1 failed "$long"
  portal l2 failed 'A tab\there'
} > "$LINES"
run 0
counted "met|failed|portal|${long:0:160}|0" "met|failed|portal|A tab here|0"

# One program's one pain is said six times an hour; another is said beside it.
{
  for at in 1 2 3 4 5 6 7 8; do portal "s$at" failed "A join did not begin again"; done
  portal s9 failed "A window failed"
  line s10 OWN_PAIN failed SYSLOG_IDENTIFIER mycelium OWN_PAIN_WORDS "A join did not begin again"
} > "$LINES"
run 0
count=$(grep -c "|portal|A join did not begin again|" "$said")
[ "$count" -eq 6 ] || fail "one pain was said $count times in an hour, not 6"
grep -qxF "met|failed|portal|A window failed|0" "$said" || fail "a second pain went unsaid"
grep -qxF "met|failed|mycelium|A join did not begin again|0" "$said" ||
  fail "a second program's pain went unsaid"

# The count failing fails nothing, and is said.
portal f1 failed "A window failed" > "$LINES"
COUNT_ENDS=1 run 0
counted "met|failed|portal|A window failed|0"
printed "couldn't be told"

# A follower that ended failing ends it alike, its cursor forgotten.
: > "$LINES"
JOURNAL_ENDS=1 run 1
[ ! -e "$XDG_STATE_HOME/pi-journal-pain/cursor" ] || fail "a failed follower's cursor was kept"

# Each way of asking, and the status it should end with.
refuses() {
  local want=$1 got=0
  shift
  "$hears" "$@" > /dev/null 2>&1 || got=$?
  [ "$got" -eq "$want" ] || fail "asked with [$*] it ended $got, not $want"
}
refuses 64
refuses 64 "$work/own-pain.mjs" "$work/journalctl"
refuses 64 "$work/own-pain.mjs" "$work/journalctl" "$work/lines.json" more
refuses 66 "$work/own-pain.mjs" "$work/journalctl" "$work/no-such-table.json"
refuses 0 --help
refuses 0 -h
