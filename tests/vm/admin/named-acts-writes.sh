#!/usr/bin/env bash
# What named-acts.nix's act that writes one folder runs, with the
# shell's own words alone, since an act is handed no path: it says
# each thing it was told, by the path it was told it at and the one
# line there, tries to change the first, says the line it was fed,
# adds a line to its record in the folder it writes and writes a file
# in the account's home beside that folder, saying each only where it
# could.
for told in "${WHAT_HOME_HIDES:-}" "${WHAT_IT_WAS_FED:-}"; do
  if { read -r word < "${told}"; } 2> /dev/null; then
    echo "told ${told} ${word}"
  fi
done
if { echo "more" >> "${WHAT_HOME_HIDES:-}"; } 2> /dev/null; then
  echo "changed what it was told"
fi
read -r fed
echo "fed ${fed}"
if { echo "a line" >> /home/someone/kept/records/said; } 2> /dev/null; then
  echo "wrote its record"
fi
if { echo "a line" > /home/someone/beside; } 2> /dev/null; then
  echo "wrote beside it"
fi
