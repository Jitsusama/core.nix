#!/usr/bin/env bash
# The check every-module-says-whose-it-is.nix builds: the rule must fail a
# planted machine repository, whose owner is called Acme and whose things
# are Acme's and the Forge, naming just the folder that isn't there, the
# point that is none, the module waiting that's gone, the one waiting to say
# that says, and each that names nothing of Acme's and doesn't wait to say:
# one whose opening is a comment, one naming Acme only below its first line
# of code, one naming it only in its shebang, one naming it only in its
# note's second paragraph or below front matter that never closes, one
# waiting only as held and one with no opening to read, naming each opening
# it read. Given no name for Acme's things, one matching no words or one
# that is no regular expression, it must refuse in its own words. It must
# pass over a module that says in its comment, in its note's front matter
# or in a block comment, one waiting to say, one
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
mkdir -p "${modules}"/{bare,below,held,lent,note,open,said,says,shebang,silent,skill,waits} \
  "${planted}/extensions/tool" "${planted}/machines/laptop"
printf '%s\n' "# Acme's build cache, on every shell's path." '{ }' >"${modules}/says/home.nix"
printf '%s\n' '# A prompt for every shell.' '{ }' >"${modules}/silent/home.nix"
printf '%s\n' '# Colours for ls.' '{ }' >"${modules}/waits/home.nix"
printf '%s\n' '#!/bin/sh' '' '# The token the Forge asks for.' >"${modules}/said/package.nix"
printf '%s\n' '# held' '' 'Backs up what Acme keeps.' >"${modules}/held/README.md"
printf '%s\n' '{ }:' "# Acme's proxy, below the code." '{ }' >"${modules}/below/home.nix"
printf '%s\n' '{ }' >"${modules}/bare/checks.nix"
printf '%s\n' '# Lends a builder.' '{ }' >"${modules}/lent/home.nix"
printf '%s\n' '#!/opt/Acme/bin/sh' '# Trims a log.' >"${modules}/shebang/package.nix"
printf '%s\n' '---' 'name: open' '# Open' '' 'Sorts mail.' '' "Acme's mail." \
  >"${modules}/open/SKILL.md"
printf '%s\n' '---' 'name: skill' 'description: How Acme deploys.' '---' '# Deploys' \
  >"${modules}/skill/SKILL.md"
printf '%s\n' '# note' '' 'Keeps a clock.' '' "Acme's clock, in truth." >"${modules}/note/README.md"
printf '%s\n' 'Modules, each a folder.' >"${modules}/README.md"
# A module is read by each of its openings: one that says passes whatever
# another holds, read before it or after, and one that fails names them all.
printf '%s\n' '# Lays a skill.' '{ }' >"${modules}/skill/home.nix"
printf '%s\n' '# says' '' 'A cache.' >"${modules}/says/README.md"
printf '%s\n' '# silent' '' 'A prompt.' >"${modules}/silent/README.md"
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
modules/lent names nothing of Acme's in its opening (home.nix): ${way}
modules/note names nothing of Acme's in its opening (README.md): ${way}
modules/open names nothing of Acme's in its opening (SKILL.md): ${way}
modules/said waits to say whose it is, but its opening names something of Acme's: take says off its entry on the waiting list.
modules/shebang names nothing of Acme's in its opening (package.nix): ${way}
modules/silent names nothing of Acme's in its opening (home.nix, README.md): ${way}
EOF
given '["modules", "extensions", "nowhere"]' '{"modules/gone": ["says"],
  "modules/held": ["holds"], "modules/lent": ["holds"], "modules/said": ["says"],
  "modules/waits": ["says", "moved"]}'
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
  "modules/held": ["holds"], "modules/lent": ["holds", "says"], "modules/note": ["says"],
  "modules/open": ["says"], "modules/shebang": ["says"], "modules/silent": ["says"],
  "modules/waits": ["says"]}'
if ! counted=$("${python}" "${rule}" "${planted}" "${scratch}/settings.json" 2>&1) \
  || [[ ${counted} != "9 of 13 modules wait, 8 of them naming nothing of Acme's." ]]; then
  echo "the rule didn't pass the planted tree given the list it asked for; it said:" >&2
  printf '%s\n' "${counted}" >&2
  exit 1
fi

# With no name for Acme's things, or one matching no words, every opening
# would say whose it is: the one module judged here has an opening, so the
# rule would pass it, and must refuse in its own words instead.
printf '%s' "the names given for Acme's things match an opening that says nothing, so " \
  'every module would pass: give at least one, and none that matches no words.' \
  >"${scratch}/expected"
echo >>"${scratch}/expected"
for names in '[]' '["Acme", ""]'; do
  printf '%s' "{\"under\": [\"extensions\"], \"names\": ${names}, \"whose\": \"Acme\", " \
    '"openings": ["index.ts"], "waiting": {}}' >"${scratch}/settings.json"
  if "${python}" "${rule}" "${planted}" "${scratch}/settings.json" \
    >/dev/null 2>"${scratch}/said" || ! diff "${scratch}/expected" "${scratch}/said"; then
    echo "the rule judged a planted tree given the names ${names}, or refused otherwise" >&2
    exit 1
  fi
done

# A name that is no regular expression is named, where a traceback named none.
printf '%s' '{"under": ["extensions"], "names": ["Acme", "[Forge"], "whose": "Acme", ' \
  '"openings": ["index.ts"], "waiting": {}}' >"${scratch}/settings.json"
if "${python}" "${rule}" "${planted}" "${scratch}/settings.json" \
  >/dev/null 2>"${scratch}/said" \
  || ! grep -q "^the name \[Forge given for Acme's things is no regular expression" \
    "${scratch}/said"; then
  echo "the rule didn't name the name it couldn't read; it said:" >&2
  cat "${scratch}/said" >&2
  exit 1
fi

"${python}" "${rule}" "${src}" "${settings}"
