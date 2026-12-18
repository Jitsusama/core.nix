# shellcheck shell=bash # subvolumes.nix runs it with bash.
# Stands in for a reader's round in the subvolumes VM test: it writes when
# it began, as the machine's uptime, in each of the two folders the test
# makes for it, and holds nothing open once it ends. It writes the file
# where it is, not through a name beside it as a receptor's record is
# written, since a copy that listed such a name and found it renamed
# away fails at the copy, and the test is of the walk after one that
# was made whole. It keeps each run's beginning in ~/ticks too, for the test to read that
# it runs.
set -euo pipefail

began=$(cut -d' ' -f1 /proc/uptime)
for folder in ticked unticked; do
  if [ -d ~/"$folder" ]; then
    echo "$began" >~/"$folder/stamp"
  fi
done
echo "$began" >>~/ticks
