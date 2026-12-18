# shellcheck shell=bash
# What a node's act runs to bring a session's window to the front of the
# desktop its account is signed in at (README.md says why): it asks each
# node of this machine, one a realm, which window the session at the one
# address it is given is in, as the shell does. Its act's node hands it
# that address, its asker's own, and takes none from whoever asks, and asks the session's
# niri, the one desktop-session names, to give that window the keys. A
# node says a window by the app id it was opened with, which whoever
# opened it told the node, and for a hosted session it is its viewer's;
# never by a title, which any program sets and two sessions share. niri's
# list of windows is read here only to find the one opened with that app
# id, and nothing of it is said: a session with no window it can tell from
# the others is told only that it has none. No window is opened.
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
raise-window  bring a session's window to the front here

  What a node's act runs: the session's niri gives the
  keys to the window this machine's node says the
  session at the address is in. It opens no window, and
  says the desktop was asked, not that the window came.

EXAMPLES
  raise-window A1B2C3

EXIT
  0   the desktop was asked to bring it to the front
  64  not one address of capitals and digits
  69  no one is signed in at this machine's desktop,
      or the session has no window open on it
EOF
  exit 0
  ;;
*) ;;
esac

# Says how it is asked and ends as a wrong ask does.
wrong() {
  printf '%s\n' "raise-window takes one session's address, of capitals and digits" \
    "  try  raise-window --help" >&2
  exit 64
}

[ "$#" -eq 1 ] || wrong
# An address as a node hands one to an act: a hypha's six, the eight a
# session with no hypha stands as, thirty-two at the most.
case "$1" in
*[!0-9A-Z]*) wrong ;;
*) ;;
esac
if [ "${#1}" -lt 6 ] || [ "${#1}" -gt 32 ]; then
  wrong
fi
address=$1

if ! socket=$(desktop-session 2> /dev/null); then
  echo "no one is signed in at this machine's desktop, so nothing was brought to the front" >&2
  exit 69
fi

# The app id of the window a node's answer says the session is in, a line
# for each record of it: the one told with its window, else its viewer's
# where its host holds it and its id is a plain word, as the shell names
# one (modules/quickshell/Viewers.js). An answer that lists no sessions
# is no answer. jq reads the address from its environment, as ASKED.
window='
  (.Ok.Sessions | if type == "array" then .[] else error("no sessions said") end)
  | objects
  | select(any(.address, (.presence | objects | .addresses | arrays | .[]); . == env.ASKED))
  | (.window | objects | .app_id | strings | select(. != ""))
    // (.presence | objects | select(.hosted != null and .hosted != false) | .session | strings
      | select(test("^[A-Za-z0-9][A-Za-z0-9-]*\\z")) | "pi-hosted." + .)
'

# Each realm's node serves a socket named for its realm in the account's
# runtime folder, beside niri's. An act hands its command no realm, and a
# session elsewhere is joined here through the node of its own, so each
# is asked, and one that doesn't answer in time is passed by.
answered=
apps=
for node in "${socket%/*}"/mycelium/*.sock; do
  [ -S "$node" ] || continue
  realm=${node##*/}
  realm=${realm%.sock}
  case "$realm" in
  [a-z0-9]*) ;;
  *) continue ;;
  esac
  said=$(timeout 5 mycelium --realm "$realm" --socket "$node" sessions -o json 2> /dev/null) ||
    continue
  named=$(ASKED=$address jq -r "$window" <<< "$said" 2> /dev/null) || continue
  answered=yes
  apps+=$named$'\n'
done
if [ -z "$answered" ]; then
  echo "no node of this machine answered, so no window was looked for" >&2
  exit 69
fi

if ! listed=$(NIRI_SOCKET=$socket niri msg --json windows 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was brought to the front" \
    "  $listed" >&2
  exit 69
fi
# The windows opened with an app id said: one is the session's. Several
# can't be told apart, as old spawns share small numbers, so none is
# raised rather than the wrong one. jq reads the app ids from its
# environment, a line each, as SAID.
found=$(SAID=$apps jq -r '
  .[] | objects
  | select(.app_id | strings | IN(env.SAID | split("\n") | .[] | select(. != ""))) | .id
' <<< "$listed" 2> /dev/null) || found=
case "$found" in
'' | *[!0-9]*)
  echo "$address has no window open on the desktop here, so nothing was brought to the front" >&2
  exit 69
  ;;
*) ;;
esac

if ! said=$(NIRI_SOCKET=$socket niri msg action focus-window --id "$found" 2>&1); then
  printf '%s\n' "this machine's desktop didn't answer, so nothing was brought to the front" \
    "  $said" >&2
  exit 69
fi
printf "asked the desktop here to bring %s's window to the front\n" "$address"
