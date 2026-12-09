#!/bin/sh
# Stands in for the shell's qs where join-ends.sh tells the shell how a
# join ended (modules/quickshell/tests/join-ends-doors.sh): says what it
# was asked, one line, into the file JOIN_ENDS_ASKED names, and fails
# while a file of that name and .unheard is there, as qs does with no
# shell to hear it.
asked=${JOIN_ENDS_ASKED:?names no file to say it into}
echo "qs $*" >> "$asked"
[ ! -f "$asked.unheard" ]
