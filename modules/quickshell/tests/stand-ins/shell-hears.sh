#!/bin/sh
# Stands in for the shell's qs where join-ends.sh tells the shell how a
# join ended, and for the systemd-cat it says an unheard one to the
# journal by (modules/quickshell/tests/join-ends-doors.sh): says the name
# it was run by and what it was asked, one line, into the file
# JOIN_ENDS_ASKED names, and fails while a file of that name and .unheard
# is there, as qs does with no shell to hear it, or once where one of
# that name and .once is, which it takes away, as a shell starting again
# is there the second time. Where one of that name and .unknown is, it
# takes that away and answers `unknown`, as a shell not yet told the
# node's sessions does, and answers so each time while one of that name
# and .unknowing is; where one of that name and .stalled is, it ends
# 124, as `timeout` does over a qs it cut off; and else, as qs, it
# answers `heard`, as the shell's handler does.
asked=${JOIN_ENDS_ASKED:?names no file to say it into}
echo "${0##*/} $*" >> "$asked"
if [ -f "$asked.once" ]; then
  rm -f "$asked.once"
  exit 1
fi
if [ "${0##*/}" = qs ] && { [ -f "$asked.unknown" ] || [ -f "$asked.unknowing" ]; }; then
  rm -f "$asked.unknown"
  echo unknown
  exit 0
fi
[ ! -f "$asked.stalled" ] || exit 124
[ ! -f "$asked.unheard" ] || exit 1
[ "${0##*/}" != qs ] || echo heard
