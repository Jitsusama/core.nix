#!/usr/bin/env bash
# The check every-module-says-whose-it-is.nix builds: the rule must fail a
# planted machine repository, whose owner is called Acme and whose things
# are Acme's and the Forge, naming just the folder that isn't there, the
# point that is none, the module waiting that's gone, the one waiting to say
# that says, and each that names nothing of Acme's and doesn't wait: one
# whose opening is a comment, one naming Acme only below its first line of
# code, one naming it only in its note's second paragraph and one with no
# opening to read. It must pass over a module that says in its comment, in
# its note's front matter or in a block comment, one waiting to say, one
# waiting as held whatever it names, a file among the modules and a folder
# that is no module. Given the list it asks for it must pass the same tree,
# counting it. Only then does it judge the repository's own tree, so a rule
# that passes everything can't pass.
# usage: every-module-says-whose-it-is.sh <python> <rule> <tree> <settings>
set -euo pipefail
python=$1 rule=$2 src=$3 settings=$4

scratch=$(mktemp -d)
trap 'rm -rf "${scratch}"' EXIT
planted=${scratch}/tree
modules=${planted}/modules
mkdir -p "${modules}"/{bare,below,held,note,said,says,silent,skill,waits} \
  "${planted}/extensions/tool" "${planted}/machines/laptop"
printf '%s\n' "# Acme's build cache, on every shell's path." '{ }' >"${modules}/says/home.nix"
printf '%s\n' '# A prompt for every shell.' '{ }' >"${modules}/silent/home.nix"
printf '%s\n' '# Colours for ls.' '{ }' >"${modules}/waits/home.nix"
printf '%s\n' '#!/bin/sh' '' '# The token the Forge asks for.' >"${modules}/said/package.nix"
printf '%s\n' '# held' '' 'Backs up what Acme keeps.' >"${modules}/held/README.md"
printf '%s\n' '{ }:' "# Acme's proxy, below the code." '{ }' >"${modules}/below/home.nix"
printf '%s\n' '{ }' >"${modules}/bare/checks.nix"
printf '%s\n' '---' 'name: skill' 'description: How Acme deploys.' '---' '# Deploys' \
  >"${modules}/skill/SKILL.md"
printf '%s\n' '# note' '' 'Keeps a clock.' '' "Acme's clock, in truth." >"${modules}/note/README.md"
printf '%s\n' 'Modules, each a folder.' >"${modules}/README.md"
printf '%s\n' '/**' ' * Tells pi how the Forge' ' * reviews a change.' ' */' 'export {};' \
  >"${planted}/extensions/tool/index.ts"
printf '%s\n' '# A laptop.' '{ }' >"${planted}/machines/laptop/home.nix"

# The settings a planted tree is judged by, with the folders of modules
# and the waiting list given.
given() {
  printf '%s' "{\"under\": $1, " \
    '"names": ["Acme", "\\bForge\\b"], "whose": "Acme", "openings": ' \
    '["home.nix", "package.nix", "index.ts", "README.md", "SKILL.md"], ' \
    "\"waiting\": $2}" >"${scratch}/settings.json"
}

way="a module any machine could use belongs in core.nix, so put it there, asking whoever "
way+="holds its like there as a need; one that holds something of Acme's says what, in the "
way+="comment its file opens with."
cat >"${scratch}/expected" <<EOF
nowhere is named as a folder of modules, but isn't one.
modules/waits waits on moved, which is no point: a module waits on holds or says.
modules/gone waits but is gone: take it off the waiting list.
modules/bare names nothing of Acme's in its opening (none of home.nix, package.nix, index.ts, README.md, SKILL.md, which it lacks): ${way}
modules/below names nothing of Acme's in its opening (home.nix): ${way}
modules/note names nothing of Acme's in its opening (README.md): ${way}
modules/said waits to say whose it is, but its opening names something of Acme's: take says off its entry on the waiting list.
modules/silent names nothing of Acme's in its opening (home.nix): ${way}
EOF
given '["modules", "extensions", "nowhere"]' '{"modules/gone": ["says"],
  "modules/held": ["holds"], "modules/said": ["says"], "modules/waits": ["says", "moved"]}'
if "${python}" "${rule}" "${planted}" "${scratch}/settings.json" \
  >/dev/null 2>"${scratch}/said"; then
  echo "the rule passed a planted tree holding modules that name nothing of their owner's" >&2
  exit 1
fi
if ! diff "${scratch}/expected" "${scratch}/said"; then
  echo "the rule failed the planted tree in other words than it should, as above" >&2
  exit 1
fi

given '["modules", "extensions"]' '{"modules/bare": ["says"], "modules/below": ["says"],
  "modules/held": ["holds"], "modules/note": ["says"], "modules/silent": ["says"],
  "modules/waits": ["says"]}'
if ! counted=$("${python}" "${rule}" "${planted}" "${scratch}/settings.json" 2>&1) \
  || [[ ${counted} != "6 of 10 modules wait, 5 of them naming nothing of Acme's." ]]; then
  echo "the rule didn't pass the planted tree given the list it asked for; it said:" >&2
  printf '%s\n' "${counted}" >&2
  exit 1
fi

"${python}" "${rule}" "${src}" "${settings}"
