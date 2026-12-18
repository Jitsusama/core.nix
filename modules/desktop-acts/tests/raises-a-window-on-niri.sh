# shellcheck shell=bash
# raise-window on a real niri, nested in the build sandbox
# (tests/lib/nested-niri.sh runs this with NIRI_SOCKET at niri, whose PATH
# holds foot). Two nodes stand here, each a realm's, whose sessions
# mycelium's stand-in says (tests/sessions-said.sh), beside one that never
# answers. Asked as a terminal of the session asks, the keys come to the
# one window opened with the app id a node says the session at that address
# is in, by any address it goes by, the longer one a session with no
# hypha stands as among them, or with its viewer's where it is a hosted
# one. A session with no window, one whose window isn't open, one
# whose app id two windows share, one no node knows and a record in no
# shape each move nothing, and are told the same words, which name no
# window. Any word but one address is refused before anything is asked.
# Where no node answers nothing is looked for. Asked as an act asks, with
# no environment but the runtime folder, it asks only a niri a session
# started.
# usage: raises-a-window-on-niri.sh <raise-window> <fonts>
set -euo pipefail

raise=$1
# What foot reads its fonts from, since a build has none of its own.
fonts=$2
# Both set by tests/lib/nested-niri.sh.
runtime=${XDG_RUNTIME_DIR:?}
nested=${NIRI_SOCKET:?}

# Says what went wrong, and which window has the keys.
fail() {
  echo "FAIL: $*" >&2
  niri msg --json windows | jq -Mc '.[] | {id, app_id, is_focused}' >&2
  exit 1
}

# How many windows niri lists opened with this app id.
listed() {
  niri msg --json windows | jq --arg app "$1" '[.[] | select(.app_id == $app)] | length'
}

# Opens a window with this app id, and waits for niri to list it.
opens() {
  local before now
  before=$(listed "$1")
  # The window stays for as long as what it runs does, past the check's end.
  niri msg action spawn -- env "FONTCONFIG_FILE=$fonts" foot --app-id "$1" sleep 600
  for _ in $(seq 300); do
    now=$(listed "$1")
    if [ "$now" -gt "$before" ]; then
      return 0
    fi
    sleep 0.1
  done
  fail "no window opened as $1"
}

# The app id of the window that has the keys.
keyed() {
  niri msg --json focused-window | jq -r '.app_id'
}

# Waits for the keys to come to the window opened with this app id.
comes_forward() {
  local at
  for _ in $(seq 100); do
    at=$(keyed)
    if [ "$at" = "$1" ]; then
      return 0
    fi
    sleep 0.1
  done
  fail "the window opened as $1 didn't come to the front"
}

# Fails where the keys left the window opened with this app id within a
# second.
stays() {
  local at
  # No event says a window wasn't focused: niri moves the keys in well
  # under this, as each case that raises one shows.
  sleep 1
  at=$(keyed)
  [ "$at" = "$1" ] || fail "$2"
}

# Raises the window of the session at this address, as a terminal of the
# session asks, and waits for the one opened with this app id to have the
# keys.
raises() {
  local said
  said=$("$raise" "$1" 2>&1) || fail "raise-window $1 failed: $said"
  [ "$said" = "asked the desktop here to bring $1's window to the front" ] ||
    fail "of $1 it said: $said"
  comes_forward "$2"
}

# Fails unless this ask ends 69 saying exactly these words.
unanswered() {
  local status=0 said want=$1
  shift
  said=$("$@" 2>&1) || status=$?
  [ "$status" = 69 ] || fail "$* ended $status, not 69: $said"
  [ "$said" = "$want" ] || fail "$* said: $said"
}

# One window for each session, two that share an app id, and one of the
# account's own, which has the keys last.
for app in pi-session.41 pi-session.42 pi-hosted.s-hosted pi-spawned.1 pi-spawned.1 notes; do
  opens "$app"
done
open=$(niri msg --json windows)
own=$(jq '.[] | select(.app_id == "notes") | .id' <<< "$open")
niri msg action focus-window --id "$own"
comes_forward notes

# Two realms' nodes, a folder a node keeps beside its socket, and a socket
# no node answers at.
mkdir "$runtime/mycelium" "$runtime/mycelium/work.held"
for realm in home work gone; do
  ln -s "$nested" "$runtime/mycelium/$realm.sock"
done
cat > "$runtime/mycelium/work.sock.says" << 'EOF'
{"Ok": {"Sessions": [
  "none",
  {"address": "WORD10", "presence": "none", "window": "none"},
  {"address": "NEAR01", "machine": "here",
   "presence": {"addresses": ["NEAR01", "OLD002", "0A1B2C3D"], "session": "s-near"},
   "window": {"terminal": "kitty", "id": "4", "within": "unix:/k", "app_id": "pi-session.41"}},
  {"address": "HOST04",
   "presence": {"addresses": ["HOST04"], "session": "s-hosted", "hosted": true}},
  {"address": "NONE05", "presence": {"addresses": ["NONE05"], "session": "s-none"}},
  {"address": "SHUT06", "window": {"app_id": "pi-session.99"}},
  {"address": "TWIN07", "window": {"app_id": "pi-spawned.1"}},
  {"address": "ODD008", "presence": {"session": "s odd", "hosted": true}},
  {"address": "BARE09", "window": {"terminal": "kitty", "id": "7", "app_id": ""}}
]}}
EOF
cat > "$runtime/mycelium/home.sock.says" << 'EOF'
{"Ok": {"Sessions": [
  {"address": "FAR003", "machine": "elsewhere",
   "presence": {"addresses": ["FAR003", "4E5F6A7B"]}, "window": {"app_id": "pi-session.42"}}
]}}
EOF

# As a terminal of the session asks: a session here, one elsewhere joined
# in a window here, which the other realm's node says, the first by an
# address it went by before, the second by the eight of its session's id,
# and a hosted one by its viewer.
raises NEAR01 pi-session.41
raises FAR003 pi-session.42
raises OLD002 pi-session.41
raises 4E5F6A7B pi-session.42
raises HOST04 pi-hosted.s-hosted

# Each of these has no window to tell from the others, the last the
# longest address a node hands an act, and is told so in the same words.
longest=ABCDEFGHIJKLMNOPQRSTUVWXYZ012345
for address in NONE05 SHUT06 TWIN07 ODD008 BARE09 WORD10 ZZZZ99 "$longest"; do
  unanswered \
    "$address has no window open on the desktop here, so nothing was brought to the front" \
    "$raise" "$address"
done
stays pi-hosted.s-hosted "an ask with no window to raise moved the keys"

# Each wrong ask is refused with 64.
refused() {
  local status=0
  "$raise" "$@" > /dev/null 2>&1 || status=$?
  [ "$status" = 64 ] || fail "raise-window $* ended $status, not 64"
}
refused
refused NEAR01 FAR003
refused NEAR0
refused "${longest}6"
refused near01
refused NEAR-1
refused -- NEAR01
refused "NEAR01
FAR003"
# The marks would each run in a shell.
refused "\$(touch ran)"
refused "\`touch ran\`"
[ ! -e ran ] || fail "a mark in the word ran"
stays pi-hosted.s-hosted "a refused ask moved the keys"

# With no node answering, nothing is looked for.
mkdir aside
mv "$runtime"/mycelium/*.says aside
unanswered "no node of this machine answered, so no window was looked for" "$raise" NEAR01
stays pi-hosted.s-hosted "an ask no node answered moved the keys"
mv aside/*.says "$runtime/mycelium"

# As an act asks: no environment, so no niri is named. The nested niri
# was started by no session, so it isn't asked.
unanswered "no one is signed in at this machine's desktop, so nothing was brought to the front" \
  env -i XDG_RUNTIME_DIR="$runtime" "$raise" NEAR01
stays pi-hosted.s-hosted "a niri no session started was asked"

# A socket named for a process a session started, here one that only
# waits, standing at the nested niri's own.
bash -c 'while :; do sleep 1; done' waits --session &
session=$!
trap 'kill "$session" 2> /dev/null || true' EXIT
ln -s "$nested" "$runtime/niri.wayland-9.$session.sock"
said=$(env -i XDG_RUNTIME_DIR="$runtime" "$raise" NEAR01 2>&1) ||
  fail "raise-window failed as an act asks: $said"
comes_forward pi-session.41

# A session's niri that is gone leaves its socket's name: the ask fails
# and says so.
kill "$session"
wait "$session" 2> /dev/null || true
status=0
said=$(NIRI_SOCKET=$runtime/gone.sock "$raise" FAR003 2>&1) || status=$?
[ "$status" = 69 ] || fail "with its niri gone it ended $status, not 69: $said"
[[ $said == "this machine's desktop didn't answer, so nothing was brought to the front"* ]] ||
  fail "with its niri gone it said: $said"
stays pi-session.41 "a niri that is gone moved the keys"
