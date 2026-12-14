# shellcheck shell=bash
# Checks whose fault the home's builder says it is when a file won't go into
# the sites' folder, or can't be read there. What stands at a name there is
# the sessions', so each case plants something at a name the builder reads,
# writes or takes away, and holds that it costs the build a line at most: a
# folder where the home's page goes while an old script stands, which stays;
# two files in the way, counted; a pipe where a page takes its strip, or is
# read for its scripts; a pipe, or a link to a device that never ends, where
# a list of the home's goes, each written over; and, at the name the build
# makes its copy by, a link elsewhere, which nothing is written through, a
# file no build can open, taken away, and a folder, said. The sessions'
# faults are the ones the builder names, each said in its own words: a page
# in a folder the account may not write, a page whose copy's name is too
# long, a link on a page's path that leads back to itself, a record the
# account may not read, a file the account may not write over, an old
# script it may not take away, and a part of a path that is no folder; a
# page under what is no folder is no page, and nothing is said. A build that
# passed a file over says last how many, that each stays until what is in
# its way is moved, or, where a fault is nothing standing at a name, until
# what stops each is mended, and the command that builds it again. A sites'
# folder the account may not write is said in one line, nothing written,
# where a file of the home's would change; a home already as it would be
# written ends 0 there with nothing touched. Every other fault is the
# machine's, met making, writing, moving, taking away or reading: the build
# ends as any fault of the machine's does, by a traceback and 1, and says
# last one line of its own naming the file and what the system says, with no
# line of a home built and no copy left, and the step at a switch ends the
# switch there. The disk is stood in for (home-on-a-failing-disk.py, the
# third word here, whose opening says each word it takes), and what the
# system says of each fault is asked of it; a disk with no room is met
# twice, as the kernel's own refusal of a write to /dev/full where a system
# has that device, and as the stand-in's write failing after a good open
# everywhere. A read-only mount is the stand-in's too, since no build can
# mount one: a home to write there ends as the machine's, and a home already
# current ends 0 with nothing touched or taken away. A record that can't be
# read where no home is built yet leaves a home with none of its rows, the
# fault said; a record that is a link is read where it leads; and a record
# or a page is read at its most and said as too large, unread, one byte
# past it. A build held
# between making a copy and moving it, while a second builds the home whole,
# ends 0 as the second does, its copy left to it; one stopped there by a
# signal leaves no copy; a copy under the number of a build no longer
# running is taken away by a build that writes its file, one under a
# running process's number is left, and one that can't be taken away is
# left unsaid; and a builder with no sources ends as
# the machine's fault. Every case runs, so one failure names each case that
# fails.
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
mended="and each stays so until what stops each is mended; then $start builds it again."
folder="in the sites' folder"
mends="the machine's to mend (its disk or its limits), and nothing in the folder is at fault."
# How long a build has before it is stopped, in seconds.
within=60
# Whether this system lets a program's memory be bounded, asked once. Where
# it does, every build is bounded, and a refusal then is the build's own
# failure. Where it doesn't, as a Mac, that is said here, and the one build
# that could read without end is stopped in seconds rather than a minute.
bounded=yes
(ulimit -v 1000000) 2> /dev/null || bounded=no
[ "$bounded" = yes ] ||
  echo "note: no memory bound here, so the endless device's case is stopped in 15 seconds" >&2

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
# waits on a pipe is stopped after $within seconds, and one that reads a
# device with no end runs out of the memory it is let, where the system
# bounds a program's memory; a bound refused there ends the build by 97.
build() {
  local name=$1
  shift
  ended=0
  (
    if [ "$bounded" = yes ]; then
      ulimit -v 1000000 || exit 97
    fi
    exec timeout "$within" "$python" "$@" "$sources/home.py" "$sources" "$work/$name" "$theme"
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
    fail "$1: the build never ended, and was stopped after $within seconds"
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
# Where nothing bounds the build's memory its time is bounded instead, to
# what a whole build takes on a machine other work shares, and the bound
# stands until the case has said by it how long the build was given.
[ "$bounded" = yes ] || within=15
build "rows linked to a device with no end"
ends "rows linked to a device with no end" 0 ""
within=60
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
# What can't be taken away there is said, by the copy's name, quoted as the
# home quotes any name a session chose, and passed over.
laid "a folder at a copy's name"
numbered "a folder at a copy's name" folder
want="home: rows.json $folder can't be written (a folder stands at its copy's name,"
want+=" \".rows.json.$number.new\"): passed over"$'\n'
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
# Wren's own folder is still the account's to write, so its page is where a
# build that went on past the sites' folder would show.
! grep -q 'sites strip' "$work/a folder the account may not write/wren/index.html" ||
  fail "a folder the account may not write: a page took its strip"

# Holds that nothing under $work/$1 was touched since its files were listed
# as $2, by each file's time.
untouched() {
  local after
  after=$(listed "$1")
  [ "$2" = "$after" ] || fail "$1: the home was touched, though nothing in it was to change"
}

# Lists each file under $work/$1 with its time.
listed() {
  (cd "$work/$1" && find . -type f -printf '%p %T@\n' | sort)
}

# A home already as it would be written needs nothing of the folder, so one
# whose folder the account may no longer write ends 0, nothing touched.
current="a current home in a folder the account may not write"
laid "$current"
build "$current"
before=$(listed "$current")
chmod a-w "$work/$current"
build "$current"
ends "$current" 0 ""
[ "$said" = "home: 2 sites, 0 kept; strips on 1 pages" ] ||
  fail "$current: the home's own line said: $said"
untouched "$current" "$before"
# An old script standing there is something to take away, so that home is
# not current, and the folder is said. The one line said is what holds that
# nothing was tried: the system keeps the script in such a folder whatever
# the builder does, so that it still stands would show nothing.
chmod u+w "$work/$current"
echo 'the old script' > "$work/$current/home.js"
chmod a-w "$work/$current"
build "$current"
ends "$current" "$record" \
  "home: the sites' folder isn't this account's to write, so nothing was written"

# A site's folder is the sessions' as the sites' folder is, so a page in one
# the account may not write keeps the strip it had, and is said in the
# home's words.
closed="a page in a folder the account may not write"
laid "$closed"
chmod a-w "$work/$closed/wren"
build "$closed"
want="home: the strip of \"wren/index.html\" wasn't written: it can't be read or written"
ends "$closed" 0 "$want (the folder it is in isn't this account's to write)"
chmod u+w "$work/$closed/wren"
# A copy's name is longer than its file's, so a page can be named that no
# copy can be: the name is the sessions', and nothing stands in its way.
printf -v long '%250s' ''
long=${long// /a}
row="$gull, \"strip\": true, \"pages\": {\"$long\": \"test\"}}"
laid "a page whose copy's name is too long" "$row"
mkdir "$work/a page whose copy's name is too long/gull"
printf '<!doctype html>\n<body>\n' > "$work/a page whose copy's name is too long/gull/$long"
build "a page whose copy's name is too long"
want="home: the strip of \"gull/${long:0:54}... wasn't written: it can't be read or written"
ends "a page whose copy's name is too long" 0 "$want (its name is too long)"
# A link that leads back to itself, on the way to a page, is a link the
# sessions made.
laid "a link on a page's path that leads back to itself" "$gull, \"strip\": true}"
ln -s gull "$work/a link on a page's path that leads back to itself/gull"
build "a link on a page's path that leads back to itself"
want="home: the strip of \"gull/index.html\" wasn't written: it can't be read or written"
ends "a link on a page's path that leads back to itself" 0 \
  "$want (a link on its path leads back to itself)"
# A page under what is no folder is no page at all, as one that isn't there.
laid "a page under what is no folder" "$gull, \"strip\": true}"
echo 'no folder' > "$work/a page under what is no folder/gull"
build "a page under what is no folder"
ends "a page under what is no folder" 0 ""
whole "a page under what is no folder" index.html llms.txt index.md rows.json
# A record the sessions keep from being read is theirs, and keeps the last build.
unread="a record the account may not read"
laid "$unread"
build "$unread"
chmod a-r "$work/$unread/sites.json"
build "$unread"
want="home: $work/$unread/sites.json can't be opened"
ends "$unread" "$record" \
  "$want (what stands there isn't this account's to read), so the last build stays"
# Being refused is the sessions' only where something stands at the name
# that the account may not write over, as lstat finds it: here each list of
# a home already built, which a new row changes, refused at its move.
refused="files the account may not write over"
laid "$refused"
build "$refused"
printf '{"sites": [\n%s,\n%s,\n%s\n]}\n' "$tern" "$gull}" "$wren" > "$work/$refused/sites.json"
build "$refused" "$disk" move=EACCES
want=
for file in index.html llms.txt index.md rows.json; do
  want+="home: $file $folder can't be written"
  want+=" (what stands there isn't this account's to write over): passed over"$'\n'
done
ends "$refused" "$record" "${want}home: 4 passed over, $stays"
left=$(find "$work/$refused" -name '.*.new' -printf '%P ')
[ -z "$left" ] || fail "$refused: a copy was left in the sites' folder: $left"
# So is an old script the account may not take away, which stays.
kept="an old script the account may not take away"
laid "$kept"
echo 'the old script' > "$work/$kept/home.js"
build "$kept" "$disk" take=EACCES:home.js
want="home: home.js $folder can't be taken away"
want+=" (what stands there isn't this account's to take away): passed over"
ends "$kept" "$record" "$want"$'\n'"home: 1 passed over, $stays"
[ -f "$work/$kept/home.js" ] || fail "$kept: the old script was taken away"
# A part of a file's path that is no folder is something standing in its
# way, which only the stand-in can put there once the build has begun.
laid "a path through what is no folder"
build "a path through what is no folder" "$disk" make=ENOTDIR:4
want="home: index.html $folder can't be written (a part of its path is no folder): passed over"
ends "a path through what is no folder" "$record" "$want"$'\n'"home: 1 passed over, $stays"

# Holds that the build of $1, which the case has laid, on a disk failing as
# the stand-in's word $2 says, ended as a fault of the machine's: by 1, its
# last line the home's own, naming the file $3 and what this system says of
# the fault, since systems word one differently, the line before it
# Python's own, an error and its "[Errno", no line of a home built on
# standard output, and no copy left.
machines() {
  local left worded fault=${2#*=} last before
  fault=${fault%%:*}
  case $2 in
    full) fault=ENOSPC ;;
    readonly) fault=EROFS ;;
    *) ;;
  esac
  worded='import errno, os, sys; print(os.strerror(getattr(errno, sys.argv[1])))'
  worded=$("$python" -c "$worded" "$fault")
  build "$1" "$disk" "$2"
  left=$(find "$work/$1" -name '.*.new' -printf '%P ')
  last=${told##*$'\n'}
  before=${told%$'\n'*}
  before=${before##*$'\n'}
  if [ "$ended" != 1 ]; then
    fail "$1: the build ended $ended, not 1 as a fault of the machine's does: $last"
  elif [ "$last" != "home: \"$3\" $folder: $worded; $mends" ]; then
    fail "$1: standard error ended: $last"
  elif [[ $before != *"Error: [Errno "*"] $worded"* ]]; then
    fail "$1: before its own line the build said: $before"
  elif [ -n "$said" ]; then
    fail "$1: standard output said: $said"
  elif [ -n "$left" ]; then
    fail "$1: a copy was left in the sites' folder: $left"
  fi
}

# The disk is the machine's, and a switch is where its fault should be seen.
# With no room on it, a write fails after a good open: by the kernel's own
# refusal where the system has a device that refuses every write, and by
# the stand-in's everywhere, so each system proves the one it can.
if [ -e /dev/full ]; then
  laid "a disk with no room, by the kernel"
  machines "a disk with no room, by the kernel" full home.css
else
  echo "note: no /dev/full here, so a disk with no room is met by the stand-in's write alone" >&2
fi
laid "a disk with no room"
machines "a disk with no room" write=ENOSPC home.css
# Every fault but the ones the builder names as the sessions' is the
# machine's: a read-only mount, a spent quota and an error of the disk's,
# and the machine's limits and devices as much as its disk.
for fault in EROFS EDQUOT EIO ENOMEM EMFILE ENFILE ESTALE ENODEV EMLINK; do
  laid "a making that fails by $fault"
  machines "a making that fails by $fault" "make=$fault" home.css
done
# Being refused where nothing stands at the name, in a folder the account
# may write, is no fault of what sessions left there.
laid "a making refused where nothing stands"
machines "a making refused where nothing stands" make=EPERM home.css
# A fault met reading goes by the same rule: the record, a page read for its
# strip, a page read for its scripts, and a list compared with what is to
# be written, which is read only once a home is built.
laid "a record whose read fails"
machines "a record whose read fails" read=EIO:sites.json sites.json
laid "a page whose read fails"
machines "a page whose read fails" read=EIO:wren/index.html wren/index.html
laid "a page read for its scripts whose read fails" "$gull}"
mkdir "$work/a page read for its scripts whose read fails/gull"
printf '<!doctype html>\n<body>\n' \
  > "$work/a page read for its scripts whose read fails/gull/index.html"
machines "a page read for its scripts whose read fails" read=EIO:gull/index.html gull/index.html
laid "a list whose read fails"
build "a list whose read fails"
machines "a list whose read fails" read=EIO:llms.txt llms.txt
# The eighth file made is the copy of Wren's page, after the home's seven:
# a page's strip ends the build as a file of the home's own does.
laid "a page's copy that can't be made"
machines "a page's copy that can't be made" make=ESTALE:8 wren/index.html
[ -f "$work/a page's copy that can't be made/rows.json" ] ||
  fail "a page's copy that can't be made: the home's own files weren't written first"
# So does taking an old script away, and moving a copy over its file, which
# leaves no copy.
laid "an old script that can't be taken away"
echo 'the old script' > "$work/an old script that can't be taken away/home.js"
machines "an old script that can't be taken away" take=ESTALE:home.js home.js
laid "a copy that can't be moved"
machines "a copy that can't be moved" move=ENFILE:4 index.html

# A read-only mount refuses everything, a file that isn't there among them,
# before it looks. A home to write there ends as the machine's, never as a
# folder the account may not write, which the mount's flag tells apart.
laid "a read-only mount"
machines "a read-only mount" readonly home.css
# A home already current has nothing to write or take away there, so it
# asks nothing of the mount and ends 0.
laid "a current home on a read-only mount"
build "a current home on a read-only mount"
before=$(listed "a current home on a read-only mount")
build "a current home on a read-only mount" "$disk" readonly
ends "a current home on a read-only mount" 0 ""
untouched "a current home on a read-only mount" "$before"

# A name too long is the sessions', and nothing standing at a name: the last
# line says that what stops each is to be mended, since nothing is there to
# move, and says so too where only one of the faults is such a one.
laid "names too long"
build "names too long" "$disk" make=ENAMETOOLONG
[ "$ended" = "$record" ] || fail "names too long: the build ended $ended, not $record"
[[ $told == "home: home.css $folder can't be written (its name is too long): passed over"* ]] ||
  fail "names too long: standard error began: ${told%%$'\n'*}"
[[ $told == *"home: 7 passed over, $mended" ]] ||
  fail "names too long: standard error ended: ${told##*$'\n'}"
laid "a name too long beside a folder in the way"
mkdir "$work/a name too long beside a folder in the way/llms.txt"
build "a name too long beside a folder in the way" "$disk" make=ENAMETOOLONG:2
want="home: strip.css $folder can't be written (its name is too long): passed over"$'\n'
want+="home: llms.txt $folder can't be written (a folder stands there): passed over"$'\n'
ends "a name too long beside a folder in the way" "$record" "${want}home: 2 passed over, $mended"

# The step a switch runs the builder by ends the switch there, the home's
# line still the last said.
laid "a switch on a disk with no room"
build "a switch on a disk with no room" "$sources/at-a-switch.py" "$disk" write=ENOSPC
[ "$ended" = 1 ] || fail "a switch on a disk with no room: the step ended $ended, not 1"
[[ $told != *"the switch goes on"* ]] ||
  fail "a switch on a disk with no room: the step said: ${told##*$'\n'}"
[[ ${told##*$'\n'} == "home: \"home.css\" $folder: "*"; $mends" ]] ||
  fail "a switch on a disk with no room: the step ended saying: ${told##*$'\n'}"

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

# A file is read only up to a most, so one past it costs a line and no
# memory: a record keeps the last build, and a page the strip it had. Each
# is planted at its most, to the byte, where it is read as any is, and then
# one byte past it, so the bound itself is held and not only a file far
# beyond it.
laid "a record at its most"
sized=$(wc -c < "$work/a record at its most/sites.json")
printf '%*s' "$((4 * 1024 * 1024 - sized))" '' >> "$work/a record at its most/sites.json"
build "a record at its most"
ends "a record at its most" 0 ""
whole "a record at its most" index.html llms.txt index.md rows.json
printf ' ' >> "$work/a record at its most/sites.json"
build "a record at its most"
want="home: $work/a record at its most/sites.json can't be opened"
ends "a record at its most" "$record" "$want (it is larger than 4 MB), so the last build stays"
laid "a page at its most"
truncate -s "$((32 * 1024 * 1024))" "$work/a page at its most/wren/index.html"
build "a page at its most"
ends "a page at its most" 0 ""
whole "a page at its most" index.html llms.txt index.md rows.json
laid "a page past its most"
truncate -s "$((32 * 1024 * 1024 + 1))" "$work/a page past its most/wren/index.html"
build "a page past its most"
want="home: the strip of \"wren/index.html\" wasn't written: it can't be read or written"
ends "a page past its most" 0 "$want (it is larger than 32 MB)"

# A record that is a link is read where it leads, as a page is.
mkdir -p "$work/a record that is a link/wren"
printf '<!doctype html>\n<body>\n<main></main>\n' > "$work/a record that is a link/wren/index.html"
printf '{"sites": [\n%s,\n%s\n]}\n' "$tern" "$wren" > "$work/led-to.json"
ln -s ../led-to.json "$work/a record that is a link/sites.json"
build "a record that is a link"
ends "a record that is a link" 0 ""
whole "a record that is a link" index.html llms.txt index.md rows.json

# Waits, half a minute at most, for the build held at $1 to reach its first
# move, which it marks by making $1.at.
reached() {
  for _ in {1..300}; do
    [ ! -e "$1.at" ] || break
    sleep 0.1
  done
}

# The path unit can start a build beside a switch's. The first build here
# is held between making its first copy and moving it while a second builds
# the home whole, which twenty rounds of two builds started together almost
# never showed. Each makes its copies under a name of its own, so the
# second leaves the first's where it is, and the first, let go, ends 0 too.
laid "two builds at once"
"$python" "$disk" "held=$work/go" "$sources/home.py" "$sources" "$work/two builds at once" \
  "$theme" > /dev/null 2> "$work/held.said" &
held=$!
reached "$work/go"
[ -e "$work/go.at" ] || fail "two builds at once: the first build never reached its first move"
build "two builds at once"
ends "two builds at once" 0 ""
left=$(find "$work/two builds at once" -name '.*.new' -printf '%P ')
[ "$left" = ".home.css.$held.new " ] ||
  fail "two builds at once: the second build left the first's copy as: $left"
touch "$work/go"
ended=0
wait "$held" || ended=$?
told=$(< "$work/held.said")
[ "$ended" = 0 ] || fail "two builds at once: the build held ended $ended: ${told##*$'\n'}"
whole "two builds at once" index.html llms.txt index.md rows.json

# A build stopped by a signal takes away the copy it was making, as one that
# fails does: here it is stopped while held between making its first copy
# and moving it, and ends as a program a signal ends.
laid "a build stopped by a signal"
"$python" "$disk" "held=$work/stop" "$sources/home.py" "$sources" \
  "$work/a build stopped by a signal" "$theme" > /dev/null 2>&1 &
held=$!
reached "$work/stop"
[ -e "$work/stop.at" ] ||
  fail "a build stopped by a signal: the build never reached its first move"
kill -TERM "$held"
ended=0
wait "$held" || ended=$?
[ "$ended" = 143 ] || fail "a build stopped by a signal: the build ended $ended, not 143"
left=$(find "$work/a build stopped by a signal" -name '.*.new' -printf '%P ')
[ -z "$left" ] || fail "a build stopped by a signal: a copy was left in the sites' folder: $left"

# A build killed outright leaves its copy, under its own number. A build
# that writes the file takes such a copy away, and never one whose number
# is a running process's, as a build still going is: here this script's.
# One it can't take away, here a folder, is in no file's way: it stays,
# and nothing is said of it.
(exit 0) &
gone=$!
wait "$gone"
laid "copies of builds no longer running"
echo 'half a copy' > "$work/copies of builds no longer running/.rows.json.$gone.new"
echo 'half a copy' > "$work/copies of builds no longer running/.rows.json.$$.new"
mkdir "$work/copies of builds no longer running/.index.md.$gone.new"
build "copies of builds no longer running"
ends "copies of builds no longer running" 0 ""
left=$(find "$work/copies of builds no longer running" -name '.*.new' -printf '%P\n' | sort)
[ "$left" = ".index.md.$gone.new"$'\n'".rows.json.$$.new" ] ||
  fail "copies of builds no longer running: the copies left in the sites' folder are: $left"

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
