# shellcheck shell=bash
# Stands in for a provider's program on kestrel, the machine that makes
# skiff and tern (default.nix, beside this): a node makes a machine only
# by such a program, books it in its own name by what the program says
# it made, and dials it only through the program, which is what tells
# the far end its maker is speaking. Asked as mycelium asks one,
#
#   PROGRAM offers
#   PROGRAM make SHAPE --lasting SECONDS
#   PROGRAM link --realm REALM PLACE
#   PROGRAM bulk --realm REALM PLACE
#
# it offers the two machines the test boots, a shape each, at no cost;
# makes one by saying the machine of that name, which runs already, as
# no cloud is here to boot one; and carries the link, or a bulk stream,
# over its own input and output to the mycelium account of the machine
# named PLACE, over SSH with the key that machine's metadata names as
# its link's, as a provider's program does in the end. It checks no host
# key: a provider reads the machine's from the cloud. Asked anything
# else, a release among them, it refuses: the machines it made stand
# for as long as the test runs.
#
# Given by default.nix: ssh and date, the programs; key, the link's
# private half; and offers, the file of what it offers, a line a shape.
set -euo pipefail
case "${1-} ${2-}" in
"offers ")
  exec cat "${offers:?}"
  ;;
"make skiff" | "make tern")
  [[ $# == 4 && $3 == --lasting && $4 =~ ^[0-9]+$ ]] || {
    echo "stand-in-provider: make takes SHAPE --lasting SECONDS" >&2
    exit 64
  }
  ends=$("${date:?}" -u -d "+$4 seconds" +%FT%TZ)
  printf '{"place": "%s", "machine": "%s", "until": "%s"}\n' "$2" "$2" "${ends}"
  ;;
"link --realm" | "bulk --realm")
  [[ $# == 4 ]] || {
    echo "stand-in-provider: $1 takes --realm REALM PLACE" >&2
    exit 64
  }
  exec "${ssh:?}" -F /dev/null -T -i "${key:?}" -o IdentitiesOnly=yes -o BatchMode=yes \
    -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR \
    -o ConnectTimeout=20 "mycelium@$4" mycelium "$1" --realm "$3"
  ;;
*)
  echo "stand-in-provider: it offers, makes and links a machine alone, so it does no ${1-}" >&2
  exit 69
  ;;
esac
