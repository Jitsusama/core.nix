# shellcheck shell=bash
# Writes the tally's counters where every account can read them, every ten seconds,
# since reading the firewall needs a privilege no account should hold to look. A reader
# takes the difference of two files' counts over the difference of their times.
# Each file is written whole and then moved, so a reader never finds one half written.
out=${RUNTIME_DIRECTORY:?systemd names the runtime folder}/counters.json
while true; do
  printf '{"at": %s, "tally": ' "$EPOCHREALTIME" >"$out.part"
  nft --json list counters table inet tally >>"$out.part"
  printf '}\n' >>"$out.part"
  mv "$out.part" "$out"
  sleep 10
done
