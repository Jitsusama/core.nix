# shellcheck shell=bash
# Runs the harness's settings program (modules/pi/harness-settings.nix) over
# a config the harness wrote itself: the declared setting goes in beside its
# section's other keys, every other section and key stays, and no record of
# what was declared is kept, so a setting dropped later stays too. A
# declared list is the file's list after, whole: a row a hand added to the
# machine's hidden places leaves, and a program declaring an empty list
# takes every row out. Then runs the activation a machine declaring rows
# is laid, a script taking the config's path: it ends well where the file
# holds the rows after, a file of blanks alone among them, and stops, said,
# where the file isn't JSON, holds two configs or can't be written.
# usage: pi-harness-takes-its-settings.sh <the program>
#   <one declaring an empty list> <the activation as laid>
set -euo pipefail

program=$1
emptied=$2
laid=$3
work=$(mktemp -d)
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
file=$work/config.json

# Runs the activation over the config at $1, as a switch does, keeping
# what it says.
activate() {
  bash "$laid" "$1" 2> "$work/said"
}

# Holds that the activation stops over the config at $1, which is $2, and
# ends what it says by the mend.
stops() {
  if activate "$1"; then
    echo "a switch ended as done over a config that $2, which holds no row" \
      "this machine declares: stop it in modules/pi/harness-settings.nix"
    exit 1
  fi
  grep -q 'then switch again\.$' "$work/said" || {
    said=$(< "$work/said")
    echo "a switch stopped over a config that $2 without ending by what" \
      "mends it: $said"
    exit 1
  }
}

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

rows='.sections.workplace.hidden == [{"home": ".local/state/tideline/"}]'
for before in '{"version":1}' '   ' ''; do
  printf '%s\n' "$before" > "$file"
  activate "$file" || {
    said=$(< "$work/said")
    echo "a switch stopped over a config it could lay the rows in ($before): $said"
    exit 1
  }
  jq -e "$rows" "$file" > /dev/null || {
    written=$(< "$file")
    echo "a switch ended as done and the config holds no declared row: $written"
    exit 1
  }
done

echo 'not json' > "$file"
stops "$file" "isn't JSON"
[ "$(< "$file")" = 'not json' ] || {
  echo "a config that isn't JSON was written over rather than left to be read"
  exit 1
}

echo '{} {}' > "$file"
stops "$file" 'holds two configs'

mkdir "$work/shut"
chmod 0500 "$work/shut"
stops "$work/shut/config.json" "can't be written"
