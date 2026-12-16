#!/bin/sh
# The one command a key between the machines of a realm run as parts
# is held to, as a forced command of sshd: what a dial from another
# part's machine runs here. parts.rs lays it with each @NAME@ filled,
# none of them holding a quote. It takes the caller's two words and
# refuses anything else, and it answers only while the run that laid
# it lives.
#
#   ready AGREED   0 once this part's nodes are linked and until its
#                  hold is read, 75 before and after, 65 where the
#                  caller's realm is another than this part was asked
#   begin SECOND   keeps the second the hold begins, once
#   tern-NNNN REALM  runs that worker's way here as a link's far end
set -f
# shellcheck disable=SC2086 # split into the caller's words, globbing off
set -- ${SSH_ORIGINAL_COMMAND-}
[ "$#" -eq 2 ] || exit 64
kill -0 '@PID@' 2>/dev/null || exit 69
case "$1" in
ready)
  [ "$2" = '@AGREED@' ] || exit 65
  [ -e '@READY@' ] || exit 75
  exit 0
  ;;
begin)
  case "$2" in
  '' | *[!0-9]*) exit 64 ;;
  *) ;;
  esac
  [ "${#2}" -le 12 ] || exit 64
  # Written only where nothing is: a second telling is refused, and
  # nothing is written through a link another laid in its place.
  set -C
  echo "$2" >'@BEGIN@' || exit 73
  exit 0
  ;;
tern-[0-9][0-9][0-9][0-9]) ;;
*) exit 64 ;;
esac
[ "$2" = '@REALM@' ] || exit 64
[ -x '@HERE@'/"$1" ] || exit 69
exec '@HERE@'/"$1" link "$1" "$2"
