#!/usr/bin/env bash
# What named-acts.nix's act that says it only reads runs, with the
# shell's own words alone, since an act is handed no path: it tries to
# leave a file in the account's home, saying so only where it could,
# then one in /tmp, saying so where it could, and names each network
# the kernel shows it, one a line.
if : 2> /dev/null > /home/someone/written; then
  echo "wrote in its home"
fi
if : 2> /dev/null > /tmp/written; then
  echo "wrote in /tmp"
fi
while read -r name _; do
  case ${name} in
    *:) echo "sees ${name%:}" ;;
    *) ;;
  esac
done < /proc/net/dev
