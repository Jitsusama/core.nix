# shellcheck shell=bash
# Stands in for a provider's program on kestrel, the machine skiff and
# tern take for their maker (default.nix, beside this): a node dials a
# machine it made only through such a program, and a dial through one is what
# tells the far end its maker is speaking. Asked as mycelium asks one,
#
#   PROGRAM link --realm REALM PLACE
#   PROGRAM bulk --realm REALM PLACE
#
# it carries the link, or a bulk stream, over its own input and output
# to the mycelium account of the machine named PLACE, over SSH with the
# key that machine's metadata names as its link's, as a provider's
# program does in the end. It checks no host key: a provider reads the
# machine's from the cloud, and no cloud is here. Asked anything else,
# a release among them, it refuses, since it made nothing to let go.
#
# Given by default.nix: ssh, the program, and key, the link's private
# half.
set -euo pipefail
case "${1-} ${2-}" in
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
  echo "stand-in-provider: it carries a link or a bulk stream alone, so it does no ${1-}" >&2
  exit 69
  ;;
esac
