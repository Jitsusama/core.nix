# shellcheck shell=bash
# Runs the Quickshell test in ./shell.qml, tests/copy-sign.qml, and reads
# what it left in its log, which is all the journal tells of a copy a
# session made to his clipboard: one line at each ask, saying the sign was
# shown or dropped and why, with the address it was handed quoted and the
# bytes as the shell counted them, never the text and never a name; one
# more for a sign that went with no frame of it seen, as its moment was
# spent or another copy's took its place, naming the copy the same way and
# said before the line of the copy that took it, and never for a copy
# dropped or refused while it shows; and one for each ask it refused,
# saying what the ask lacked and nothing it was handed. A sign
# dropped for what may see the screen says what does, a cast or niri
# yet to say its casts, in the words the copies' hiding says it. The lines
# are read in the order the cases make them, so a sign dropped for one
# thing and said as dropped for another fails.
#
# Usage: copy-sign-said.sh QS, QS being Quickshell's own program.
set -euo pipefail

qs=$1
if ! timeout 60 "$qs" -p shell.qml > heard 2>&1; then
  cat heard
  exit 1
fi

# grep exits 1 where it finds none, which is an answer here.
grep -a -o -E 'clipboard: (showed|dropped|refused|the sign) [^[:cntrl:]]*' heard > said || true
night='"NIGHT1" copied'
showed="clipboard: showed that"
unseen="clipboard: the sign that"
went="went unseen, no frame of it said shown"
dropped="clipboard: dropped the sign that $night 12 bytes, since"
locked="clipboard: dropped the sign that $night 9 bytes, since his screen is locked"
address="clipboard: refused a sign asked with no session's address"
bytes="clipboard: refused a sign asked with no count of bytes"
if ! diff said - << LINES; then
$showed $night 1234 bytes
$showed $night 1 byte
$showed $night 65536 bytes
$showed "BARE01" copied 12 bytes
$showed "VOID77" copied 12 bytes
$showed "GONE99" copied 12 bytes
$showed "ALSO33" copied 12 bytes
$showed "JOIN55" copied 12 bytes
$showed "LONE66" copied 12 bytes
$showed $night 12 bytes
$unseen $night 12 bytes $went
$showed "HULL22" copied 40 bytes
$showed $night 7 bytes
$locked
$address
$unseen $night 7 bytes $went
$showed $night 12 bytes
$locked
$dropped his desktop marks him away
$dropped his screen is locked
$dropped a call is on
$dropped 1 cast sees the screen (PipeWire)
$dropped niri hasn't said its casts yet
$showed $night 12 bytes
$dropped his desktop marks him away
$dropped his screen is locked
$dropped a call is on
$address
$address
$address
$address
$address
$address
$bytes
$bytes
$bytes
$bytes
$bytes
$bytes
$bytes
$bytes
$bytes
LINES
  echo "FAIL said the copy lines above marked <, meant those marked >, in that order" >&2
  cat heard
  exit 1
fi
