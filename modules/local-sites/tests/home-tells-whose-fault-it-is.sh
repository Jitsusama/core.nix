# shellcheck shell=bash
# Checks whose fault the home's builder says it is when a file won't go into
# the sites' folder, or can't be read there. What stands at a name there is
# the sessions', so each case plants something at a name the builder reads,
# writes or takes away, and holds that it costs the build a line at most: a
# folder where the home's page goes while an old script stands, which stays;
# two files in the way, counted; a pipe where a page takes its strip, or is
# read for its scripts; and a pipe, or a link to a device that never ends,
# where a list of the home's goes, each written over. The sessions' faults
# are the ones the builder names, each said in its own words: a page in a
# folder the account may not write, or may not look in, a page whose copy's
# name is too long, a link on a page's path that leads back to itself, a
# record the account may not read, a file the account may not write over,
# an old script it may not take away, a part of a path that is no folder,
# and a copy's name that stands again once cleared; a page under what is no
# folder is no page, and nothing is said. A build that passed a file over
# says last how many, that each stays until what is in its way is moved, or,
# where a fault is nothing standing at a name, until what stops each is
# mended, and the command that builds it again. A sites' folder the account
# may not write is said in one line, nothing written, where a file of the
# home's would change; a home already as it would be written ends 0 there
# with nothing touched. No session ends a build: the machine's faults are
# the few it is shown to have made, met making, writing, moving or taking
# away on the sites' folder's own filesystem, no room, a read-only mount, a
# spent quota, an I/O error and its limits. The build then ends as any
# fault of the machine's does, by a traceback and 1, and says last one line
# of its own naming the file, what the system says and what builds the home
# again, with no line of a home built and no copy left, and the step at a
# switch ends the switch there, saying after it that the switch is to be
# run again. Being refused never ends a build: where neither the folder's
# mode nor anything standing says why, over a home already built as over
# none, it is said in the system's words as one the home can't tell whose
# fault it is, and a switch goes on past it. Nor does a fault of the
# machine's in a folder that answers as on another device, which is said
# as not shown to be on the sites' folder's own filesystem. Any other
# fault is passed over, said in the
# system's words as no fault the home knows: one nobody listed met making,
# taking away or moving; any met reading, an I/O error among them, of the
# record, where it leads too, here to a file of the system's whose every
# read fails, of a page read for its strip or only for its scripts, which
# is said and costs nothing more, and of a list compared, which is written
# over unsaid; and a sites' folder that can't be made, or opened to lay
# the home through, says one line and writes nothing, but for a fault the
# machine is shown to have made, whose line then names no file. The disk is
# stood in for (home-on-a-failing-disk.py, the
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
# past it, a page at its most keeping its size, since its strip would take
# it past. A builder with no sources ends as the machine's fault; and the
# step at a switch, handed too few words to know the sites' folder by, says
# its usage and runs nothing. Every case runs, so one failure names each
# case that fails. What a build does with its copies is held beside this
# (home-minds-its-copies.sh), and what the two share is the fourth word
# here (home-cases.sh).
# usage: home-tells-whose-fault-it-is.sh <python> <sources> <failing-disk> <shared>
set -euo pipefail

# shellcheck source=modules/local-sites/tests/home-cases.sh
. "$4" home-tells-whose-fault-it-is "$@"
disk=$3
# The code the builder keeps for what sessions write, which a switch goes on past.
record=$("$python" -c 'import os; print(os.EX_DATAERR)')
start="\`systemctl --user start local-sites-home\`"
stays="and each stays so until what is in its way is moved; then $start builds it again."
mended="and each stays so until what stops each is mended; then $start builds it again."
folder="in the sites' folder"
mends="the machine's to mend (its disk or its limits), not one of the faults the home knows"
mends+=" as the sessions'; once it is mended, $start builds it again."
unknown="not a fault the home knows"
untold="and the home can't tell whose fault it is"
apart="not shown to be on the sites' folder's own filesystem"
# What the step at a switch says last where the builder ended as the machine's.
half="local-sites: this switch ended at the home's step, half applied; once that is mended,"
half+=" switch again, since the command above only builds the home."
none="and no home is built yet, so this one is built with none of the record's rows"

# Says what this system says of the fault $1, since systems word one differently.
worded() {
  "$python" -c 'import errno, os, sys; print(os.strerror(getattr(errno, sys.argv[1])))' "$1"
}

# Holds that the build of $1, every making failing as the stand-in's word
# $2 says, passed each of the home's seven files over, saying $3 of the
# first, and said last that seven were passed over, $4.
passes() {
  build "$1" "$disk" "$2"
  if [ "$ended" != "$record" ]; then
    fail "$1: the build ended $ended, not $record: ${told##*$'\n'}"
  elif [[ $told != "home: home.css $folder can't be written ($3): passed over"$'\n'* ]]; then
    fail "$1: standard error began: ${told%%$'\n'*}"
  elif [[ $told != *$'\n'"home: 7 passed over, $4" ]]; then
    fail "$1: standard error ended: ${told##*$'\n'}"
  fi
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
says "$current" "home: 2 sites, 0 kept; strips on 1 pages"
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
# A page in a folder the account may not look in can't be read at all, and
# the line says so, not that it can't be written.
laid "a page in a folder the account may not look in"
chmod a-x "$work/a page in a folder the account may not look in/wren"
build "a page in a folder the account may not look in"
chmod u+x "$work/a page in a folder the account may not look in/wren"
ends "a page in a folder the account may not look in" 0 \
  "$want (the folder it is in isn't this account's to read)"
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
# So is whatever stands at a copy's name again once the build has cleared it.
laid "a copy's name that stands again"
passes "a copy's name that stands again" make=EEXIST "something stands at its copy's name" "$stays"

# Holds that the build of $1, which the case has laid, on a disk failing as
# the stand-in's word $2 says, ended as a fault of the machine's: by 1, its
# last line the home's own, naming the file $3 and what this system says of
# the fault, since systems word one differently, the line before it
# Python's own, an error and its "[Errno", no line of a home built on
# standard output, and no copy left.
machines() {
  local left words fault=${2#*=} last before
  fault=${fault%%:*}
  case $2 in
    full) fault=ENOSPC ;;
    readonly) fault=EROFS ;;
    *) ;;
  esac
  words=$(worded "$fault")
  build "$1" "$disk" "$2"
  left=$(find "$work/$1" -name '.*.new' -printf '%P ')
  last=${told##*$'\n'}
  before=${told%$'\n'*}
  before=${before##*$'\n'}
  if [ "$ended" != 1 ]; then
    fail "$1: the build ended $ended, not 1 as a fault of the machine's does: $last"
  elif [ "$last" != "home: \"$3\" $folder: $words; $mends" ]; then
    fail "$1: standard error ended: $last"
  elif [[ $before != *"Error: [Errno "*"] $words"* ]]; then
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
# The machine's faults are the ones it is shown to have made, met writing:
# a read-only mount, a spent quota and an error of the disk's, and the
# machine's limits on memory, on open files and on a file's size.
for fault in EROFS EDQUOT EIO ENOMEM EMFILE ENFILE EFBIG; do
  laid "a making that fails by $fault"
  machines "a making that fails by $fault" "make=$fault" home.css
done
# Being refused never ends a build: whose fault a refusal is can only be
# looked for after it, in what a session may have changed by then. Where
# neither the folder's mode nor anything standing at the name says why, as
# only the stand-in can have it, the line says what the system said and
# that the home can't tell whose fault it is.
for fault in EACCES EPERM; do
  laid "a making refused by $fault where nothing stands"
  words=$(worded "$fault")
  passes "a making refused by $fault where nothing stands" "make=$fault" \
    "$words, $untold" "$mended"
done
# The name a making is refused at is the copy's, where nothing stands, so
# it is said the same way over a home already built, whose files stand at
# their own names: here a new row changes the page and each list.
built="a making refused over a home already built"
laid "$built"
build "$built"
printf '{"sites": [\n%s,\n%s,\n%s\n]}\n' "$tern" "$gull}" "$wren" > "$work/$built/sites.json"
build "$built" "$disk" make=EPERM
want=
for file in index.html llms.txt index.md rows.json; do
  want+="home: $file $folder can't be written ($words, $untold): passed over"$'\n'
done
ends "$built" "$record" "${want}home: 4 passed over, $mended"
# So a refusal ends no switch: the step at one goes on past it.
laid "a switch whose makings are refused"
build "a switch whose makings are refused" "$disk" make=EACCES "$sources/at-a-switch.py"
[ "$ended" = 0 ] ||
  fail "a switch whose makings are refused: the step ended $ended, not 0: ${told##*$'\n'}"
[[ ${told##*$'\n'} == "local-sites: the home was built past "*", and the switch goes on" ]] ||
  fail "a switch whose makings are refused: the step ended saying: ${told##*$'\n'}"
# The eighth file made is the copy of Wren's page, after the home's seven:
# a page's strip ends the build as a file of the home's own does.
laid "a page's copy that can't be made"
machines "a page's copy that can't be made" make=ENOSPC:8 wren/index.html
[ -f "$work/a page's copy that can't be made/rows.json" ] ||
  fail "a page's copy that can't be made: the home's own files weren't written first"
# So does taking an old script away, and moving a copy over its file, which
# leaves no copy.
laid "an old script that can't be taken away"
echo 'the old script' > "$work/an old script that can't be taken away/home.js"
machines "an old script that can't be taken away" take=EIO:home.js home.js
laid "a copy that can't be moved"
machines "a copy that can't be moved" move=ENFILE:4 index.html
# A fault of the machine's counts only on the sites' folder's own
# filesystem: a session that can mount one at its site's folder chooses
# what a page's copy meets there. Wren's folder answers here, once open, as
# on another device than the sites' folder, so no room for its page's copy
# costs the build a line, in the system's words, and nothing more.
words=$(worded ENOSPC)
laid "a page on another filesystem with no room"
build "a page on another filesystem with no room" "$disk" make=ENOSPC:8:wren
want="home: the strip of \"wren/index.html\" wasn't written: it can't be read or written"
ends "a page on another filesystem with no room" 0 "$want ($words, $apart)"
[ -f "$work/a page on another filesystem with no room/rows.json" ] ||
  fail "a page on another filesystem with no room: the home's own files weren't written"
# Nor does it count where the system won't say what the sites' folder
# itself is on: no room is then passed over for every file of the home's.
unsaid="a sites' folder the system won't say the filesystem of"
laid "$unsaid"
passes "$unsaid" "make=ENOSPC::$unsaid?" "$words, $apart" "$mended"
# The home's own files are laid through the sites' folder, opened once, so
# a folder that can't be opened leaves nothing written: by a fault the
# home doesn't know it is said and passed over, and by one the machine is
# shown to have made the build ends as the machine's, its line naming no
# file.
unopened="a sites' folder that can't be opened"
words=$(worded ESTALE)
laid "$unopened"
build "$unopened" "$disk" "open=ESTALE:$unopened"
ends "$unopened" "$record" \
  "home: the sites' folder can't be opened ($words, $unknown), so nothing was written"
words=$(worded EMFILE)
build "$unopened" "$disk" "open=EMFILE:$unopened"
[ "$ended" = 1 ] || fail "$unopened, by the machine's limit: the build ended $ended, not 1"
[ "${told##*$'\n'}" = "home: the sites' folder: $words; $mends" ] ||
  fail "$unopened, by the machine's limit: standard error ended: ${told##*$'\n'}"
[ ! -e "$work/$unopened/rows.json" ] || fail "$unopened: a file of the home's was written"

# A session can make a fault nobody listed, so any other fault is passed
# over, said in the system's own words and as no fault the home knows,
# which tells nobody that the folder is clean nor that it is the sessions':
# a stale handle, no device, too many links, a busy name, a lease held on
# the file. The last line says only that what stops each is to be mended.
for fault in ESTALE ENODEV EMLINK EBUSY EAGAIN; do
  laid "a making that fails by $fault"
  words=$(worded "$fault")
  passes "a making that fails by $fault" "make=$fault" "$words, $unknown" "$mended"
done
# So it is taking an old script away, and writing a page's strip, which
# costs the build its line and nothing more.
words=$(worded ESTALE)
laid "an old script taken away by a fault not known"
echo 'the old script' > "$work/an old script taken away by a fault not known/home.js"
build "an old script taken away by a fault not known" "$disk" take=ESTALE:home.js
want="home: home.js $folder can't be taken away ($words, $unknown): passed over"
ends "an old script taken away by a fault not known" "$record" \
  "$want"$'\n'"home: 1 passed over, $mended"
laid "a page's copy made by a fault not known"
build "a page's copy made by a fault not known" "$disk" make=ESTALE:8
want="home: the strip of \"wren/index.html\" wasn't written: it can't be read or written"
ends "a page's copy made by a fault not known" 0 "$want ($words, $unknown)"
# And moving a copy over its file, the one act judged at the file's own
# name, which leaves no copy.
words=$(worded EBUSY)
laid "a copy moved by a fault not known"
build "a copy moved by a fault not known" "$disk" move=EBUSY:4
want="home: index.html $folder can't be written ($words, $unknown): passed over"
ends "a copy moved by a fault not known" "$record" "$want"$'\n'"home: 1 passed over, $mended"
left=$(find "$work/a copy moved by a fault not known" -name '.*.new' -printf '%P ')
[ -z "$left" ] || fail "a copy moved by a fault not known: a copy was left: $left"

# A fault met reading is never the machine's to end a build by, whatever
# its number: what is read is what sessions put there. The record, which
# keeps no home here, there being none: one is built without its rows.
for fault in read=EIO open=EAGAIN open=ENXIO; do
  laid "a record whose $fault fails"
  build "a record whose $fault fails" "$disk" "$fault:sites.json"
  words=$(worded "${fault#*=}")
  want="home: $work/a record whose $fault fails/sites.json can't be opened"
  ends "a record whose $fault fails" "$record" "$want ($words, $unknown), $none"
  says "a record whose $fault fails" "home: 0 sites, 0 kept; strips on 0 pages"
done
# The record is read where its link leads, which a session chooses: here a
# file of the system's own whose every read fails, where a system has it.
words=$(worded EIO)
if [ -r /proc/self/mem ]; then
  mkdir "$work/a record linked to a file no read of which ends well"
  ln -s /proc/self/mem "$work/a record linked to a file no read of which ends well/sites.json"
  build "a record linked to a file no read of which ends well"
  want="home: $work/a record linked to a file no read of which ends well/sites.json"
  ends "a record linked to a file no read of which ends well" "$record" \
    "$want can't be opened ($words, $unknown), $none"
else
  echo "note: no /proc/self/mem here, so a record's failing read is the stand-in's alone" >&2
fi
# A page read for its strip keeps the one it had, and is read again for its
# scripts, which is said too; a page read only for its scripts costs that
# line, the home whole by then; and a list that can't be compared with what
# is to be written is written over, with nothing said.
laid "a page whose read fails"
build "a page whose read fails" "$disk" read=EIO:wren/index.html
want="home: the strip of \"wren/index.html\" wasn't written: it can't be read or written"
scripts="wasn't read for its scripts ($words, $unknown)"
ends "a page whose read fails" 0 \
  "$want ($words, $unknown)"$'\n'"home: \"wren/index.html\" $scripts"
laid "a page read for its scripts whose read fails" "$gull}"
mkdir "$work/a page read for its scripts whose read fails/gull"
printf '<!doctype html>\n<body>\n' \
  > "$work/a page read for its scripts whose read fails/gull/index.html"
build "a page read for its scripts whose read fails" "$disk" read=EIO:gull/index.html
ends "a page read for its scripts whose read fails" 0 "home: \"gull/index.html\" $scripts"
says "a page read for its scripts whose read fails" "home: 3 sites, 0 kept; strips on 1 pages"
laid "a list whose read fails"
build "a list whose read fails"
# Other bytes of the list's own length stand there by then, since only a
# file of that length is opened to be compared: a list taken as current
# where it can't be read would keep them, and lack its rows.
sized=$(wc -c < "$work/a list whose read fails/llms.txt")
printf '%*s' "$sized" '' > "$work/a list whose read fails/llms.txt"
build "a list whose read fails" "$disk" read=EIO:llms.txt
ends "a list whose read fails" 0 ""
whole "a list whose read fails" index.html llms.txt index.md rows.json

# The sites' folder is made where there is none and the machine declares
# rows. What stands at its name is the sessions' as what stands in it is:
# one line, nothing written, and the code a switch goes on past.
echo 'no folder' > "$work/a file where the sites' folder goes"
echo '{"sites": []}' > "$work/declared.json"

# Builds the home of the rows the machine declares, here none, in $work/$1,
# which is not there for the build to make it, under the words after it
# where given, a program the builder runs in. How it ended is kept in
# $ended and what it said on standard error in $told.
declared() {
  local root=$work/$1
  shift
  ended=0
  "$python" "$@" "$sources/home.py" "$sources" "$root" "$theme" "$work/declared.json" \
    > /dev/null 2> "$work/declared.said" || ended=$?
  told=$(< "$work/declared.said")
}

declared "a file where the sites' folder goes"
unmade="home: the sites' folder can't be made"
want="$unmade (what stands there, or on the way to it, is no folder), so nothing was written"
ends "a file where the sites' folder goes" "$record" "$want"
# A fault the home doesn't know, met making the folder, is said in the
# system's words and ends the build the same way.
words=$(worded ESTALE)
declared "a sites' folder made by a fault not known" "$disk" found=ESTALE
ends "a sites' folder made by a fault not known" "$record" \
  "$unmade ($words, $unknown), so nothing was written"
# A fault the machine is shown to have made ends the build there as the
# machine's, and its line names no file, since the folder is the file.
words=$(worded EROFS)
declared "a sites' folder made on a read-only mount" "$disk" found=EROFS
[ "$ended" = 1 ] ||
  fail "a sites' folder made on a read-only mount: the build ended $ended, not 1"
[ "${told##*$'\n'}" = "home: the sites' folder: $words; $mends" ] ||
  fail "a sites' folder made on a read-only mount: standard error ended: ${told##*$'\n'}"
[ ! -e "$work/a sites' folder made on a read-only mount" ] ||
  fail "a sites' folder made on a read-only mount: the folder was made"
# Being refused there ends no build either, and is said as where it was
# met and as nobody's: the folder the sites' folder goes in is no session's
# to write, so the words for a folder a session closed would be untrue of
# it. Once by a folder the account may not write, and once by the stand-in
# where the folder's mode allows the making.
mkdir "$work/shut"
chmod a-w "$work/shut"
for refusal in EACCES EPERM; do
  words=$(worded "$refusal")
  if [ "$refusal" = EACCES ]; then
    declared shut/sites
  else
    declared "a sites' folder whose making is refused" "$disk" found=EPERM
  fi
  ends "a sites' folder whose making is refused by $refusal" "$record" \
    "$unmade ($words, at the folder it goes in or on the way there), so nothing was written"
done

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
passes "names too long" make=ENAMETOOLONG "its name is too long" "$mended"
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
# The builder's line names the command that builds the home, which at a
# switch would leave the rest of the switch undone, so the step says after
# it that the switch is to be run again.
before=${told%$'\n'*}
[[ ${before##*$'\n'} == "home: \"home.css\" $folder: "*"; $mends" ]] ||
  fail "a switch on a disk with no room: before its last line the step said: $before"
[ "${told##*$'\n'}" = "$half" ] ||
  fail "a switch on a disk with no room: the step ended saying: ${told##*$'\n'}"

# A record caught half written keeps the last build, but where no home is
# built yet there is none to keep: one is built with none of its rows, the
# fault said, and the build ends 0, since the record's next change mends it.
mkdir -p "$work/a record that is no JSON, with no home yet"
echo '{"sites": [' > "$work/a record that is no JSON, with no home yet/sites.json"
build "a record that is no JSON, with no home yet"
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
# A page at its most is read whole, which is what finds where its strip
# would go, and the strip isn't written, since it would take the page past
# its most and no later build could read it: that is said, and said again
# by the next build, which reads the page as the first left it.
most=$((32 * 1024 * 1024))
laid "a page at its most"
truncate -s "$most" "$work/a page at its most/wren/index.html"
want="home: the strip of \"wren/index.html\" wasn't written: it can't be read or written"
for _ in once again; do
  build "a page at its most"
  ends "a page at its most" 0 "$want (with its strip it would be larger than 32 MB)"
done
sized=$(wc -c < "$work/a page at its most/wren/index.html")
[ "$sized" = "$most" ] || fail "a page at its most: the page is now of $sized bytes"
laid "a page past its most"
truncate -s "$((most + 1))" "$work/a page past its most/wren/index.html"
build "a page past its most"
ends "a page past its most" 0 "$want (it is larger than 32 MB)"

# A record that is a link is read where it leads, as a page is.
mkdir -p "$work/a record that is a link/wren"
printf '<!doctype html>\n<body>\n<main></main>\n' > "$work/a record that is a link/wren/index.html"
printf '{"sites": [\n%s,\n%s\n]}\n' "$tern" "$wren" > "$work/led-to.json"
ln -s ../led-to.json "$work/a record that is a link/sites.json"
build "a record that is a link"
ends "a record that is a link" 0 ""
whole "a record that is a link" index.html llms.txt index.md rows.json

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

# The step at a switch looks for the home's page in the sites' folder, the
# builder's second word, so with too few words to hold one it says its
# usage and runs nothing, where it once ran the builder and then failed
# looking for the folder.
mkdir "$work/a step with too few words"
printf 'import sys\n\nsys.exit(%s)\n' "$record" > "$work/a step with too few words/home.py"
# Handed the builder alone, and then the builder and its sources, which is
# one word short of the sites' folder: the most words that are too few.
for sourced in "" "$sources"; do
  ended=0
  "$python" "$sources/at-a-switch.py" "$work/a step with too few words/home.py" \
    ${sourced:+"$sourced"} > /dev/null 2> "$work/step.said" || ended=$?
  told=$(< "$work/step.said")
  ends "a step with too few words${sourced:+, its sources the last}" 1 \
    "usage: at-a-switch.py <builder> <sources> <root> [<argument> ...]"
done

finished
