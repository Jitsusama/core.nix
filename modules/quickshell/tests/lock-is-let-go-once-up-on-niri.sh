# shellcheck shell=bash
# Starts the shell's lock alone (lock.qml, in the account's shell folder) on
# the niri tests/lib/nested-niri.sh runs, and holds what it says of itself
# (`held`, which the want bell and the sessions opened behind it read) to the
# lock itself. Let go in the turn it was asked for, before niri answered, it
# waits for niri to say it's up and is let go then, the shell still there to
# answer: niri ended the shell's connection over an unlock sent before that.
# Asked for again in that turn, it stays up. Up on every screen, it says
# it's held, and let go, that it isn't. And its word put false from outside
# lets go of no lock that is up, since a lock that fails must fail locked.
# The still-keys line (Still.qml), bound here as the shell binds it, says
# the lock's word as it stands each time.
# Nobody types here, so no password is ever checked: the lock is let go as
# a program lets it go.
# usage: lock-is-let-go-once-up-on-niri.sh <shell folder> <logs> <shell-says.sh>
set -euo pipefail

shell=$1
logs=$2
# shellcheck source=SCRIPTDIR/../../../tests/lib/shell-says.sh
source "$3"
# How long, in tenths of a second, the shell may take to say each thing.
saying=300
said=$logs/shell.log

qs -p "$shell" > "$said" 2>&1 &
drawing=$!
trap 'kill "$drawing" 2> /dev/null || true' EXIT

says "Configuration Loaded"

# What the shell answers a call: `asked <target> <function>`.
asked() {
  if ! qs -p "$shell" ipc call "$1" "$2"; then
    echo "The shell didn't answer $1 $2:" >&2
    cat "$said" >&2
    exit 1
  fi
}

# How many times the shell has said something: `times <words>`.
times() {
  grep -c -F "$1" "$said" || true
}
up="lock: drawn on every screen"
down="lock: lifted"

# Fails unless the still-keys line says the lock's word so:
# `written <true|false> <when>`.
line=${XDG_RUNTIME_DIR:?}/quickshell-still
written() {
  local got
  # Read once: the line judged is the line shown.
  got=$(cat "$line" 2>&1 || true)
  if ! grep -qE "^\{.*,\"locked\":$1\}\$" <<< "$got"; then
    echo "quickshell-still doesn't say locked $1 $2, but:" >&2
    printf '%s\n' "$got" >&2
    exit 1
  fi
}

# Fails unless the lock says of itself, and is, as given:
# `stands <held> <locked> <when>`.
stands() {
  local held locked
  held=$(asked lock-check held)
  locked=$(asked lock isLocked)
  if [ "$held $locked" != "$1 $2" ]; then
    echo "The lock says held $held and is locked $locked, rather than $1 and $2, $3:" >&2
    cat "$said" >&2
    exit 1
  fi
}

stands false false "as the shell starts"
written false "as the shell starts"

# Asked for and let go in one turn, niri has answered neither. It's still
# being taken, so it says held; niri says it's up, and it's let go then.
drawn=$(times "$up")
lifted=$(times "$down")
both=$(asked lock-check askedThenLetGo)
if [ "$both" != true ]; then
  echo "A lock let go in the turn it was asked for says held $both before niri answered:" >&2
  cat "$said" >&2
  exit 1
fi
says_again "$up" "$drawn"
says_again "$down" "$lifted"
stands false false "once let go in the turn it was asked for"

# Asked for again in that turn, the let go is taken back: it's up, and stays.
drawn=$(times "$up")
lifted=$(times "$down")
asked lock-check askedLetGoThenAsked > /dev/null
says_again "$up" "$drawn"
stands true true "asked for, let go and asked for again in one turn"
written true "with the lock up"
after=$(times "$down")
if [ "$after" != "$lifted" ]; then
  echo "A lock asked for again in the turn it was let go was lifted all the same:" >&2
  cat "$said" >&2
  exit 1
fi

# Up on every screen, it says so, and let go, it says that.
asked lock release
says_again "$down" "$lifted"
stands false false "once it's let go"
written false "once the lock is let go"

# Its word put false while it's up lets go of nothing.
drawn=$(times "$up")
lifted=$(times "$down")
asked lock lock
says_again "$up" "$drawn"
stands true true "once it's drawn on every screen"
asked lock-check putFalse
stands false true "with its word put false while it's up"
asked lock release
says_again "$down" "$lifted"
stands false false "once that one is let go"
