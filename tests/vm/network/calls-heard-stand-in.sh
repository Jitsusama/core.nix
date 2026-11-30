# shellcheck shell=bash
# Stands in for an account's calls-heard in the shaper's VM tests, whose
# machines have no PipeWire: it says on while /run/call-is-on is there, each
# second, through a new file and a rename as the real one does, in the
# runtime folder the unit running it is given.
set -euo pipefail
folder=$1
while true; do
  if test -e /run/call-is-on; then said=on; else said=off; fi
  echo "$said" >"$folder/calls-heard.new"
  mv -f "$folder/calls-heard.new" "$folder/calls-heard"
  sleep 1
done
