# shellcheck shell=bash # subvolumes.nix runs it with bash.
# Stands in for a reader's round in the subvolumes VM test: it writes when
# it began, as the machine's uptime, in each of the two folders the test
# makes for it, through a name beside the file as a receptor's record is
# written, and holds nothing open once it ends. It keeps each run's
# beginning in ~/ticks too, for the test to read which runs came while a
# move ran.
set -euo pipefail

began=$(cut -d' ' -f1 /proc/uptime)
for folder in ticked unticked; do
  if [ -d ~/"$folder" ]; then
    echo "$began" >~/"$folder/.stamp.$$"
    mv ~/"$folder/.stamp.$$" ~/"$folder/stamp"
  fi
done
echo "$began" >>~/ticks
