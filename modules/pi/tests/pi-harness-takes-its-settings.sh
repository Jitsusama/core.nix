# shellcheck shell=bash
# Runs the harness's settings program (modules/pi/harness-settings.nix) over
# a config the harness wrote itself: the declared setting goes in beside its
# section's other keys, every other section and key stays, and no record of
# what was declared is kept, so a setting dropped later stays too. A
# declared list is the file's list after, whole: a row a hand added to the
# machine's hidden places leaves, and a program declaring an empty list
# takes every row out.
# usage: pi-harness-takes-its-settings.sh <the program> <one declaring an empty list>
set -euo pipefail

program=$1
emptied=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
file=$work/config.json

echo '{"version":1,"sections":{"review":{"a":1},"quest-workflow":{"kept":true}}}' > "$file"
"$program" "$file"
jq -e '.version == 1 and .sections.review == {"a": 1}
  and .sections."quest-workflow" == {"kept": true, "budgetWhenCapped": "a-budget"}' \
  "$file" > /dev/null \
  || {
    written=$(< "$file")
    echo "the harness's config lost a key or missed the declared one: $written"
    exit 1
  }
[ ! -e "$file.declared" ] || {
  echo "the harness's config keeps a record that would drop its settings"
  exit 1
}

jq -n '{sections: {workplace: {ownMachine: "tern", hidden: [
  {home: ".local/state/skiff/"}, {home: ".local/state/tideline/"}]}}}' > "$file"
"$program" "$file"
jq -e '.sections.workplace
  == {ownMachine: "tern", hidden: [{home: ".local/state/tideline/"}]}' \
  "$file" > /dev/null \
  || {
    written=$(< "$file")
    echo "the harness's config holds another list of hidden places than the one" \
      "declared, or lost a key beside it: $written"
    exit 1
  }
"$emptied" "$file"
jq -e '.sections.workplace == {"ownMachine": "tern", "hidden": []}' "$file" > /dev/null \
  || {
    written=$(< "$file")
    echo "declaring an empty list of hidden places left a row in the config: $written"
    exit 1
  }

left=$(find "$work" -name 'config.json.*')
[ -z "$left" ] || {
  echo "the harness's config left a file of its run behind: $left"
  exit 1
}
