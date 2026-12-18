# shellcheck shell=bash
# Holds that pi as a session runs it has the harness's extensions, as the
# harness's build built them, register what their source registers, by
# the harness's own script (../harness-whole/built-registers-as-source.sh)
# on a copy of what the build made ahead, where neither load may turn a
# file again. The harness's build holds this of plain pi alone, whose
# loader runs each extension's modules apart; a session's runs a keyed
# package's modules once for all of its extensions, in its own order and
# over its own cache.
# That the two loads go the keyed way is held first. The harness's
# manifest says `pi.sessionStateKeyed`, as built and as its source has
# it. And registered.mjs, the way both loads are made, is watched going
# the keyed way for a package that says so: a small one whose two
# extensions share a module that counts its runs has it run once, as
# TypeScript and as the JavaScript a built harness is, and a copy that
# doesn't say so has it run twice, or the count tells nothing. Without
# these the loads could be plain pi's again and say nothing the
# harness's own build doesn't.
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

mkdir -p starts/home starts/tmp

# probes NAME ENDING KEYED: a package in a folder of that name whose two
# extensions, files of that ending, each register a command named for
# how often the module they share had run by then; KEYED is what its
# manifest says of pi.sessionStateKeyed.
probes() {
  local each
  mkdir -p "$1/lib" "$1/extensions/a" "$1/extensions/b"
  printf '{"name": "%s", "pi": {"extensions": ["./extensions"], "sessionStateKeyed": %s}}\n' \
    "$1" "$3" >"$1/package.json"
  printf '%s\n' 'const runs = (globalThis.keyedProbeRuns ??= []);' 'runs.push(1);' \
    'export const ran = () => runs.length;' >"$1/lib/count.$2"
  for each in a b; do
    printf '%s\n' "import { ran } from \"../../lib/count.$2\";" \
      'export default function probe(pi) {' \
      "  pi.registerCommand(\`$each-ran-\${ran()}\`, { description: \"\", handler() {} });" \
      '}' >"$1/extensions/$each/index.$2"
  done
}
# ran NAME: how often the shared module of the package in that folder
# had run when its second extension registered, under registered.mjs.
ran() {
  HOME=$PWD/starts/home TMPDIR=$PWD/starts/tmp timeout -k 10 300 \
    "$node" "$registered" "$pi" "$PWD/$1" >"$1.json" 2>"$1.errors" || true
  sed -n 's/.*"b-ran-\([0-9]*\)".*/\1/p' "$1.json"
}
probes keyed-typescript ts true
probes keyed-javascript js true
probes unkeyed ts false
unkeyed=$(ran unkeyed)
if [ "$unkeyed" != 2 ]; then
  echo "a package that doesn't say pi.sessionStateKeyed had the module its two extensions" \
    "share run «$unkeyed» times and not twice, so nothing here can tell the keyed way" \
    "from plain pi's; its load said:" >&2
  tail -n 20 unkeyed.errors >&2
  exit 1
fi
for each in keyed-typescript keyed-javascript; do
  keyed=$(ran "$each")
  if [ "$keyed" != 1 ]; then
    echo "the package $each, which says pi.sessionStateKeyed, had the module its two" \
      "extensions share run «$keyed» times and not once, so this pi loads a keyed" \
      "package as plain pi does; its load said:" >&2
    tail -n 20 "$each.errors" >&2
    exit 1
  fi
done
for each in "$harness/package.json" "$manifest"; do
  keyed=$("$jq" '.pi.sessionStateKeyed' "$each")
  if [ "$keyed" != true ]; then
    echo "$each doesn't say pi.sessionStateKeyed, so this pi loads its extensions as" \
      "plain pi does" >&2
    exit 1
  fi
done
cp -rT --no-preserve=mode "$harness/.jiti" starts/tmp/jiti
"$BASH" "$holds" "$node" "$registered" "$pi" "$harness" "$manifest" "$PWD/starts"
