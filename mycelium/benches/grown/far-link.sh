#!/bin/sh
# The one command a key between the machines of a realm run as parts
# is held to, as a forced command of sshd: what a dial from another
# part's machine runs here. parts.rs lays it with each @NAME@ filled,
# none of them holding a quote. It takes the caller's two words, of
# letters, digits, `.` and `-` alone, and refuses anything else, and
# it answers only while the run that laid it lives.
#
#   ready AGREED   0 once this part's nodes are linked and until its
#                  hold is read, 75 before and after, 65 where the
#                  caller's realm is another than this part was asked
#   begin SECOND   keeps the second the hold begins, once
#   tern-NNNN REALM  runs that worker's way here as a link's far end
set -f
said=${SSH_ORIGINAL_COMMAND-}
case "${said}" in
*[!A-Za-z0-9.\ -]*) exit 64 ;;
*) ;;
esac
read -r one two more <<EOF
${said}
EOF
if [ -z "${two}" ] || [ -n "${more}" ]; then
  exit 64
fi
kill -0 '@PID@' 2>/dev/null || exit 69
case "${one}" in
ready)
  [ "${two}" = '@AGREED@' ] || exit 65
  [ -e '@READY@' ] || exit 75
  exit 0
  ;;
begin)
  case "${two}" in
  *[!0-9]*) exit 64 ;;
  *) ;;
  esac
  [ "${#two}" -le 12 ] || exit 64
  # Written only where nothing is: a second telling is refused, and
  # nothing is written through a link another laid in its place.
  set -C
  echo "${two}" >'@BEGIN@' || exit 73
  exit 0
  ;;
tern-[0-9][0-9][0-9][0-9]) ;;
*) exit 64 ;;
esac
[ "${two}" = '@REALM@' ] || exit 64
[ -x '@HERE@'/"${one}" ] || exit 69
exec '@HERE@'/"${one}" link "${one}" "${two}"
