#!/bin/sh
# Stands in for the shell's qs where join-ends.sh tells the shell how a
# join ended, and for the systemd-cat it says an unheard one to the
# journal by (modules/quickshell/tests/join-ends-doors.sh): says the name
# it was run by and what it was asked, one line, into the file
# JOIN_ENDS_ASKED names, and fails while a file of that name and .unheard
# is there, as qs does with no shell to hear it, or once where one of
# that name and .once is, which it takes away, as a shell starting again
# is there the second time.
asked=${JOIN_ENDS_ASKED:?names no file to say it into}
echo "${0##*/} $*" >> "$asked"
if [ -f "$asked.once" ]; then
  rm -f "$asked.once"
  exit 1
fi
[ ! -f "$asked.unheard" ]
