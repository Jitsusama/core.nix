#!/usr/bin/env bash
# Holds heard.sh to what its unit needs of it: a line of the journal that
# carries the two fields said into the count under its program's name, as
# failed or refused, with its fixed words and nothing of its MESSAGE; a
# line with another kind, no words, no name or a name the count wouldn't
# take passed over, saying so, and the lines after it still said; one
# written from among the sessions, or from no place the journal says,
# passed over; a plain line said as its
# row tells where the journal says the row's process wrote it in the
# row's unit and it opens as the row says and holds its every word, and
# passed over in silence otherwise, whatever identifier it carries; the
# journal asked for the account's lines with either kind and the table's
# processes' lines, from now where no cursor is kept or the kept one
# can't be read, and after the kept one where it can; the cursor of the
# last pain handled kept, counted or not; a pain read over an hour late
# passed over; one pain said six times in an hour, one program twelve
# and all of them thirty, beginning again with the next hour; the count
# failing failing nothing; a follower that ended failing ending it alike
# with its cursor kept; 64 for a wrong asking and 66 for a table that
# can't be read. Given the table the unit is given, every row of it is
# held to count a line made of its own words.
#
# Usage: hears-a-pain.sh PI-JOURNAL-PAIN READING [TABLE]
#
# The count's script and the journalctl here are stand-ins: the one adds
# the words it was given to a file, the other keeps what it was asked and
# prints the lines the case laid, as the journal gives them. The table is
# one row of the node's.
set -euo pipefail

hears=$1
reading=$2
built=${3:-}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
said="$work/said"
export XDG_STATE_HOME="$work/state"
export SAID="$said" ASKED="$work/asked" TRIED="$work/tried" LAID="$work/laid"
cursor="$XDG_STATE_HOME/pi-journal-pain/cursor"

cat > "$work/own-pain.mjs" << 'EOF'
import { appendFileSync, readFileSync } from "node:fs";
const read = readFileSync(0, "utf8").length;
appendFileSync(process.env.SAID, `${process.argv.slice(2).join("|")}|${read}\n`);
process.exit(Number(process.env.COUNT_ENDS ?? 0));
EOF
# A build's sandbox has no env to find bash by, so the line names it. Asked
# to follow, it prints the lines laid; asked otherwise, it is being tried
# for whether it reads a cursor.
bash=$(command -v bash)
printf '#!%s\n' "$bash" > "$work/journalctl"
cat >> "$work/journalctl" << 'EOF'
case " $* " in
*" --follow "*)
  printf '%s\n' "$*" > "$ASKED"
  cat "$LAID"
  exit "${JOURNAL_ENDS:-0}"
  ;;
*)
  printf '%s\n' "$*" > "$TRIED"
  exit "${CURSOR_READS:-0}"
  ;;
esac
EOF
chmod +x "$work/journalctl"
cat > "$work/lines.json" << 'EOF'
{"sessions": ["agents", "jobs"],
 "lines": [{"program": "mycelium", "comm": "mycelium", "unit": "mycelium",
            "opens": "told ", "holds": [" lanes ended with no end asked"],
            "kind": "failed", "words": "Lanes ended with no end asked"}]}
EOF
echo '{"sessions": [], "lines": []}' > "$work/no-lines.json"

fail() {
  echo "hears-a-pain: $*" >&2
  if [ -s "$work/out" ]; then
    echo "  what the last run said:" >&2
    cat "$work/out" >&2
  fi
  exit 1
}

# A line as the journal gives one, written from a window of the person's:
# its cursor, then a field and its value in turn, a value of `null`
# standing for a field journald gave as bytes or not at all.
window="/user.slice/user-1000.slice/user@1000.service/app.slice/kitty-1.scope"
sessions="/user.slice/user-1000.slice/user@1000.service/agents.slice/pi-host-a.service"
jobs="/user.slice/user-1000.slice/user@1000.service/jobs.slice/jobs-work.slice/run-1.scope"
line() {
  local at=$1 out
  shift
  out="{\"__CURSOR\":\"$at\",\"MESSAGE\":\"over 0AB12C its join failed after 61 s\""
  out+=",\"_SYSTEMD_CGROUP\":\"$window\""
  while [ "$#" -gt 0 ]; do
    if [ "$2" = null ]; then out+=",\"$1\":[1,2]"; else out+=",\"$1\":\"$2\""; fi
    shift 2
  done
  printf '%s}\n' "$out"
}
# A pain of the portal's, as it would write one, with any more fields.
portal() {
  local at=$1 kind=$2 words=$3
  shift 3
  line "$at" OWN_PAIN "$kind" SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "$words" "$@"
}
# A plain line: its cursor, the process and the unit the journal says
# wrote it, the identifier it carries and what it said.
plain() {
  printf '{"__CURSOR":"%s","_COMM":"%s","_SYSTEMD_USER_UNIT":"%s"' "$1" "$2" "$3"
  printf ',"SYSLOG_IDENTIFIER":"%s","MESSAGE":"%s"}\n' "$4" "$5"
}

# Runs it over the lines laid, with the table or the one named, and holds
# that it ended `want`.
run() {
  local want=$1 table=${2:-$work/lines.json} ended=0
  rm -f "$said"
  "$hears" "$work/own-pain.mjs" "$work/journalctl" "$table" "$reading" > "$work/out" 2>&1 ||
    ended=$?
  [ "$ended" -eq "$want" ] || fail "it ended $ended, not $want"
}
# Holds what the count was given to these lines, each ending in how much
# of the journal's lines the count's own input held: none.
counted() {
  local want got=""
  want=$(printf '%s\n' "$@")
  [ ! -e "$said" ] || got=$(< "$said")
  [ "$got" = "$want" ] || fail "the count was given [$got], not [$want]"
}
# Holds the count to having been given this many lines holding these
# words, and fails saying what wasn't so otherwise.
times() {
  local found=0
  [ ! -e "$said" ] || found=$(grep -cF "$2" "$said") || true
  [ "$found" -eq "$1" ] || fail "$3: [$2] was said $found times, not $1"
}
# Holds what the last run printed to holding these words.
printed() {
  grep -qF "$1" "$work/out" || fail "the last run didn't print [$1]"
}

# Each kind is said under the program's name, with its words alone.
{
  portal c1 failed "A join did not begin again"
  portal c2 refused "A window was refused"
} > "$LAID"
run 0
counted "met|failed|portal|A join did not begin again|0" "met|refused|portal|A window was refused|0"
# With no cursor kept it asked from now, for the account's lines of either
# kind and the lines of the table's process.
asked=$(< "$ASKED")
either="OWN_PAIN=failed OWN_PAIN=refused"
want="--user --follow --output=json --lines=0 $either + _COMM=mycelium"
[ "$asked" = "$want" ] || fail "the journal was asked [$asked], not [$want]"
# The last line's cursor is kept, tried, and the next start begins after it.
[ "$(< "$cursor")" = c2 ] || fail "the last cursor wasn't kept"
portal c3 failed "A join did not begin again" > "$LAID"
run 0 "$work/no-lines.json"
asked=$(< "$ASKED")
want="--user --follow --output=json --after-cursor=c2 $either"
[ "$asked" = "$want" ] || fail "with a cursor kept the journal was asked [$asked], not [$want]"
tried=$(< "$TRIED")
[ "$tried" = "--user --quiet --lines=0 --after-cursor=c2" ] ||
  fail "the kept cursor was tried with [$tried]"

# A cursor the journal no longer reads is forgotten, said so, and the
# journal followed from now.
: > "$LAID"
CURSOR_READS=1 run 0
printed "no longer reads the cursor"
asked=$(< "$ASKED")
case "$asked" in
*" --lines=0 "*) ;;
*) fail "with a cursor it can't read the journal was asked [$asked]" ;;
esac
[ ! -e "$cursor" ] || fail "a cursor the journal can't read was kept"

# A plain line is said as its row tells where the journal says the row's
# process wrote it in the row's unit, or in one named for it and a realm,
# whatever its identifier. One of another process or another unit, one
# that only carries the identifier, one that holds the words but opens
# otherwise and one of no row are passed over in silence, their cursors
# not kept.
ended="told 0AB12C of 3 lanes ended with no end asked, 2 of them confirmed"
{
  plain t1 mycelium mycelium.service bash "$ended"
  plain t2 mycelium mycelium-home.service starts-its-link "$ended"
  plain t3 cat mycelium.service mycelium "$ended"
  plain t4 mycelium run-p1-i2.scope mycelium "$ended"
  plain t5 mycelium myceliumx.service mycelium "$ended"
  plain t6 mycelium mycelium.service mycelium "a cell said: $ended"
  plain t7 mycelium mycelium.service mycelium "told 0AB12C of what it asked"
  plain t8 mycelium mycelium.service mycelium "the link over ssh tern failed: no route"
} > "$LAID"
run 0
counted "met|failed|mycelium|Lanes ended with no end asked|0" \
  "met|failed|mycelium|Lanes ended with no end asked|0"
[ ! -s "$work/out" ] || fail "a plain line passed over was spoken of"
[ "$(< "$cursor")" = t2 ] || fail "a plain line passed over moved the cursor"

# A line asked wrongly is passed over, said so, and its cursor still kept;
# the line after it is said. So is one written from among the sessions.
{
  line w1 OWN_PAIN mended SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "A window came back"
  line w2 OWN_PAIN failed SYSLOG_IDENTIFIER portal
  line w3 OWN_PAIN failed OWN_PAIN_WORDS "A join did not begin again"
  line w4 OWN_PAIN failed SYSLOG_IDENTIFIER "--help" OWN_PAIN_WORDS "A window failed"
  line w5 OWN_PAIN failed SYSLOG_IDENTIFIER "a b" OWN_PAIN_WORDS "A window failed"
  line w6 OWN_PAIN failed SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS null
  line w7 OWN_PAIN failed SYSLOG_IDENTIFIER "$(printf 'p%.0s' {1..61})" OWN_PAIN_WORDS "Too long"
  portal w8 failed "A session said so" _SYSTEMD_CGROUP "$sessions"
  portal w9 failed "A job said so" _SYSTEMD_CGROUP "$jobs"
  portal w10 failed "Nowhere said so" _SYSTEMD_CGROUP null
  portal w12 failed "A window failed"
  line w11 OWN_PAIN mended SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "A window came back"
} > "$LAID"
run 0
counted "met|failed|portal|A window failed|0"
printed "neither failed nor refused"
printed "no name the count takes"
printed "came without words"
printed "from among the sessions"
[ "$(< "$cursor")" = w11 ] || fail "a passed-over line's cursor wasn't kept"

# Words are said a hundred and sixty letters long at most, a tab or a
# backslash in them a space, and words of one hyphen as they are.
long=$(printf 'w%.0s' {1..200})
{
  portal l1 failed "$long"
  portal l2 failed 'A tab\there'
  portal l3 failed 'A slash\\\\here'
  portal l4 failed '-'
} > "$LAID"
run 0
counted "met|failed|portal|${long:0:160}|0" "met|failed|portal|A tab here|0" \
  "met|failed|portal|A slash  here|0" "met|failed|portal|-|0"

# A pain read over an hour after it was written is passed over, said so.
portal o1 failed "A window failed" __REALTIME_TIMESTAMP 1000000 > "$LAID"
run 0
counted
printed "over an hour after it was written"

# One pain is said six times an hour, one program twelve, and all of them
# thirty; lines written in another hour begin each again.
now=$(date +%s)
{
  for at in 1 2 3 4 5 6 7 8; do portal "s$at" failed "A join did not begin again"; done
  for at in 1 2 3 4 5 6 7 8; do portal "v$at" failed "A window failed $at"; done
  for at in 1 2 3 4 5 6 7 8 9 10 11 12 13; do
    line "x$at" OWN_PAIN failed SYSLOG_IDENTIFIER mycelium OWN_PAIN_WORDS "A link stayed down $at"
  done
  for at in 1 2 3 4 5 6 7 8; do
    line "y$at" OWN_PAIN failed SYSLOG_IDENTIFIER launcher OWN_PAIN_WORDS "A row was lost $at"
  done
  portal n1 failed "A join did not begin again" __REALTIME_TIMESTAMP "${now}000000"
} > "$LAID"
run 0
times 7 "|portal|A join did not begin again|" "one pain is said six times an hour, once in the next"
times 13 "|portal|" "one program is said twelve times an hour"
times 12 "|mycelium|" "a second program is said twelve times beside it"
times 6 "|launcher|" "the programs together are said thirty times an hour"

# The count failing fails nothing, and is said.
portal f1 failed "A window failed" > "$LAID"
COUNT_ENDS=1 run 0
counted "met|failed|portal|A window failed|0"
printed "couldn't be told"

# A follower that ended failing ends it alike, its cursor kept for the next.
: > "$LAID"
JOURNAL_ENDS=1 run 1
[ "$(< "$cursor")" = f1 ] || fail "a failed follower's cursor wasn't kept"

# Every row of the table the unit is given counts a line made of its own
# words, written by its process in its unit.
if [ -n "$built" ]; then
  rm -f "$cursor"
  jq --compact-output '.lines | to_entries[] | {
    __CURSOR: "b\(.key)", _COMM: .value.comm, _SYSTEMD_USER_UNIT: "\(.value.unit).service",
    SYSLOG_IDENTIFIER: "bash", MESSAGE: ((.value.opens // "") + "X" + (.value.holds | join("X")))
  }' "$built" > "$LAID"
  run 0 "$built"
  want=$(jq --raw-output '.lines[] | "met|\(.kind)|\(.program)|\(.words)|0"' "$built")
  [ -n "$want" ] || fail "the table the unit is given holds no row"
  [ "$(< "$said")" = "$want" ] || fail "the unit's table counted [$(< "$said")], not [$want]"
fi

# Each way of asking, and the status it should end with.
refuses() {
  local want=$1 got=0
  shift
  "$hears" "$@" > /dev/null 2>&1 || got=$?
  [ "$got" -eq "$want" ] || fail "asked with [$*] it ended $got, not $want"
}
refuses 64
refuses 64 "$work/own-pain.mjs" "$work/journalctl" "$work/lines.json"
refuses 64 "$work/own-pain.mjs" "$work/journalctl" "$work/lines.json" "$reading" more
refuses 66 "$work/own-pain.mjs" "$work/journalctl" "$work/no-such-table.json" "$reading"
refuses 0 --help
refuses 0 -h
