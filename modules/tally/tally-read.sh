# shellcheck shell=bash
# Writes the tally's table, its counters among it, where every account can read it, every
# ten seconds, since reading the firewall needs a privilege no account should hold to
# look. A reader takes the difference of two files' counts over the difference of their
# uptimes, which, unlike the wall clock, never steps; the boot clock counts a suspend too.
# A firewall reload makes the table afresh, its counts back at nothing, and the kernel
# gives each new table a handle of its own, so a reader whose table handle changed
# between two files starts again rather than taking a difference.
# Each file is written whole and then moved, so a reader never finds one half written.
out=${RUNTIME_DIRECTORY:?systemd names the runtime folder}/counters.json
while true; do
  read -r uptime _ </proc/uptime
  printf '{"at": %s, "uptime": %s, "tally": ' "$EPOCHREALTIME" "$uptime" >"$out.part"
  nft --json list table inet tally >>"$out.part"
  printf '}\n' >>"$out.part"
  mv "$out.part" "$out"
  sleep 10
done
