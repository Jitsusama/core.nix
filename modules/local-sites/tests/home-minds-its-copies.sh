# shellcheck shell=bash
# Checks what the home's builder does with its copies: each file is written
# as a copy beside it, under a name of the build's own, and moved over it.
# A build makes its copy new and through no link, so at the name it will
# make it by a link elsewhere has nothing written through it, a file no
# build can open is taken away and the copy made again, and a folder is
# said, by the copy's name, and passed over. A build held between making a
# copy and moving it, while a second builds the home whole, ends 0 as the
# second does, its copy left to it; one whose copy is taken away there, as
# a session can, says so as the sessions' and passes the file over; one
# stopped there by a signal, TERM or HUP, leaves no copy, says in one line
# that it was stopped and ends as a program that signal ends, which Python
# tells from an exit where a shell can't, as does the step at a switch
# that runs it, and as does one both signals reach together, which stops
# once, and one whose standard error can't be written, which says nothing;
# and one started ignoring HUP goes on past it and builds the home
# whole. A copy under the
# number of a build no longer running is taken away by a build that writes
# its file, one under a running process's number is left, and one that
# can't be taken away, whatever stops it, is left unsaid. The builds held
# run on the stand-in
# for a disk (home-on-a-failing-disk.py, the third word here), which holds
# a build's first move. Every case runs, so one failure names each case
# that fails. What the cases share with the faults' is the fourth word
# here (home-cases.sh).
# usage: home-minds-its-copies.sh <python> <sources> <failing-disk> <shared>
set -euo pipefail

# shellcheck source=modules/local-sites/tests/home-cases.sh
. "$4" home-minds-its-copies "$@"
disk=$3
folder="in the sites' folder"
start="\`systemctl --user start local-sites-home\`"
# The code the builder keeps for what sessions write.
record=$("$python" -c 'import os; print(os.EX_DATAERR)')
stays="and each stays so until what is in its way is moved; then $start builds it again."
mended="and each stays so until what stops each is mended; then $start builds it again."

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

# A copy taken away between its making and its move, as a session that
# clears the folder's copies can, is the sessions': the build is held at its
# first move while the copy goes, and its move then finds none.
laid "a copy taken away before its move"
"$python" "$disk" "held=$work/took" "$sources/home.py" "$sources" \
  "$work/a copy taken away before its move" "$theme" > /dev/null 2> "$work/took.said" &
held=$!
reached "$work/took"
rm "$work/a copy taken away before its move/.home.css.$held.new" ||
  fail "a copy taken away before its move: the build held had made no copy"
touch "$work/took"
ended=0
wait "$held" || ended=$?
told=$(< "$work/took.said")
want="home: home.css $folder can't be written"
want+=" (its copy, or the folder it is in, was taken away meanwhile): passed over"
ends "a copy taken away before its move" "$record" "$want"$'\n'"home: 1 passed over, $mended"

# Runs the build of $1 held at its first move, in a program that says how
# it ended as Python tells it, a signal's number below nothing and an
# exit's code as it is, which a shell's own wait can't tell apart: both a
# build TERM ended and one that exited 143 read 143 there. $2 is how the
# build is started as to HUP, ignoring it (SIG_IGN) or, as when it is
# nothing, with the system's own way (SIG_DFL), and TERM is always started
# so: the program sets both itself, since a build keeps a signal it was
# started ignoring, these cases may be started ignoring one, and a shell
# can't give back a signal it was started ignoring. The words after it
# are a program the builder runs in, where one is given. The program's
# number is kept in $holder and the build's own, read off its copy's
# name, in $number, which is nothing where the build never got there.
# What the build says on standard error is kept beside it, or goes to
# the open descriptor $hears where that is set.
ending='import signal, sys; from subprocess import DEVNULL, run;'
ending+=' signal.signal(signal.SIGHUP, getattr(signal, sys.argv[1]));'
ending+=' signal.signal(signal.SIGTERM, signal.SIG_DFL);'
ending+=' print(run(sys.argv[2:], check=False, stdout=DEVNULL).returncode)'
held() {
  local name=$1 hup=${2:-SIG_DFL} said
  shift
  [ $# = 0 ] || shift
  exec {said}> "$work/$name.said"
  "$python" -c "$ending" "$hup" "$python" "$@" "$disk" "held=$work/$name.go" \
    "$sources/home.py" "$sources" "$work/$name" "$theme" \
    > "$work/$name.ended" 2>&"${hears:-$said}" &
  holder=$!
  exec {said}>&-
  reached "$work/$name.go"
  number=$(find "$work/$name" -name '.home.css.*.new' -printf '%f')
  number=${number#.home.css.}
  number=${number%.new}
  [ -n "$number" ] || fail "$name: the build never reached its first move"
}

# Holds that the build of $1, held between making its first copy and moving
# it and sent the signals $2 there, left no copy, said in one line that the
# first of them stopped it, and ended as a program that signal ends. The
# words after them are a program the builder runs in. The copy left is what
# shows the builder heard a signal at all. The build is stopped while the
# signals are sent, so every one of them is there before it hears the
# first, and Python hears them lowest number first, which is the order
# they are given in.
unfinished="before it was done: no file is left half written, though some may be the last"
unfinished+=" build's still; $start builds it again."
stops() {
  local name=$1 by left each
  local -a signals
  read -r -a signals <<< "$2"
  shift 2
  laid "$name"
  held "$name" "" "$@"
  # A build that never got there is said already, and is left to end alone:
  # a signal would end only the program that holds it.
  if [ -n "$number" ]; then
    kill -STOP "$number"
    for each in "${signals[@]}"; do
      kill "-$each" "$number"
    done
    kill -CONT "$number"
  fi
  wait "$holder" || true
  [ -n "$number" ] || return 0
  ended=$(< "$work/$name.ended")
  told=$(< "$work/$name.said")
  by=$(kill -l "${signals[0]}")
  [ "$ended" = "-$by" ] || fail "$name: the build ended $ended, not -$by as that signal ends one"
  [ "$told" = "home: stopped by ${signals[0]} $unfinished" ] ||
    fail "$name: standard error said: $told"
  left=$(find "$work/$name" -name '.*.new' -printf '%P ')
  [ -z "$left" ] || fail "$name: a copy was left in the sites' folder: $left"
}

# A build stopped by a signal takes away the copy it was making, as one that
# fails does, and then ends as a program that signal ends, which the home's
# unit counts as the unit stopped and no failure of the build's.
stops "a build stopped by TERM" TERM
stops "a build stopped by HUP" HUP
# Two signals close together, as a terminal closing and a shell's word to
# its jobs are, stop it once: the second is there as the first's exit
# takes the copy away, and neither stops that nor says a line of its own.
stops "a build stopped by HUP and TERM at once" "HUP TERM"
# The step at a switch runs the builder in its own program, so it ends as
# the builder does, by the signal, and the switch ends at the step, as it
# does when the signal reaches the step itself.
stops "a step at a switch stopped by TERM" TERM "$sources/at-a-switch.py"
# A build whose standard error can't be written, as a closed terminal's
# can't once its HUP is sent, has nowhere to say it was stopped. It still
# leaves no copy and ends as a program that signal ends: the line is no
# part of the end. A descriptor opened for reading alone stands in for
# that terminal: it refuses every write on any system, where a device
# that is always full is Linux's alone.
unsaid="a build stopped by HUP with nowhere to say so"
laid "$unsaid"
: > "$work/$unsaid.shut"
exec {hears}< "$work/$unsaid.shut"
held "$unsaid"
exec {hears}<&-
unset hears
[ -z "$number" ] || kill -HUP "$number"
wait "$holder" || true
if [ -n "$number" ]; then
  ended=$(< "$work/$unsaid.ended")
  by=$(kill -l HUP)
  [ "$ended" = "-$by" ] ||
    fail "$unsaid: the build ended $ended, not as HUP ends one"
  left=$(find "$work/$unsaid" -name '.*.new' -printf '%P ')
  [ -z "$left" ] || fail "$unsaid: a copy was left in the sites' folder: $left"
fi
# A build started ignoring HUP, as a switch run to outlive its terminal
# is, goes on past one and builds the home whole.
laid "a build started ignoring HUP"
held "a build started ignoring HUP" SIG_IGN
[ -z "$number" ] || kill -HUP "$number"
touch "$work/a build started ignoring HUP.go"
wait "$holder" || true
ended=$(< "$work/a build started ignoring HUP.ended")
told=$(< "$work/a build started ignoring HUP.said")
[ "$ended" = 0 ] || fail "a build started ignoring HUP: the build ended $ended: ${told##*$'\n'}"
whole "a build started ignoring HUP" index.html llms.txt index.md rows.json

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
# So does one whose taking away fails by a fault the home doesn't know,
# which only the stand-in can make of a plain file: the build goes on,
# says nothing of it and writes the file all the same.
laid "a copy no longer wanted that can't be taken away"
echo 'half a copy' > "$work/a copy no longer wanted that can't be taken away/.rows.json.$gone.new"
build "a copy no longer wanted that can't be taken away" "$disk" \
  "take=ESTALE:.rows.json.$gone.new"
ends "a copy no longer wanted that can't be taken away" 0 ""
left=$(find "$work/a copy no longer wanted that can't be taken away" -name '.*.new' -printf '%P')
[ "$left" = ".rows.json.$gone.new" ] ||
  fail "a copy no longer wanted that can't be taken away: the copies left are: $left"
grep -q 'Tern' "$work/a copy no longer wanted that can't be taken away/rows.json" ||
  fail "a copy no longer wanted that can't be taken away: rows.json wasn't written"

finished
