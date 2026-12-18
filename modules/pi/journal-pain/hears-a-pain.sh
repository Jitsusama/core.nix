#!/usr/bin/env bash
# Holds heard.sh to what its unit needs of it: a line of the journal that
# carries the two fields said into the count under its program's name, as
# failed or refused, with its fixed words and nothing of its MESSAGE, by
# the count's script as it really lies; a line with no words, no name or
# a name the count wouldn't take passed over, saying so once, and the
# lines after it still said; one written from a unit of the agents', or
# from no place the journal says, passed over by its program's name, and
# one from the person's own part of those or from a window among them
# said; a plain line said as its row tells where the journal says the
# row's process wrote it in the row's unit and slice and it opens as the
# row says and holds its every word, and passed over in silence
# otherwise, whatever identifier it carries, and said as counted where
# its row says its program counted it; the journal asked for the
# account's lines with either kind and the table's processes' lines, from
# now where no cursor is kept or the kept one can't be taken, after the
# kept one where it can, and for the last hour where it is older; the
# cursor of the last line handled kept, counted or not, and never through
# a link; a pain read over an hour late passed over; one pain, known as
# the count knows it, said six times in an hour, one writer twelve
# whatever names its lines carry and all of them twenty, the first past
# each said, beginning again with the next hour; the count failing
# failing nothing; a follower that ended failing ending it alike with
# its cursor kept; a plain line journald kept as bytes read by its plain
# letters; 64 for a wrong asking and 66 for a table that can't be
# read. Given the table the unit is given, every row of it is held to
# count a line made of its own words, and every place of the agents' in
# it to be heard from by no line.
#
# Usage: hears-a-pain.sh PI-JOURNAL-PAIN READING [TABLE]
#
# The count's script and the journalctl here are stand-ins: the one adds
# the words it was given to a file, the other keeps what it was asked and
# prints the lines the case laid that the journal would give for what
# heard.sh asks: those with either kind, and every plain line. The table
# is rows of the node's, one with an opening, one without, and one its
# program counted to a bar of its own among them, and one of a shell
# that colours its lines, which journald then keeps as bytes.
set -euo pipefail

hears=$1
reading=$2
built=${3:-}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
said="$work/said"
export XDG_STATE_HOME="$work/state"
export SAID="$said" ASKED="$work/asked" TRIED="$work/tried" LAID="$work/laid"
export RAN_AS="$work/ran-as"
cursor="$XDG_STATE_HOME/pi/journal-pain/cursor"

cat > "$work/own-pain.mjs" << 'EOF'
import { appendFileSync, readFileSync, writeFileSync } from "node:fs";
const read = readFileSync(0, "utf8").length;
appendFileSync(process.env.SAID, `${process.argv.slice(2).join("|")}|${read}\n`);
writeFileSync(process.env.RAN_AS, process.argv[1]);
process.exit(Number(process.env.COUNT_ENDS ?? 0));
EOF
# The count's script is given through a link, as a machine's harness is.
mkdir "$work/current"
ln -s "$work/own-pain.mjs" "$work/current/own-pain.mjs"
# A build's sandbox has no env to find bash by, so the line names it. Asked
# to follow, it prints the lines laid that carry either kind or are the
# node's; asked otherwise, it is being tried for whether it takes a cursor.
bash=$(command -v bash)
printf '#!%s\n' "$bash" > "$work/journalctl"
cat >> "$work/journalctl" << 'EOF'
case " $* " in
*" --follow "*)
  printf '%s\n' "$*" > "$ASKED"
  jq --compact-output 'select(
    (.OWN_PAIN | type) != "string" or .OWN_PAIN == "failed" or .OWN_PAIN == "refused"
    or ._COMM == "mycelium"
  )' "$LAID"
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
{"agents": ["agents.slice/pi-host-", "agents.slice/mycelium-pi-", "jobs.slice/",
            "offload.slice/", "shared.slice/"],
 "persons": ["jobs.slice/jobs-awaited.slice/"],
 "lines": [{"program": "mycelium", "comm": "mycelium", "unit": "mycelium", "slice": "agents",
            "opens": "told ", "holds": [" lanes ended with no end asked"],
            "kind": "failed", "words": "Lanes ended with no end asked"},
           {"program": "mycelium", "comm": "mycelium", "unit": "mycelium", "slice": "agents",
            "holds": [" runs ten minutes after this node relayed an end of it"],
            "kind": "failed", "words": "A session ran on after its end was relayed"},
           {"program": "mycelium", "comm": "mycelium", "unit": "mycelium", "slice": "agents",
            "opens": "mycelium: ", "named": true, "counted": true,
            "holds": ["was refused 3 times this UTC day on this machine"],
            "ends": "refusal counts as a pain of the machine",
            "kind": "refused", "words": "was refused at its bar"},
           {"program": "mycelium", "comm": "mycelium", "unit": "mycelium", "slice": "agents",
            "opens": "the link over ",
            "holds": [" has stayed down ", " while another link of this node's stood"],
            "lacks": [" failed: "],
            "kind": "failed", "words": "A link stayed down while another stood"},
           {"program": "mycelium", "comm": "mycelium", "unit": "mycelium", "slice": "agents",
            "opens": "lane: ", "named": true, "holds": ["was left"], "ends": "unasked",
            "kind": "failed", "words": "was left unasked"},
           {"program": "shell", "comm": ".shell-wra", "unit": "shell", "slice": "session",
            "logged": "  INFO qml: ", "opens": "sessions: own pain: ",
            "holds": ["A held bell rang at a later raising"],
            "kind": "failed", "words": "A held bell rang at a later raising"},
           {"program": "shell", "comm": ".shell-wra", "unit": "shell", "slice": "session",
            "logged": "  INFO qml: ", "opens": "sessions: own pain: ",
            "holds": ["An ask rang again under another want"],
            "kind": "failed", "words": "An ask rang again under another want"}]}
EOF
echo '{"agents": [], "persons": [], "lines": []}' > "$work/no-lines.json"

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
manager="/user.slice/user-1000.slice/user@1000.service"
window="$manager/app.slice/kitty-1.scope"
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
# wrote it, the identifier it carries, what it said and the slice the
# unit stands in, the node's own where none is given, and when it was
# written, where that is given.
plain() {
  printf '{"__CURSOR":"%s","_COMM":"%s","_SYSTEMD_USER_UNIT":"%s"' "$1" "$2" "$3"
  printf ',"_SYSTEMD_CGROUP":"%s/%s/%s"' "$manager" "${6:-agents.slice}" "$3"
  [ -z "${7:-}" ] || printf ',"__REALTIME_TIMESTAMP":"%s000000"' "$7"
  printf ',"SYSLOG_IDENTIFIER":"%s","MESSAGE":"%s"}\n' "$4" "$5"
}
# A line of the shell's as journald keeps one that holds a colour: its
# cursor, then what it said, given as the bytes of it.
coloured() {
  jq --compact-output --null-input --arg at "$1" --arg said "$2" --arg place \
    "$manager/session.slice/shell.service" '{
      __CURSOR: $at, _COMM: ".shell-wra", _SYSTEMD_USER_UNIT: "shell.service",
      _SYSTEMD_CGROUP: $place, SYSLOG_IDENTIFIER: "shell-hands-over",
      MESSAGE: ($said | explode)
    }'
}

# Runs it over the lines laid, with the table or the one named, and holds
# that it ended `want`.
run() {
  local want=$1 table=${2:-$work/lines.json} ended=0
  rm -f "$said" "$TRIED"
  "$hears" "$work/current/own-pain.mjs" "$work/journalctl" "$table" "$reading" \
    > "$work/out" 2>&1 || ended=$?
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
# Holds what the last run printed to holding these words, this often
# where a number is given.
printed() {
  local found=0
  found=$(grep -cF "$1" "$work/out") || true
  [ "$found" -ge 1 ] || fail "the last run didn't print [$1]"
  [ -z "${2:-}" ] || [ "$found" -eq "$2" ] || fail "the last run printed [$1] $found times, not $2"
}
# Holds what the journal was last asked to holding these words.
asked_for() {
  local asked
  asked=$(< "$ASKED")
  case " $asked " in
  *" $1 "*) ;;
  *) fail "$2: the journal was asked [$asked]" ;;
  esac
}

# Each kind is said under the program's name, with its words alone, by
# the count's script where it really lies and not through its link.
{
  portal c1 failed "A join did not begin again"
  portal c2 refused "A window was refused"
} > "$LAID"
run 0
counted "met|failed|portal|A join did not begin again|0" "met|refused|portal|A window was refused|0"
real=$(realpath "$work/own-pain.mjs")
[ "$(< "$RAN_AS")" = "$real" ] ||
  fail "the count's script was run as [$(< "$RAN_AS")], through its link"
# With no cursor kept it asked from now, for the account's lines of either
# kind and the lines of the table's process.
asked=$(< "$ASKED")
either="OWN_PAIN=failed OWN_PAIN=refused"
want="--user --follow --output=json --lines=0 $either + _COMM=.shell-wra _COMM=mycelium"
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

# A cursor the journal won't take is said so and left where it is, since a
# journal that can't be read refuses a good one too; the journal is
# followed from now.
: > "$LAID"
CURSOR_READS=1 run 0
printed "the journal won't take it"
asked_for --lines=0 "with a cursor it won't take"
[ "$(< "$cursor")" = c3 ] || fail "a cursor the journal wouldn't take was forgotten"

# A cursor over an hour old is neither tried nor followed from: the last
# hour is asked for, which is all that isn't stale.
touch -d '2 hours ago' "$cursor"
run 0
asked_for --since=-1h "with a cursor over an hour old"
[ ! -e "$TRIED" ] || fail "a cursor over an hour old was tried"

# A link where the cursor is kept, or where it is written before it is
# moved there, is never read or written through: none is kept that run.
rm -f "$cursor"
portal k1 failed "A window failed" > "$LAID"
ln -s "$work/elsewhere" "$cursor"
run 0
printed "A link stands where the cursor is kept"
asked_for --lines=0 "with a link for a cursor"
rm -f "$cursor"
ln -s "$work/elsewhere" "$cursor.new"
run 0
printed "A link stands where the cursor is kept"
[ ! -e "$work/elsewhere" ] || fail "the cursor was written through a link"
rm -f "$cursor.new"
# A folder there stops nothing either: the pain is still said.
mkdir "$cursor"
run 0
counted "met|failed|portal|A window failed|0"
rm -rf "$cursor"

# A plain line is said as its row tells where the journal says the row's
# process wrote it in the row's unit, or in one named for it and a realm,
# whatever its identifier. One of another process or another unit, one
# that only carries the identifier, one in the row's unit started in
# another slice, as an agent's command would start it, one that holds the
# words but opens otherwise and one of no row are passed over in silence,
# their cursors not kept. Known wrong, held here so it is seen: a row
# with no opening counts a line that only quotes its words. A line its
# program counted to a bar of its own is said as counted, not as met,
# with the one word it names before its row's words, so two kinds are
# two pains; the same line come in from another machine, behind where it
# came from, one whose name is no name's letters, one whose words don't
# follow its name and one that goes on past its end, as a line that opens
# as the node's and then says a file's name would, are passed over. A
# line that names what it is about and was not counted is said as met.
# A way that stayed down while another link stood is said. The line
# another machine sent of its own way is not, nor one that opens the
# same and holds only one of the row's two words, nor the dial that
# failed, which opens the same and ends in the far end's words, though
# those quote both.
ended="told 0AB12C of 3 lanes ended with no end asked, 2 of them confirmed"
ran="0AB12C on tern runs ten minutes after this node relayed an end of it, so"
barred="was refused 3 times this UTC day on this machine, the bar at which a"
barred+=" refusal counts as a pain of the machine"
stayed="the link over ssh tern has stayed down 5 minutes while another link of this node's"
stayed+=" stood: it stood before, and this node goes on dialling it"
{
  plain t1 mycelium mycelium.service bash "$ended"
  plain t2 mycelium mycelium-home.service starts-its-link "$ended"
  plain t3 cat mycelium.service mycelium "$ended"
  plain t4 mycelium run-p1-i2.scope mycelium "$ended"
  plain t5 mycelium myceliumx.service mycelium "$ended"
  plain t6 mycelium mycelium.service mycelium "a cell said: $ended"
  plain t7 mycelium mycelium.service mycelium "told 0AB12C of what it asked"
  plain t8 mycelium mycelium.service mycelium "the link over ssh tern failed: no route"
  plain t9 mycelium mycelium-x.service mycelium "$ended" jobs.slice/jobs-work.slice
  plain t10 mycelium mycelium.service mycelium "$ran"
  plain t11 mycelium mycelium.service mycelium "a worker said: $ran"
  plain t12 mycelium mycelium.service mycelium "told 0AB12C of what it asked"
  plain t13 mycelium mycelium.service mycelium "mycelium: link:run $barred"
  plain t14 mycelium mycelium.service mycelium "link to tern: mycelium: link:run $barred"
  plain t15 mycelium mycelium.service mycelium "mycelium: Link/Run $barred"
  plain t16 mycelium mycelium.service mycelium "mycelium: link:run said tern $barred"
  plain t17 mycelium mycelium.service mycelium "mycelium: socket:sprout-there $barred"
  plain t18 mycelium mycelium.service mycelium "mycelium: x:y $barred.done.json in a folder"
  plain t18a mycelium mycelium.service mycelium "$stayed"
  plain t18b mycelium mycelium.service mycelium "link to tern: $stayed"
  plain t18c mycelium mycelium.service mycelium "the link over ssh tern has stayed down a while"
  plain t18d mycelium mycelium.service mycelium \
    "the link over ssh tern failed: tern said: it has stayed down ${stayed#*has stayed down }"
  plain t19 mycelium mycelium.service mycelium "lane: tern was left by its cell unasked"
  plain t20 mycelium mycelium.service mycelium "told 0AB12C of what it asked"
} > "$LAID"
run 0
counted "met|failed|mycelium|Lanes ended with no end asked|0" \
  "met|failed|mycelium|Lanes ended with no end asked|0" \
  "met|failed|mycelium|A session ran on after its end was relayed|0" \
  "met|failed|mycelium|A session ran on after its end was relayed|0" \
  "counted|refused|mycelium|link:run was refused at its bar|0" \
  "counted|refused|mycelium|socket:sprout-there was refused at its bar|0" \
  "met|failed|mycelium|A link stayed down while another stood|0" \
  "met|failed|mycelium|tern was left unasked|0"
[ ! -s "$work/out" ] || fail "a plain line passed over was spoken of"
[ "$(< "$cursor")" = t19 ] || fail "a plain line passed over moved the cursor"

# A line journald kept as bytes, as it keeps every line of a program that
# colours what it writes, is read with each colour taken out whole and
# every other byte that is no plain letter as a space: it is said as its
# row tells where what is left opens as the program's logger does and
# then as the row says, and holds its words. So is the same line come as
# text, from a shell that colours nothing, and one with a tab where the
# row's opening has a space. Passed over: one of the shell's with other
# words; the row's line written by another process; one whose bytes are
# not all numbers; one of the shell's that only quotes the row's line,
# as it quotes what a session said; and one with a byte that is no plain
# letter inside a word, which read as nothing would make the word whole.
# Two rows of one program that open alike are told apart by their words:
# the second's line is said as the second tells, not as the first.
shown=$'\e[32m  INFO\e[97m qml\e[0m: '
rang="sessions: own pain: A held bell rang at a later raising"
tab=$'\t'
{
  coloured b1 "${shown}${rang}"
  coloured b2 "${shown}sessions: own pain: a row was drawn late"
  plain b3 mycelium mycelium.service mycelium "  INFO qml: $rang"
  coloured b4 "${shown}${rang}" | jq --compact-output '.MESSAGE += ["s"]'
  plain b5 .shell-wra shell.service shell-hands-over "  INFO qml: $rang" session.slice
  coloured b6 "${shown}sessions: a want of 0AB12C said \"${rang}\""
  coloured b7 "${shown}${rang/bell/be\\ll}" |
    jq --compact-output '.MESSAGE |= map(if . == 92 then 195, 169 else . end)'
  coloured b8 "${shown}${rang/pain: /pain:$tab}"
  coloured b10 "${shown}sessions: own pain: An ask rang again under another want"
  coloured b9 "${shown}sessions: a want of 0AB12C was heard"
} > "$LAID"
run 0
counted "met|failed|shell|A held bell rang at a later raising|0" \
  "met|failed|shell|A held bell rang at a later raising|0" \
  "met|failed|shell|A held bell rang at a later raising|0" \
  "met|failed|shell|An ask rang again under another want|0"
[ ! -s "$work/out" ] || fail "a line kept as bytes that was passed over was spoken of"
[ "$(< "$cursor")" = b10 ] || fail "a line kept as bytes that was passed over moved the cursor"

# A line asked wrongly is passed over, said so once for each way, and its
# cursor still kept; the line after it is said. So is one written from a
# unit of the agents', by its program's name. A window that stands among
# the agents' hosts and the person's own part of the jobs slice are no
# unit of theirs, and a pain written there is said. A line of another
# kind is never the journal's to give, unless the node's own process
# wrote it.
{
  line w1 OWN_PAIN mended SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "A window came back" \
    _COMM mycelium
  line w2 OWN_PAIN failed SYSLOG_IDENTIFIER portal
  line w3 OWN_PAIN failed OWN_PAIN_WORDS "A join did not begin again"
  line w4 OWN_PAIN failed SYSLOG_IDENTIFIER "--help" OWN_PAIN_WORDS "A window failed"
  line w5 OWN_PAIN failed SYSLOG_IDENTIFIER "a b" OWN_PAIN_WORDS "A window failed"
  line w6 OWN_PAIN failed SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS null
  line w6b OWN_PAIN failed SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS null |
    jq --compact-output '.OWN_PAIN_WORDS = ("A window was given as bytes" | explode)'
  line w7 OWN_PAIN failed SYSLOG_IDENTIFIER "$(printf 'p%.0s' {1..61})" OWN_PAIN_WORDS "Too long"
  portal w8 failed "A host said so" _SYSTEMD_CGROUP "$manager/agents.slice/pi-host-a.service"
  portal w9 failed "A job said so" _SYSTEMD_CGROUP "$manager/jobs.slice/jobs-work.slice/run-1.scope"
  portal w10 failed "A held one said so" _SYSTEMD_CGROUP "$manager/agents.slice/mycelium-pi-a.scope"
  portal w11 failed "A walk said so" _SYSTEMD_CGROUP "$manager/shared.slice/push-walk-3.scope"
  portal w12 failed "A lender said so" _SYSTEMD_CGROUP "$manager/offload.slice/run-2.scope"
  portal w13 failed "Nowhere said so" _SYSTEMD_CGROUP null
  portal w14 failed "A window failed" _SYSTEMD_CGROUP "$manager/agents.slice/kitty-7.scope"
  portal w15 failed "A join was not made again" \
    _SYSTEMD_CGROUP "$manager/jobs.slice/jobs-awaited.slice/awaited.service"
  line w16 OWN_PAIN mended SYSLOG_IDENTIFIER portal OWN_PAIN_WORDS "A window came back"
} > "$LAID"
run 0
counted "met|failed|portal|A window failed|0" "met|failed|portal|A join was not made again|0"
printed "neither failed nor refused" 1
printed "no name the count takes" 1
printed "came without words"
printed "A pain of portal was written from one of the agents' own units" 1
printed "A pain of portal came from no place the journal could say" 1
[ "$(< "$cursor")" = w15 ] || fail "a passed-over line's cursor wasn't kept"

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

# A pain read over an hour after it was written is passed over, said so;
# one read just within the hour is said.
now=$(date +%s)
{
  portal o1 failed "A window failed" __REALTIME_TIMESTAMP 1000000
  portal o2 failed "A window failed" __REALTIME_TIMESTAMP "$((now - 3900))000000"
  portal o3 failed "A join did not begin again" __REALTIME_TIMESTAMP "$((now - 3300))000000"
} > "$LAID"
run 0
counted "met|failed|portal|A join did not begin again|0"
printed "over an hour after it was written" 1

# One pain is said six times an hour, a number that moves in its words
# making it no other pain; one writer twelve; and all of them twenty, the
# first past each said. Lines written in the next hour begin each again.
# The lines carry the time they were written, as the journal's all do.
at=(__REALTIME_TIMESTAMP "${now}000000")
{
  for n in 1 2 3 4 5 6 7 8; do portal "s$n" failed "A join did not begin again" "${at[@]}"; done
  for n in 1 2 3 4 5 6 7 8; do portal "v$n" failed "A window failed $n times" "${at[@]}"; done
  for n in 1 2; do portal "u$n" failed "A row was lost" "${at[@]}"; done
  for n in 1 2 3 4 5 6 7 8; do
    line "x$n" OWN_PAIN failed SYSLOG_IDENTIFIER launcher OWN_PAIN_WORDS "A row was lost" "${at[@]}"
  done
  for n in 1 2 3 4; do
    line "y$n" OWN_PAIN failed SYSLOG_IDENTIFIER bell OWN_PAIN_WORDS "A ring went unheard" \
      "${at[@]}"
  done
  portal n1 failed "A join did not begin again" __REALTIME_TIMESTAMP "$((now + 3600))000000"
} > "$LAID"
run 0
times 7 "|portal|A join did not begin again|" "one pain is said six times an hour, once in the next"
times 6 "|portal|A window failed " "a number that moves makes no other pain"
times 0 "|portal|A row was lost|" "one writer is said twelve times an hour"
times 6 "|launcher|" "a second writer's pain is said six times beside it"
times 2 "|bell|" "the writers together are said twenty times an hour"
printed "A pain of portal was said 6 times this hour" 2
printed "Pains written by portal were said 12 times this hour" 1
printed "Pains from the journal were said 20 times this hour" 1

# A writer is who the journal says wrote the line, whatever name each of
# its lines gives itself: thirteen names from one process are twelve said.
{
  for name in a b c d e f g h i j k l m; do
    line "z$name" OWN_PAIN failed SYSLOG_IDENTIFIER "named-$name" _COMM logger \
      OWN_PAIN_WORDS "The $name thing failed" "${at[@]}"
  done
} > "$LAID"
run 0
times 12 "met|failed|named-" "one process under thirteen names is said twelve times"
printed "Pains written by logger were said 12 times this hour" 1

# A line its program counted is the one line it writes of that pain, so
# its writer's twelve an hour and all writers' twenty, both met here, let
# it by, where a line that was only met is stopped. Counted lines have a
# bound of their own, six an hour a writer, the first past it said. Read
# over an hour late one is passed over as any is, each said by its words
# as a whole pain gone.
{
  for n in 1 2 3 4 5 6; do plain "c$n" mycelium mycelium.service bash "$ended" "" "$now"; done
  for n in 1 2 3 4 5 6; do plain "d$n" mycelium mycelium.service bash "$ran" "" "$now"; done
  plain d7 mycelium mycelium.service bash "lane: tern was left unasked" "" "$now"
  for n in 1 2 3 4; do portal "e$n" failed "A window failed" "${at[@]}"; done
  for n in 1 2 3 4; do portal "g$n" failed "A row was lost" "${at[@]}"; done
  portal g5 failed "A join did not begin again" "${at[@]}"
  for kind in a b c d e f g; do
    plain "k$kind" mycelium mycelium.service bash "mycelium: link:$kind $barred" "" "$now"
  done
  plain l1 mycelium mycelium.service bash "mycelium: link:start $barred" "" "$((now - 3900))"
  plain l2 mycelium mycelium.service bash "mycelium: link:end $barred" "" "$((now - 3900))"
} > "$LAID"
run 0
times 12 "met|failed|mycelium|" "the node's lines that were met are said twelve times an hour"
times 8 "met|failed|portal|" "the writers together are said twenty times an hour"
times 6 "counted|refused|mycelium|link:" "a writer's counted lines are said six times an hour"
times 1 "counted|refused|mycelium|link:a was refused at its bar|" \
  "a counted line is said past its writer's bound and all writers'"
printed "Pains written by mycelium.service were said 12 times this hour" 1
printed "Pains from the journal were said 20 times this hour" 1
printed "Pains mycelium.service had counted were said 6 times this hour" 1
printed "a whole pain went unsaid: link:start was refused at its bar." 1
printed "a whole pain went unsaid: link:end was refused at its bar." 1

# The count failing fails nothing, and is said; of a line its program
# counted it is said with what most likely failed it.
portal f1 failed "A window failed" > "$LAID"
COUNT_ENDS=1 run 0
counted "met|failed|portal|A window failed|0"
printed "couldn't be told"
plain f0 mycelium mycelium.service bash "mycelium: link:run $barred" > "$LAID"
COUNT_ENDS=2 run 0
printed "went unsaid: link:run was refused at its bar. A harness from before the word counted" 1
COUNT_ENDS=1 run 0
printed "went unsaid: link:run was refused at its bar." 1
! grep -qF "A harness from before" "$work/out" ||
  fail "a count that failed otherwise was said to be from before the word"
portal f1 failed "A window failed" > "$LAID"
COUNT_ENDS=1 run 0

# A follower that ended failing ends it alike, its cursor kept for the next.
: > "$LAID"
JOURNAL_ENDS=1 run 1
[ "$(< "$cursor")" = f1 ] || fail "a failed follower's cursor wasn't kept"

# Every row of the table the unit is given counts a line made of its own
# words, written by its process in its unit and slice, each in an hour of
# its own so no bound is met however many rows there come to be. And a
# line with the fields written from each place of the agents' in it is
# passed over, there being at least one.
if [ -n "$built" ]; then
  rm -f "$cursor"
  jq --compact-output --argjson now "$now" --arg manager "$manager" '
    (.lines | to_entries[] | {
      __CURSOR: "b\(.key)", _COMM: .value.comm, _SYSTEMD_USER_UNIT: "\(.value.unit).service",
      _SYSTEMD_CGROUP: "\($manager)/\(.value.slice).slice/\(.value.unit).service",
      __REALTIME_TIMESTAMP: "\($now + .key * 3600)000000",
      SYSLOG_IDENTIFIER: "bash",
      MESSAGE: ((.value.logged // "") + (.value.opens // "")
        + (if .value.named == true then "a.kind:of-it " else "X" end)
        + (.value.holds | join("X")) + (if .value.named == true then "X" + .value.ends else "" end))
    }),
    (.agents | to_entries[] | {
      __CURSOR: "a\(.key)", OWN_PAIN: "failed", OWN_PAIN_WORDS: "An agent said so",
      SYSLOG_IDENTIFIER: "portal", _SYSTEMD_CGROUP: "\($manager)/\(.value)x.scope"
    })' "$built" > "$LAID"
  run 0 "$built"
  want=$(jq --raw-output '.lines[]
    | (if .counted == true then "counted" else "met" end) as $told
    | (if .named == true then "a.kind:of-it " else "" end) as $name
    | "\($told)|\(.kind)|\(.program)|\($name)\(.words)|0"' "$built")
  [ -n "$want" ] || fail "the table the unit is given holds no row"
  [ "$(< "$said")" = "$want" ] || fail "the unit's table counted [$(< "$said")], not [$want]"
  places=$(jq '.agents | length' "$built")
  [ "$places" -ge 1 ] || fail "the table the unit is given names no place of the agents'"
  printed "A pain of portal was written from one of the agents' own units" 1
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
