# shellcheck shell=bash
# Starts the shell's word on whether Joel is away (away.qml, in the account's
# shell folder) on the niri tests/lib/nested-niri.sh runs, nine times over,
# each from what the shell before it left in the runtime folder: its last
# word, kept past its end, and whether someone is marked at the machine.
# Nothing types here, so each start's first second passes with no key, and
# the keys this asks for come at Away's own door (away.qml): that the
# compositor tells of a key stays the desktop's to show (docs/testing.md,
# The Desktop on niri). Each start is read once the shell has said two seconds
# passed with no key, which comes after its own look at the first, but for
# three read as soon as they have loaded, for a shell's first word. Over the
# last two starts something comes to keep the screen awake, which is no
# key: over one that started with him away, and over one that said him
# away itself. The check's shell stands that in and says once the
# compositor counts it, and the last is started asked to say him away
# after a second with no key rather than ten minutes (away.qml), so
# nothing here waits on a time of its own.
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

# Starts a shell logging to a file of its own, and waits only until it has
# loaded, its first word written and its first second not yet looked at:
# `begun <name>`. What the caller sets before it reaches the shell, as
# AWAY_CHECK_SOON does.
begun() {
  said=$logs/shell-$1.log
  qs -p "$shell" > "$said" 2>&1 &
  drawing=$!
  says "Configuration Loaded"
}

# Starts a shell so, and waits until its first look is done:
# `started <name>`.
started() {
  begun "$1"
  says "away check: two seconds with no key"
}

# Asks the check's shell for one of the things it stands in: `asked <what>`.
asked() {
  if ! qs -p "$shell" ipc call away-check "$1"; then
    echo "The check's shell wouldn't be asked to $1:" >&2
    cat "$said" >&2
    exit 1
  fi
}

# Fails unless the shell, asked, says him away, and the mark and the word
# kept say so, with something keeping the screen awake and no key come:
# `kept_away <of what start>`. Asked once the shell has said the compositor
# counts what keeps the screen, which it tells every reading of in one go.
kept_away() {
  local word
  says "away check: the screen is kept awake, and no key came"
  word=$(qs -p "$shell" ipc call away-check word) || word="no answer"
  if [ "$word" != away ]; then
    echo "The shell says '$word' rather than 'away' for $1:" >&2
    cat "$said" >&2
    exit 1
  fi
  reads away "$1"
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

# A shell's first word is the one the shell before it left: where that said
# him away, the mark and the word kept say away as the shell loads, before
# its first second is looked at, and not "here" until then. So a shell that
# ends inside its first second, as one a switch starts twice over does,
# leaves away to the next, which nobody marked at the machine leaves away
# still.
begun first-word
reads away "a shell just loaded where the last said him away"
ended
begun twice-over
reads away "a shell just loaded where the one before it ended inside its first second"
says "away check: two seconds with no key"
says "nobody is marked at the machine"
reads away "a shell started after one that ended inside its first second"
ended

# A key inside that first second is his all the same: he's here from it,
# and the journal is told, as it is of any key that ends his being away.
begun keyed
asked key
says "away: a key, so Joel is here again"
reads here "a shell started where the last said him away, at a key inside its first second"
ended

# The word that shell kept says here to the next. Where the last said away
# but someone is marked at the machine by then, as a key since would have,
# he's here.
printf 'away\n' > "$kept"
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
asked hold
kept_away "a shell started away, something then keeping the screen awake with no key"
if grep -qF "a key, so Joel is here again" "$said"; then
  echo "The shell took what keeps the screen awake for a key of his:" >&2
  cat "$said" >&2
  exit 1
fi
ended

# Nor does it bring him back over a shell that said him away itself, by its
# own time with no key and nothing keeping the screen: he is away until his
# next key. Each notice drawn with nobody there kept the screen for a
# moment, and the mark read "here" for ten minutes after each (home,
# 2026-12-14 13:00Z).
rm -f "$kept" "$someone"
AWAY_CHECK_SOON=1 started gone
says "away check: the shell says away"
asked hold
kept_away "a shell that said him away itself, something then keeping the screen awake"
if grep -qF "away check: the shell says here" "$said"; then
  echo "The shell said him here by what keeps the screen awake, no key come:" >&2
  cat "$said" >&2
  exit 1
fi

# His next key is what brings him back, and the journal is told of it as
# it was told he went.
says "so Joel is away"
asked key
says "away: a key, so Joel is here again"
says "away check: the shell says here"
reads here "a shell that said him away itself, at his next key"
