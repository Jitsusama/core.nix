# shellcheck shell=bash
# copy-text on a real niri, nested in the build sandbox
# (tests/lib/nested-niri.sh runs this with NIRI_SOCKET at niri), with a
# stand-in for the shell it asks to show a sign of each copy
# (tests/sign-said.sh, which writes how it was asked and answers what a
# file says). Asked as a terminal of the session asks, with one session's
# address, it asks the shell for a sign with that address and the bytes it
# counted, and where the shell answers `shown` the text on its standard
# input comes to the session's clipboard byte for byte, whatever marks and
# lines it holds, as plain text whatever its bytes look like, nothing in it
# runs, and the file it was held in is gone. Where the shell answers
# anything else, answers nothing in time, fails or isn't there, nothing is
# copied, and each is told in the same words, which say no reason. Asked
# with any word but one address, or with no text, it is refused before the
# shell is asked and the clipboard keeps what it held. Asked as an act
# asks, with no environment but the runtime folder, it copies nothing
# while the only niri there is one no session started, asks the shell
# under that folder, a home and a locale once a session's is, and copies
# nothing where a niri is gone; no ask leaves the text behind in a file,
# and an ask takes away a file an earlier one left, though never one new
# enough to be an ask under way.
# usage: copies-text-on-niri.sh <copy-text>
set -euo pipefail

copy=$1
# Both set by tests/lib/nested-niri.sh.
runtime=${XDG_RUNTIME_DIR:?}
nested=${NIRI_SOCKET:?}
# The session every ask here is made for, how each ask that copied
# nothing ends what it says, and the one sentence an ask the shell showed
# no sign for is told.
asker=A1B2C3
uncopied="so nothing was copied; say the text in your reply instead"
unsigned="no sign of the copy could be shown on this machine's desktop, $uncopied"

# Says what went wrong and what the runtime folder holds, where a file left
# behind or a socket that never came shows.
fail() {
  echo "FAIL: $*" >&2
  ls -A "$runtime" >&2
  exit 1
}

# Waits for the clipboard to hold exactly this file's bytes as plain text.
holds() {
  for _ in $(seq 100); do
    if wl-paste --no-newline --type text/plain > pasted 2> /dev/null && cmp -s "$1" pasted; then
      return 0
    fi
    sleep 0.1
  done
  fail "the clipboard didn't come to hold what $1 holds"
}

# Fails where the clipboard came to hold anything but this file's bytes
# within a second.
keeps() {
  # No event says a clipboard wasn't set: what niri starts sets it in well
  # under this, as each case that copies shows.
  sleep 1
  wl-paste --no-newline --type text/plain > pasted 2> /dev/null || fail "$2: it holds no text"
  cmp -s "$1" pasted || fail "$2"
}

# Waits for no text to be left in a file of the runtime folder.
keeps_no_file() {
  local left
  for _ in $(seq 100); do
    left=$(find "$runtime" -maxdepth 1 -name 'copy-text.*')
    [ -z "$left" ] && return 0
    sleep 0.1
  done
  fail "$1: $left"
}

# Has the shell's stand-in answer each ask from here with this.
answers() {
  printf '%s\n' "$1" > "$runtime/sign.says"
}

# Fails unless the shell was asked, since the last ask read here, to sign
# a copy of this many bytes by this session, under the runtime folder, a
# home and a locale. It says the home it was asked under.
signed() {
  local words under home locale
  [ -e "$runtime/sign.asked" ] || fail "the shell was asked for no sign of $2 bytes by $1"
  {
    read -r words && read -r under && read -r home && read -r locale
  } < "$runtime/sign.asked" || fail "the shell's stand-in wrote less than it was asked with"
  rm "$runtime/sign.asked"
  [ "$words" = "ipc --any-display call clipboard copied $1 $2" ] ||
    fail "the shell was asked: $words"
  [ "$under" = "$runtime" ] || fail "the shell was asked under the runtime folder $under"
  [ "$locale" = C.UTF-8 ] || fail "the shell was asked with the locale '$locale'"
  printf '%s\n' "$home"
}

# Fails where the shell was asked for a sign since the last ask read here.
unasked() {
  [ ! -e "$runtime/sign.asked" ] || fail "$1: $(< "$runtime/sign.asked")"
}

# The marks would each run or split the text in a shell, and its lines,
# its tab and its last line's missing end are to arrive as they are.
printf '%s\n' "a \$(touch ran) and \`touch ran\`; touch ran" "-n 'two'	\"words\" \\" > text
printf 'no end' >> text
answers shown
said=$("$copy" "$asker" < text) || fail "copy-text failed on a session's niri: $said"
[ "$said" = "asked the desktop here to hold 67 bytes of text on its clipboard" ] ||
  fail "it said: $said"
holds text
# A terminal of the session has a home, and the shell is asked under it.
under=$(signed "$asker" 67)
[ "$under" = "$HOME" ] || fail "the shell was asked under the home $under, not $HOME"
[ ! -e ran ] || fail "a mark in the text ran"
keeps_no_file "the text was left in a file"

# Bytes that open as a picture does are held as text all the same, for a
# session at the longest address a node hands an act.
longest=ABCDEFGHIJKLMNOPQRSTUVWXYZ012345
printf '\x89PNG\r\n\x1a\nnot a picture' > picture
"$copy" "$longest" < picture > /dev/null ||
  fail "copy-text failed on bytes that open as a picture does"
holds picture
signed "$longest" 21 > /dev/null
kinds=$(wl-paste --list-types)
[[ $kinds != *image/* ]] || fail "bytes that open as a picture does were held as one: $kinds"

# A wrong ask is refused with 64 before the shell is asked, and the
# clipboard keeps what it held.
refused() {
  local status=0
  "$copy" "$@" > /dev/null 2>&1 || status=$?
  [ "$status" = 64 ] || fail "copy-text $* ended $status, not 64"
  unasked "the shell was asked for a sign of a wrong ask, copy-text $*"
}
refused < text
refused "$asker" words < text
refused A1B2C < text
refused "${longest}6" < text
refused a1b2c3 < text
refused A1B2-3 < text
refused -- "$asker" < text
refused "$asker
$longest" < text
# The marks would each run in a shell.
refused "\$(touch ran)" < text
refused "\`touch ran\`" < text
[ ! -e ran ] || fail "a mark in the word ran"
refused "$asker" < /dev/null
keeps_no_file "a refused ask left a file"
keeps picture "a refused ask changed the clipboard"

# No sign, no copy: a sign the shell dropped, for each reason it drops
# one, an ask it refused, no word, a word it never says, the sign said
# after a warning, a call that failed though it said the sign was shown,
# and no answer in time each end 69 with the same words, copying nothing.
for answer in "dropped away" "dropped locked" "dropped call" "dropped shared" unsigned "" \
  Shown "no locale is set
shown" "shown and fails" waits; do
  answers "$answer"
  status=0
  said=$("$copy" "$asker" < text 2>&1) || status=$?
  [ "$status" = 69 ] || fail "answered '$answer' it ended $status, not 69: $said"
  [ "$said" = "$unsigned" ] || fail "answered '$answer' it said: $said"
  signed "$asker" 67 > /dev/null
done
# A shell that isn't there answers nothing.
rm "$runtime/sign.says"
status=0
said=$("$copy" "$asker" < text 2>&1) || status=$?
[ "$status" = 69 ] || fail "with no shell to ask it ended $status, not 69: $said"
[ "$said" = "$unsigned" ] || fail "with no shell to ask it said: $said"
signed "$asker" 67 > /dev/null
keeps_no_file "an ask the shell showed no sign for left a file"
keeps picture "a copy was made that the shell showed no sign for"
answers shown

# As an act asks: no environment, so no niri is named. The nested niri
# was started by no session, so neither it nor the shell is asked.
status=0
said=$(env -i XDG_RUNTIME_DIR="$runtime" "$copy" "$asker" < text 2>&1) || status=$?
[ "$status" = 69 ] || fail "with no session's niri it ended $status, not 69: $said"
[ "$said" = "no one is signed in at this machine's desktop, $uncopied" ] ||
  fail "with no session's niri it said: $said"
unasked "the shell was asked for a sign with no one signed in"
keeps_no_file "an ask with no session's niri left a file"

# A session's niri is one whose process was started with --session: here
# a process that only waits, named in a socket that leads to the nested
# niri's own. Asked with no environment then, the act finds it, and asks
# the shell under its runtime folder, a locale and a home it read itself,
# since it was handed none.
bash -c 'while :; do sleep 1; done' waits --session &
session=$!
trap 'kill "$session" 2> /dev/null || true' EXIT
ln -s "$nested" "$runtime/niri.wayland-9.$session.sock"
said=$(env -i XDG_RUNTIME_DIR="$runtime" "$copy" "$asker" < text 2>&1) ||
  fail "copy-text failed as an act asks: $said"
holds text
under=$(signed "$asker" 67)
[[ $under == /* ]] || fail "as an act asks, the shell was asked under the home '$under'"
keeps_no_file "an ask made as an act asks left a file"
kill "$session"
wait "$session" 2> /dev/null || true
rm "$runtime/niri.wayland-9.$session.sock"

# A session's niri that is gone leaves its socket's name: the ask fails,
# says so and keeps no file.
status=0
said=$(NIRI_SOCKET=$runtime/gone.sock "$copy" "$asker" < picture 2>&1) || status=$?
[ "$status" = 69 ] || fail "with its niri gone it ended $status, not 69: $said"
[[ $said == "this machine's desktop didn't answer, $uncopied"$'\n'* ]] ||
  fail "with its niri gone it said: $said"
keeps_no_file "an ask of a niri that is gone left a file"
signed "$asker" 21 > /dev/null
keeps text "an ask of a niri that is gone changed the clipboard"

# Text an earlier ask left, where niri took the ask and what it started
# never ran, goes at the next ask; a file new enough to be another ask
# under way stays.
touch -d '10 minutes ago' "$runtime/copy-text.leftover"
touch "$runtime/copy-text.underway"
"$copy" "$asker" < picture > /dev/null || fail "copy-text failed beside files of other asks"
holds picture
[ ! -e "$runtime/copy-text.leftover" ] || fail "text an earlier ask left was kept"
[ -e "$runtime/copy-text.underway" ] || fail "the file of an ask under way was taken away"
rm "$runtime/copy-text.underway"
keeps_no_file "an ask beside other asks' files left a file"
