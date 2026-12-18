# shellcheck shell=bash
# open-page on a real niri, nested in the build sandbox
# (tests/lib/nested-niri.sh runs this with NIRI_SOCKET at niri, whose PATH
# holds xdg-open's stand-in, tests/opened.sh). Asked as a terminal of the
# session asks, the niri named starts xdg-open on the address, one word
# whole whatever marks it holds, and nothing in it runs. Asked as an act
# asks, with no environment but the runtime folder, it opens nothing while
# the only niri there is one no session started, as a niri nested in a
# window is, and opens through the socket of one a session did start. Any
# words but one https address are refused before niri is asked, and where
# shapes are named, any address whose path a browser would ask for is of
# none of them.
# usage: opens-a-page-on-niri.sh <open-page> <opened>
set -euo pipefail

open=$1
opened=$2
# Both set by tests/lib/nested-niri.sh.
runtime=${XDG_RUNTIME_DIR:?}
nested=${NIRI_SOCKET:?}

fail() {
  echo "FAIL: $*" >&2
  [ -f "$opened" ] && sed 's|^|opened: |' "$opened" >&2
  exit 1
}

# Waits for xdg-open's stand-in to have said these lines and no others.
says() {
  local want got
  want=$(printf '%s\n' "$@")
  for _ in $(seq 100); do
    got=$(cat "$opened" 2> /dev/null) || got=
    [ "$got" = "$want" ] && return 0
    sleep 0.1
  done
  fail "xdg-open wasn't given exactly: $*"
}

# Fails where anything was opened within a second.
opens_nothing() {
  # No event says a thing wasn't started: niri starts what it is asked in
  # well under this, as each case that opens shows.
  sleep 1
  [ ! -s "$opened" ] || fail "$1"
}

# As a terminal of the session asks. The marks would each run or split
# the word in a shell.
marked="https://pages.example/a?b=\$(touch ran)&c=\`touch ran\`;touch ran #d e"
said=$("$open" "$marked") || fail "open-page failed on a session's niri: $said"
[ "$said" = "asked the desktop here to open $marked" ] || fail "it said: $said"
says 1 "$marked"
[ ! -e ran ] || fail "a mark in the address ran"
rm "$opened"

# Each wrong ask is refused with 64 and opens nothing.
refused() {
  local status=0
  "$open" "$@" > /dev/null 2>&1 || status=$?
  [ "$status" = 64 ] || fail "open-page $* ended $status, not 64"
}
refused
refused https://pages.example/a https://pages.example/b
refused http://pages.example/a
refused file:///etc/passwd
refused https://
refused -- https://pages.example/a
refused --path https://pages.example/a
opens_nothing "a refused ask opened something"

# Where shapes are named, a path of one opens, with what follows `#`.
shapes=(--path '/[^/]+/notes' --path '/[^/]+/(pull|issues)/[0-9]+')
said=$("$open" "${shapes[@]}" 'https://pages.example/a/pull/12#top') ||
  fail "open-page failed on a path of a shape named: $said"
says 1 'https://pages.example/a/pull/12#top'
rm "$opened"
# A path of no shape is refused, and so is one a browser would make
# another of: by a query, an escape, a part that is dots or a `\`.
refused "${shapes[@]}" https://pages.example
refused "${shapes[@]}" https://pages.example/a/notes/more
refused "${shapes[@]}" https://pages.example/a/pull/12.patch
refused "${shapes[@]}" 'https://pages.example/a/notes?raw=true'
refused "${shapes[@]}" 'https://pages.example?/a/notes'
refused "${shapes[@]}" https://pages.example/../notes
refused "${shapes[@]}" https://pages.example/./notes
refused "${shapes[@]}" https://pages.example/%2e%2e/notes
refused "${shapes[@]}" https://pages.example/a%2Fb/notes
refused "${shapes[@]}" 'https://pages.example/a\b/notes'
opens_nothing "an address of no shape named opened something"

# As an act asks: no environment, so no niri is named. The nested niri
# was started by no session, so it isn't asked.
status=0
said=$(env -i XDG_RUNTIME_DIR="$runtime" "$open" https://pages.example/act 2>&1) || status=$?
[ "$status" = 69 ] || fail "with no session's niri it ended $status, not 69: $said"
[[ $said == "no one is signed in at this machine's desktop, so nothing was opened" ]] ||
  fail "with no session's niri it said: $said"
opens_nothing "a niri no session started was asked"

# A socket named for a process a session started, here one that only
# waits, standing at the nested niri's own.
bash -c 'while :; do sleep 1; done' waits --session &
session=$!
trap 'kill "$session" 2> /dev/null || true' EXIT
ln -s "$nested" "$runtime/niri.wayland-9.$session.sock"
# One named for a process that is gone, and one that names none, are
# passed by.
ln -s "$nested" "$runtime/niri.wayland-8.4194999.sock"
ln -s "$nested" "$runtime/niri.wayland-7.none.sock"
said=$(env -i XDG_RUNTIME_DIR="$runtime" "$open" https://pages.example/act 2>&1) ||
  fail "open-page failed as an act asks: $said"
says 1 https://pages.example/act
rm "$opened"

# A session's niri that is gone leaves its socket's name: the ask fails
# and says so.
kill "$session"
wait "$session" 2> /dev/null || true
status=0
said=$(NIRI_SOCKET=$runtime/gone.sock "$open" https://pages.example/gone 2>&1) || status=$?
[ "$status" = 69 ] || fail "with its niri gone it ended $status, not 69: $said"
[[ $said == "this machine's desktop didn't answer, so nothing was opened"* ]] ||
  fail "with its niri gone it said: $said"
opens_nothing "a niri that is gone opened something"
