#!/usr/bin/env bash
# The check core-is-read-by-its-outputs.nix builds: the rule must fail a
# planted repository that takes core as `core` and as `base`, naming just
# the file reading inside it past what it waits with, by each of the ways a
# line of Nix follows an input with a path, one of them laid over two
# lines, the file holding fewer such lines than it waits with and the file
# waiting with none. It must pass over a file holding what it waits with, a
# comment's line and a comment after a line's code, a line reading core's
# outputs, a name an input's only ends, each way such a name could be
# followed, a set's name that is an input's, a shell's own words in an
# indented string and a file that isn't Nix. Given the list it asks for it
# must pass the same tree, counting its lines, and given no name for core
# it must refuse in its own words. Only then does it judge the
# repository's own tree, so a rule that passes everything can't pass.
# usage: core-is-read-by-its-outputs.sh <python> <rule> <tree> <settings>
set -euo pipefail
python=$1 rule=$2 src=$3 settings=$4

scratch=$(mktemp -d)
trap 'rm -rf "${scratch}"' EXIT
planted=${scratch}/tree
mkdir -p "${planted}/modules/a" "${planted}/machines"
# Each file of the planted tree is written as it stands, nothing in it
# expanded.
cat >"${planted}/modules/a/home.nix" <<'EOF_HOME'
{ core, base, inputs, score }:
{
  a = import "${core}/modules/calls/package.nix";
  b = core + "/tests/lib/vm.nix";
  c = builtins.readFile "${ inputs.base }/flake.lock";
  d = core.outPath;
  # e = "${core}/modules/gone.nix";
  f = core.lib.clippy;
  g = "${score}/modules/calls";
  h = "${core.packages.x86_64-linux.guide}/bin/guide";
  i = score + "/modules/calls";
  j = score.outPath;
  k = inputs.core
    + "/modules/k.nix";
  l = "${toString core}/modules/l.nix";
  m = "${core.sourceInfo}" + "/modules/m.nix";
  n = "${pkgs.core}/bin/core";
  o = "${builtins.toString core}/modules/o.nix";
  p = (core) + "/modules/p.nix";
  q = core + ''/modules/q.nix'';
  r = core.lib.guide; # It was "${core}/modules/guide/package.nix".
  s = ''
    cat ''${core}/modules/s.nix
  '';
}
EOF_HOME
cat >"${planted}/modules/a/held.nix" <<'EOF_HELD'
{ core }:
"${core}/modules/b.nix"
EOF_HELD
cp "${planted}/modules/a/held.nix" "${planted}/machines/fewer.nix"
printf '%s\n' '{ core }:' 'core.homeModules.git' >"${planted}/machines/none.nix"
cat >"${planted}/machines/reads.sh" <<'EOF_READS'
cat ${core}/modules/b.nix
EOF_READS

# The settings a planted tree is judged by, with the waiting list given.
given() {
  printf '%s' '{"inputs": ["core", "base"], "waiting": ' "$1}" >"${scratch}/settings.json"
}

cat >"${scratch}/expected" <<'EOF_EXPECTED'
machines/fewer.nix waits with 3 lines reading inside core.nix but holds 1: lower its count on the waiting list to that.
modules/a/home.nix reads inside core.nix by a path on 10 lines (3, 4, 5, 6, 13, 15, 16, 18, 19, 20), 9 more than it waits with: a repository built on core reads it by its outputs, so ask core for an output giving what the line reads, as a need to whoever holds that module there, and read that.
machines/none.nix waits with 2 lines reading inside core.nix but holds none: take it off the waiting list.
EOF_EXPECTED
given '{"modules/a/home.nix": 1, "modules/a/held.nix": 1, "machines/fewer.nix": 3,
  "machines/none.nix": 2}'
if "${python}" "${rule}" "${planted}" "${scratch}/settings.json" \
  >/dev/null 2>"${scratch}/said"; then
  echo "the rule passed a planted tree reading inside core past what it waits with" >&2
  exit 1
fi
if ! diff "${scratch}/expected" "${scratch}/said"; then
  echo "the rule failed the planted tree in other words than it should, as above" >&2
  exit 1
fi

given '{"modules/a/home.nix": 10, "modules/a/held.nix": 1, "machines/fewer.nix": 1}'
if ! counted=$("${python}" "${rule}" "${planted}" "${scratch}/settings.json" 2>&1) \
  || [[ ${counted} != "12 lines of Nix read inside core.nix by a path." ]]; then
  echo "the rule didn't pass the planted tree given the list it asked for; it said:" >&2
  printf '%s\n' "${counted}" >&2
  exit 1
fi

# With no name for core no line could be told from any other path.
printf '%s' '{"inputs": [], "waiting": {}}' >"${scratch}/settings.json"
printf '%s\n' "no name is given for core, so no line could read inside it: name its input." \
  >"${scratch}/expected"
if "${python}" "${rule}" "${planted}" "${scratch}/settings.json" \
  >/dev/null 2>"${scratch}/said" || ! diff "${scratch}/expected" "${scratch}/said"; then
  echo "the rule judged a planted tree given no name for core, or refused it otherwise" >&2
  exit 1
fi

"${python}" "${rule}" "${src}" "${settings}"
