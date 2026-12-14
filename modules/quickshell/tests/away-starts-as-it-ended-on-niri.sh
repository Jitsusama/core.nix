# shellcheck shell=bash
# Starts the shell's word on whether Joel is away (away.qml, in the account's
# shell folder) on the niri tests/lib/nested-niri.sh runs, five times over,
# each from what the shell before it left in the runtime folder: its last
# word, kept past its end, and whether someone is marked at the machine.
# Nothing types here, so each start's first second passes with no key, and a
# key bringing him back stays the desktop's to show (docs/testing.md, The
# Desktop on niri). Each start is read once the shell has said two seconds
# passed with no key, which comes after its own look at the first. Over the
# last start something comes to keep the screen awake, which is no key.
# The check's shell stands that in and says once the compositor counts it
# (away.qml), so nothing here waits on a time of its own.
# usage: away-starts-as-it-ended-on-niri.sh <shell folder> <logs> <shell-says.sh>
set -euo pipefail

shell=$1
logs=$2
# shellcheck source=SCRIPTDIR/../../../tests/lib/shell-says.sh
source "$3"

# How long, in tenths of a second, the shell may take to say each thing.
saying=300
mark=${XDG_RUNTIME_DIR:?}/quickshell-away
kept=$XDG_RUNTIME_DIR/quickshell-away-kept
someone=$XDG_RUNTIME_DIR/someone-at-the-machine
drawing=
said=

# Ends the shell, and takes its mark away as its unit does when it stops.
ended() {
  if [ -n "$drawing" ]; then
    kill "$drawing" 2> /dev/null || true
    wait "$drawing" 2> /dev/null || true
    drawing=
  fi
  rm -f "$mark"
}
trap ended EXIT

# Starts a shell logging to a file of its own, and waits until its first
# look is done: `started <name>`.
started() {
  said=$logs/shell-$1.log
  qs -p "$shell" > "$said" 2>&1 &
  drawing=$!
  says "Configuration Loaded"
  says "away check: two seconds with no key"
}

# Fails unless the mark and the word kept beside it both say what's meant:
# `reads <word> <of what start>`.
reads() {
  local file word
  for file in "$mark" "$kept"; do
    word=
    read -r word < "$file" || true
    if [ "$word" != "$1" ]; then
      echo "${file##*/} says '$word' rather than '$1' for $2:" >&2
      cat "$said" >&2
      exit 1
    fi
  done
}

# The first shell of a session finds no word kept, and starts with him here.
rm -f "$kept" "$someone"
started first
reads here "a shell with no shell before it"
ended

# A shell whose last one said him away, with nobody marked at the machine,
# says he's away still, and keeps that word itself.
printf 'away\n' > "$kept"
started away
says "nobody is marked at the machine"
reads away "a shell started where the last said him away and nobody is marked there"
ended

# The word that shell kept says away to the next, but someone is marked at
# the machine by then, as a key since would have: he's here.
touch "$someone"
started marked
says "someone is marked at the machine"
reads here "a shell started where the last said him away but someone is marked there"
ended

# And a shell whose last one said him here starts with him here, nobody
# marked or not.
rm -f "$someone"
started here
reads here "a shell started where the last said him here"
if grep -qF "the shell before said Joel away" "$said"; then
  echo "A shell whose last one said him here looked for him as if it had said away:" >&2
  cat "$said" >&2
  exit 1
fi
ended

# Something that comes to keep the screen awake, as a video or a call does,
# is no key of his: over a shell that started with him away, he's away
# still. Read with what keeps the screen awake, the second with no key
# ended at it, and the shell said "a key, so Joel is here again" at a
# notice drawn with nobody there (home, 2026-12-14 12:49Z).
printf 'away\n' > "$kept"
started kept-awake
says "nobody is marked at the machine"
if ! qs -p "$shell" ipc call away-check hold; then
  echo "The check's shell wouldn't be asked to keep the screen awake:" >&2
  cat "$said" >&2
  exit 1
fi
says "away check: the screen is kept awake, and no key came"
word=$(qs -p "$shell" ipc call away-check word) || word="no answer"
if [ "$word" != away ]; then
  echo "The shell says '$word' rather than 'away' once something keeps the screen awake:" >&2
  cat "$said" >&2
  exit 1
fi
reads away "a shell started away, something then keeping the screen awake with no key"
if grep -qF "a key, so Joel is here again" "$said"; then
  echo "The shell took what keeps the screen awake for a key of his:" >&2
  cat "$said" >&2
  exit 1
fi
