# shellcheck shell=bash
# copy-text on a real niri, nested in the build sandbox
# (tests/lib/nested-niri.sh runs this with NIRI_SOCKET at niri). Asked as a
# terminal of the session asks, the text on its standard input comes to the
# session's clipboard byte for byte, whatever marks and lines it holds, as
# plain text whatever its bytes look like, nothing in it runs, and the file
# it was held in is gone. Asked with a word, or with no text, it is refused
# and the clipboard keeps what it held. Asked as an act asks, with no
# environment but the runtime folder, it copies nothing while the only niri
# there is one no session started, and nothing where a niri is gone; no ask
# leaves the text behind in a file, and an ask takes away a file an earlier
# one left, though never one new enough to be an ask under way.
# usage: copies-text-on-niri.sh <copy-text>
set -euo pipefail

copy=$1
# Set by tests/lib/nested-niri.sh.
runtime=${XDG_RUNTIME_DIR:?}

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

# The marks would each run or split the text in a shell, and its lines,
# its tab and its last line's missing end are to arrive as they are.
printf '%s\n' "a \$(touch ran) and \`touch ran\`; touch ran" "-n 'two'	\"words\" \\" > text
printf 'no end' >> text
said=$("$copy" < text) || fail "copy-text failed on a session's niri: $said"
[ "$said" = "asked the desktop here to hold 67 bytes of text on its clipboard" ] ||
  fail "it said: $said"
holds text
[ ! -e ran ] || fail "a mark in the text ran"
keeps_no_file "the text was left in a file"

# Bytes that open as a picture does are held as text all the same.
printf '\x89PNG\r\n\x1a\nnot a picture' > picture
"$copy" < picture > /dev/null || fail "copy-text failed on bytes that open as a picture does"
holds picture
kinds=$(wl-paste --list-types)
[[ $kinds != *image/* ]] || fail "bytes that open as a picture does were held as one: $kinds"

# A wrong ask is refused with 64 and the clipboard keeps what it held.
refused() {
  local status=0
  "$copy" "$@" > /dev/null 2>&1 || status=$?
  [ "$status" = 64 ] || fail "copy-text $* ended $status, not 64"
}
refused words < text
refused -- < text
refused < /dev/null
keeps_no_file "a refused ask left a file"
holds picture

# As an act asks: no environment, so no niri is named. The nested niri
# was started by no session, so it isn't asked.
status=0
said=$(env -i XDG_RUNTIME_DIR="$runtime" "$copy" < text 2>&1) || status=$?
[ "$status" = 69 ] || fail "with no session's niri it ended $status, not 69: $said"
[[ $said == "no one is signed in at this machine's desktop, so nothing was copied" ]] ||
  fail "with no session's niri it said: $said"
keeps_no_file "an ask with no session's niri left a file"

# A session's niri that is gone leaves its socket's name: the ask fails,
# says so and keeps no file.
status=0
said=$(NIRI_SOCKET=$runtime/gone.sock "$copy" < text 2>&1) || status=$?
[ "$status" = 69 ] || fail "with its niri gone it ended $status, not 69: $said"
[[ $said == "this machine's desktop didn't answer, so nothing was copied"* ]] ||
  fail "with its niri gone it said: $said"
keeps_no_file "an ask of a niri that is gone left a file"
holds picture

# Text an earlier ask left, where niri took the ask and what it started
# never ran, goes at the next ask; a file new enough to be another ask
# under way stays.
touch -d '10 minutes ago' "$runtime/copy-text.leftover"
touch "$runtime/copy-text.underway"
"$copy" < text > /dev/null || fail "copy-text failed beside files of other asks"
holds text
[ ! -e "$runtime/copy-text.leftover" ] || fail "text an earlier ask left was kept"
[ -e "$runtime/copy-text.underway" ] || fail "the file of an ask under way was taken away"
rm "$runtime/copy-text.underway"
keeps_no_file "an ask beside other asks' files left a file"
