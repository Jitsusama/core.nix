# shellcheck shell=bash
# Holds that pi as a session runs it has the harness's extensions, as the
# harness's build built them, register what their source registers, by
# the harness's own script (../harness-whole/built-registers-as-source.sh)
# on a copy of what the build made ahead, where neither load may turn a
# file again. The harness's build holds this of plain pi alone, whose
# loader runs each extension's modules apart; a session's runs a keyed
# package's modules once for all of its extensions, in its own order and
# over its own cache.
# That the two loads go the keyed way is held first, by what decides it
# and not by watching it: this pi's loader reads a manifest's
# `pi.sessionStateKeyed`, and the harness's manifest says it, as built
# and as its source has it. Without either, the loads would be plain
# pi's again and say nothing the harness's own build doesn't.
# Takes jq, the folder of the pi a session runs, the harness built whole,
# the manifest its source has, the node to load on, and the harness's
# registered.mjs and built-registers-as-source.sh.
set -euo pipefail
jq=$1
pi=$2
harness=$3
manifest=$4
node=$5
registered=$6
holds=$7

loader=$pi/dist/core/extensions/loader.js
if ! grep -q 'sessionStateKeyed === true' "$loader"; then
  echo "$loader no longer reads a manifest's pi.sessionStateKeyed, so this pi loads the" \
    "harness as plain pi does" >&2
  exit 1
fi
for each in "$harness/package.json" "$manifest"; do
  keyed=$("$jq" '.pi.sessionStateKeyed' "$each")
  if [ "$keyed" != true ]; then
    echo "$each doesn't say pi.sessionStateKeyed, so this pi loads its extensions as" \
      "plain pi does" >&2
    exit 1
  fi
done
mkdir -p starts/home starts/tmp
cp -rT --no-preserve=mode "$harness/.jiti" starts/tmp/jiti
"$BASH" "$holds" "$node" "$registered" "$pi" "$harness" "$manifest" "$PWD/starts"
