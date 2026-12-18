# shellcheck shell=bash
# mycelium's stand-in for raises-a-window-on-niri.sh: asked a realm's
# sessions at its node's socket, as raise-window asks them, it prints what
# the file beside that socket holds (`SOCKET.says`) as the node's answer.
# Asked anything else it says what it was asked, and at a socket with no
# such file it fails as mycelium does where no node answers.
if [ "$#" -ne 7 ] || [ "$1 $3 $5 $6 $7" != "--realm --socket sessions -o json" ]; then
  echo "mycelium's stand-in was asked: $*" >&2
  exit 64
fi
named=${4##*/}
if [ "$2" != "${named%.sock}" ]; then
  echo "mycelium's stand-in was asked of the realm $2 at $4" >&2
  exit 64
fi
if [ ! -r "$4.says" ]; then
  echo "mycelium: no node answers at $4" >&2
  exit 1
fi
printf '%s\n' "$(< "$4.says")"
