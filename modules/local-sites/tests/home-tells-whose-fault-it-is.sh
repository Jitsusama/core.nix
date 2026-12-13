# shellcheck shell=bash
# Checks whose fault the home's builder says it is when a file won't go into
# the sites' folder. What stands at a name there is the sessions', so each
# case plants something at a name the builder reads, writes or takes away,
# and holds that it costs the build a line at most: a folder where the
# home's page goes while an old script stands, which stays; two files in the
# way, counted; a pipe where a page takes its strip, or is read for its
# scripts; a pipe, or a link to a device that never ends, where a list of the
# home's goes, each written over; and, at the name the build makes its copy
# by, a link elsewhere, which nothing is written through, a file no build
# can open, taken away, and a folder, said. A build that passed a file over
# says last how many, that each stays until what is in its way is moved, and the
# command that builds it again. A sites' folder the account may not write is
# said in one line, nothing written. The disk is the machine's: with no room
# on it, on a read-only mount, past a quota or on an I/O error the build
# ends as any fault of the machine's does, by a traceback and 1, saying no
# line of a home built and leaving no copy, and the step at a switch ends
# the switch there; a fault that is none of those is passed over. The disk
# is stood in for (home-on-a-failing-disk.py, the third word here), and what
# the system says of each fault is asked of it. A record
# that can't be read where no home is built yet leaves a home with none of
# its rows, the fault said. Two builds at once, twenty times over, both end
# 0 with every list whole and no copy left, and a builder with no sources
# ends as the machine's fault. Every case runs, so one failure names each
# case that fails.
# usage: home-tells-whose-fault-it-is.sh <python> <sources> <failing-disk>
set -euo pipefail

python=$1
sources=$2
disk=$3
failed=0
work=$(mktemp -d)
# A case takes the folder's writing away, which is given back to clear it.
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
theme=$work/theme.css
printf ':root { --action: amber; --background: forest; }\n' > "$theme"
# The code the builder keeps for what sessions write, which a switch goes on past.
record=$("$python" -c 'import os; print(os.EX_DATAERR)')
start="\`systemctl --user start local-sites-home\`"
stays="and each stays so until what is in its way is moved; then $start builds it again."
folder="in the sites' folder"

fail() {
  echo "home-tells-whose-fault-it-is: $*" >&2
  failed=1
}

tern='{"path": "tern/", "name": "Tern", "what": "A first look.", "when": "1 Dec", "kind": "mock"}'
wren='{"path": "wren/", "name": "Wren", "what": "How it went.", "when": "2 Dec", "kind": "record",'
wren+=' "strip": true}'

# Lays in $work/$1 a record of Tern, the rows $2 where given, and Wren,
# beside a page of Wren's that asks a strip.
laid() {
  mkdir -p "$work/$1/wren"
  printf '<!doctype html>\n<body>\n<main></main>\n' > "$work/$1/wren/index.html"
  printf '{"sites": [\n%s,\n%s%s\n]}\n' "$tern" "${2:+$2, }" "$wren" > "$work/$1/sites.json"
}

# Builds the home in $work/$1, under the words after it where given, a
# program the builder runs in. How it ended is kept in $ended, what it said
# on standard output in $said and on standard error in $told. A build that
# waits on a pipe is stopped after a minute, and one that reads a device
# with no end runs out of the memory it is let, where the system lets a
# program's memory be bounded: one that doesn't, as a Mac, refuses the
# bound aloud, which is kept off the build's standard error, and such a
# build is stopped by the minute alone.
build() {
  local name=$1
  shift
  ended=0
  (
    ulimit -v 1000000 2> /dev/null || true
    exec timeout 60 "$python" "$@" "$sources/home.py" "$sources" "$work/$name" "$theme"
  ) > "$work/$name.out" 2> "$work/$name.said" || ended=$?
  said=$(< "$work/$name.out")
  told=$(< "$work/$name.said")
}

# Builds as build does, with no program around the builder, so the build's
# number is known before it starts, and with it the name the build will
# make its copy of rows.json by, where $2 is planted first: a link to a
# file elsewhere, a file no account may open, or a folder. The number is
# kept in $number.
numbered() {
  local copy
  ended=0
  (
    echo "$BASHPID" > "$work/$1.number"
    copy=$work/$1/.rows.json.$BASHPID.new
    case $2 in
      link) ln -s "$work/elsewhere" "$copy" ;;
      unopened) echo 'half a copy' > "$copy" && chmod a-rw "$copy" ;;
      *) mkdir "$copy" ;;
    esac
    exec "$python" "$sources/home.py" "$sources" "$work/$1" "$theme"
  ) > "$work/$1.out" 2> "$work/$1.said" || ended=$?
  said=$(< "$work/$1.out")
  told=$(< "$work/$1.said")
  number=$(< "$work/$1.number")
}

# Holds that the build of $1 ended by $2, saying $3 on standard error and no more.
ends() {
  if [ "$ended" = 124 ]; then
    fail "$1: the build never ended, and was stopped after a minute"
  elif [ "$ended" != "$2" ]; then
    fail "$1: the build ended $ended, not $2: ${told##*$'\n'}"
  elif [ "$told" != "$3" ]; then
    fail "$1: standard error said: $told"
  fi
}

# Holds that each list named after $1 is a plain file in $work/$1 listing
# both rows, that rows.json reads as JSON where it is one of them, that
# Wren's page took its strip and that no copy of any build's is left.
whole() {
  local name=$1 listing left
  shift
  for listing in "$@"; do
    if [ ! -f "$work/$name/$listing" ] || [ -L "$work/$name/$listing" ]; then
      fail "$name: $listing is no plain file"
    elif ! grep -q 'Tern' "$work/$name/$listing" || ! grep -q 'Wren' "$work/$name/$listing"; then
      fail "$name: $listing lacks a row"
    elif [ "$listing" = rows.json ] &&
      ! "$python" -m json.tool "$work/$name/rows.json" > /dev/null 2>&1; then
      fail "$name: rows.json is no JSON"
    fi
  done
  grep -q 'sites strip' "$work/$name/wren/index.html" || fail "$name: Wren's page got no strip"
  left=$(find "$work/$name" -name '.*.new' -printf '%P ')
  [ -z "$left" ] || fail "$name: a copy was left in the sites' folder: $left"
}

# The home's page is what stops loading the old scripts, so while a folder
# stands where the page goes they stay, and the page is the one file said.
paged="the home's page is a folder while an old script stands"
laid "$paged"
mkdir "$work/$paged/index.html"
echo 'the old script' > "$work/$paged/home.js"
build "$paged"
want="home: index.html $folder can't be written (a folder stands there): passed over"
ends "$paged" "$record" "$want"$'\n'"home: 1 passed over, $stays"
whole "$paged" llms.txt index.md rows.json
[ -f "$work/$paged/home.js" ] || fail "$paged: the old script was taken away with no page written"

# Each file in the way is said in the home's own words, read off what stands
# at its name, and the last line counts them.
laid "two files in the way"
mkdir "$work/two files in the way/llms.txt" "$work/two files in the way/theme.js"
build "two files in the way"
want="home: theme.js $folder can't be taken away (a folder stands there): passed over"$'\n'
want+="home: llms.txt $folder can't be written (a folder stands there): passed over"$'\n'
ends "two files in the way" "$record" "${want}home: 2 passed over, $stays"
whole "two files in the way" index.html index.md rows.json

# A pipe nobody writes to never ends for whoever reads it, so a page that is
# one is never opened: its strip is said unwritten, and the build ends 0.
gull='{"path": "gull/", "name": "Gull", "kind": "mock"'
laid "a page that is a pipe" "$gull, \"strip\": true}"
mkdir "$work/a page that is a pipe/gull"
mkfifo "$work/a page that is a pipe/gull/index.html"
build "a page that is a pipe"
want="home: the strip of \"gull/index.html\" wasn't written: it can't be read or written"
ends "a page that is a pipe" 0 "$want (no plain file stands there)"
whole "a page that is a pipe" index.html llms.txt index.md rows.json
# A page that asks no strip is still read for the scripts it loads.
laid "a page read for its scripts that is a pipe" "$gull}"
mkdir "$work/a page read for its scripts that is a pipe/gull"
mkfifo "$work/a page read for its scripts that is a pipe/gull/index.html"
build "a page read for its scripts that is a pipe"
ends "a page read for its scripts that is a pipe" 0 ""

# A file of the home's own is compared with what stands at its name only
# where that is a plain file, so a pipe there, or a link to a device with no
# end, is neither waited on nor read: the home's file is written over it.
laid "a list that is a pipe"
mkfifo "$work/a list that is a pipe/llms.txt"
build "a list that is a pipe"
ends "a list that is a pipe" 0 ""
whole "a list that is a pipe" index.html llms.txt index.md rows.json
laid "rows linked to a device with no end"
ln -s /dev/zero "$work/rows linked to a device with no end/rows.json"
build "rows linked to a device with no end"
ends "rows linked to a device with no end" 0 ""
whole "rows linked to a device with no end" index.html llms.txt index.md rows.json

# A build makes its copy new, through no link, so one planted at the name
# it will make it by leads nothing of the home's elsewhere.
echo 'kept' > "$work/elsewhere"
laid "a copy's name linked elsewhere"
numbered "a copy's name linked elsewhere" link
ends "a copy's name linked elsewhere" 0 ""
whole "a copy's name linked elsewhere" index.html llms.txt index.md rows.json
led=$(< "$work/elsewhere")
[ "$led" = kept ] ||
  fail "a copy's name linked elsewhere: the home's rows were written through the link"
# A build killed leaves its copy, which the next build of its number takes
# away and makes again, though it could never be opened to write.
laid "a copy a killed build left"
numbered "a copy a killed build left" unopened
ends "a copy a killed build left" 0 ""
whole "a copy a killed build left" index.html llms.txt index.md rows.json
# What can't be taken away there is said, by the copy's name, and passed over.
laid "a folder at a copy's name"
numbered "a folder at a copy's name" folder
want="home: rows.json $folder can't be written (a folder stands at its copy's name,"
want+=" .rows.json.$number.new): passed over"$'\n'
ends "a folder at a copy's name" "$record" "${want}home: 1 passed over, $stays"
rmdir "$work/a folder at a copy's name/.rows.json.$number.new" ||
  fail "a folder at a copy's name: the folder planted there is gone"
whole "a folder at a copy's name" index.html llms.txt index.md

# The sites' folder is the sessions' own, so one this account may not write
# is their fault as what stands in it is: one line, and nothing written.
laid "a folder the account may not write"
chmod a-w "$work/a folder the account may not write"
build "a folder the account may not write"
ends "a folder the account may not write" "$record" \
  "home: the sites' folder isn't this account's to write, so nothing was written"
[ -z "$said" ] || fail "a folder the account may not write: standard output said: $said"
written=$(find "$work/a folder the account may not write" -type f -printf '%P\n' | sort)
[ "$written" = $'sites.json\nwren/index.html' ] ||
  fail "a folder the account may not write: the folder now holds $written"

# Holds that the build of $1, on a disk failing as $2, ended as a fault of
# the machine's: by 1, its last line the system's own "OSError: [Errno" and
# what this system says of the fault named $3, since systems word one
# differently, no line of a home built on standard output, and no copy left.
machines() {
  local left worded
  worded='import errno, os, sys; print(os.strerror(getattr(errno, sys.argv[1])))'
  worded=$("$python" -c "$worded" "$3")
  laid "$1"
  build "$1" "$disk" "$2"
  left=$(find "$work/$1" -name '.*.new' -printf '%P ')
  if [ "$ended" != 1 ]; then
    fail "$1: the build ended $ended, not 1 as a fault of the machine's does: ${told##*$'\n'}"
  elif [[ ${told##*$'\n'} != "OSError: [Errno "*"] $worded"* ]]; then
    fail "$1: standard error ended: ${told##*$'\n'}"
  elif [ -n "$said" ]; then
    fail "$1: standard output said: $said"
  elif [ -n "$left" ]; then
    fail "$1: a copy was left in the sites' folder: $left"
  fi
}

# The disk is the machine's, and a switch is where its fault should be seen.
machines "a disk with no room" full ENOSPC
machines "a read-only mount" EROFS EROFS
machines "a quota spent" EDQUOT EDQUOT
machines "an error of the disk's" EIO EIO
# Any other fault of making a copy stays the folder's: said and passed over.
laid "a fault that is none of the disk's"
build "a fault that is none of the disk's" "$disk" EMLINK
[ "$ended" = "$record" ] ||
  fail "a fault that is none of the disk's: the build ended $ended, not $record"
[[ $told == *"home: 7 passed over, $stays" ]] ||
  fail "a fault that is none of the disk's: standard error ended: ${told##*$'\n'}"
# The step a switch runs the builder by ends the switch there.
laid "a switch on a disk with no room"
build "a switch on a disk with no room" "$sources/at-a-switch.py" "$disk" full
[ "$ended" = 1 ] || fail "a switch on a disk with no room: the step ended $ended, not 1"
[[ $told != *"the switch goes on"* ]] ||
  fail "a switch on a disk with no room: the step said: ${told##*$'\n'}"

# A record caught half written keeps the last build, but where no home is
# built yet there is none to keep: one is built with none of its rows, the
# fault said, and the build ends 0, since the record's next change mends it.
mkdir -p "$work/a record that is no JSON, with no home yet"
echo '{"sites": [' > "$work/a record that is no JSON, with no home yet/sites.json"
build "a record that is no JSON, with no home yet"
none="and no home is built yet, so this one is built with none of the record's rows"
if [ "$ended" != 0 ]; then
  fail "a record that is no JSON, with no home yet: the build ended $ended: ${told##*$'\n'}"
elif [[ $told != "home: sites.json can't be read ("*"), $none" ]]; then
  fail "a record that is no JSON, with no home yet: standard error said: $told"
elif [ "$said" != "home: 0 sites, 0 kept; strips on 0 pages" ]; then
  fail "a record that is no JSON, with no home yet: the home's own line said: $said"
elif ! grep -qs '0 growing' "$work/a record that is no JSON, with no home yet/index.html"; then
  fail "a record that is no JSON, with no home yet: no home was built"
fi

# The path unit can start a build beside a switch's. Each round changes a
# row, so both builds write every list, and neither takes the other's copy.
laid "two builds at once"
for round in {1..20}; do
  row="{\"path\": \"tern/\", \"name\": \"Tern $round\", \"kind\": \"mock\"}"
  printf '{"sites": [%s, %s]}\n' "$row" "$wren" > "$work/two builds at once/sites.json"
  for _ in first second; do
    "$python" "$sources/home.py" "$sources" "$work/two builds at once" "$theme" > /dev/null 2>&1 &
  done
  wait -n || fail "two builds at once: a build of round $round ended $?"
  wait -n || fail "two builds at once: a build of round $round ended $?"
  whole "two builds at once" index.html llms.txt index.md rows.json
  grep -q "Tern $round\"" "$work/two builds at once/rows.json" ||
    fail "two builds at once: rows.json lacks the row of round $round"
done

# A builder with no sources to build from is the machine's fault, never the
# sessions': it ends neither 0 nor by the code a switch goes on past.
laid "a builder with no sources"
mkdir "$work/no sources"
ended=0
"$python" "$sources/home.py" "$work/no sources" "$work/a builder with no sources" "$theme" \
  > /dev/null 2>&1 || ended=$?
if [ "$ended" = 0 ] || [ "$ended" = "$record" ]; then
  fail "a builder with no sources: the build ended $ended"
fi

exit "$failed"
