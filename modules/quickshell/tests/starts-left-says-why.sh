#!/usr/bin/env bash
# Reads what the shell said running tests/starts-left-says-why.qml, given as $1, where
# seven cells he left go or stay by a road each: the journal says why a row went from For
# You for the three that went with no key of his on the row, once each, the one reached
# by a key of his elsewhere and the two whose sessions ended, and for no other: not his
# Return on a row, nor his d, nor a stay, which takes none. The
# line he typed in a cell's window keeps the sentence it has, said once. What's said
# otherwise is printed beside what's wanted, and a log that can't be read fails as that.
set -euo pipefail
said=$1

went="launcher: the row of a cell he left goes from For You, since "
reached="${went}a key of his elsewhere than the row reached its cell: given:on:waiting:started:"
ended="${went}its session has ended: given:on:waiting:started:"
wanted="${reached}TALKED
${ended}ENDED1
${ended}ENDED2
Now: read by a line he typed in its own window: \"on:waiting:started:TYPED1\""

# grep's own 1 says none matched; anything past it says the log wasn't read.
unread=0
heard=$(grep -a -o -e "${went}.*" -e "Now: read by a line he typed[^\"]*\"[^\"]*\"" -- "$said" |
  LC_ALL=C sort) || unread=$?
if [ "$unread" -gt 1 ]; then
  echo "what the launcher said can't be read: $said"
  exit 1
fi
wanted=$(LC_ALL=C sort <<<"$wanted")
if [ "$heard" != "$wanted" ]; then
  echo "the journal says otherwise of the rows of cells he left that went:"
  echo "$heard"
  echo "wanted, in any order:"
  echo "$wanted"
  exit 1
fi
