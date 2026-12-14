# shellcheck shell=bash
# Runs the harness's settings program (modules/pi/harness-settings.nix) over
# a config the harness wrote itself: the declared setting goes in beside its
# section's other keys, every other section and key stays, and no record of
# what was declared is kept, so a setting dropped later stays too. A
# declared list is the file's list after, whole: a row a hand added to the
# machine's hidden places leaves, and a program declaring an empty list
# takes every row out. Then runs the activation a machine declaring rows
# is laid, a script taking the config's path: it ends well where the file
# holds the rows after, among them a file of blanks alone, one of no
# bytes, none at all, none in a folder not yet made and a link that
# leads nowhere, and stops, said, where the file isn't JSON, holds two
# configs or a list, each left as it stood, is a link that leads
# somewhere, left a link and what it leads to as it stood, or can't be
# written.
# usage: pi-harness-takes-its-settings.sh <the program>
#   <one declaring an empty list> <the activation as laid>
set -euo pipefail

program=$1
emptied=$2
laid=$3
work=$(mktemp -d)
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
file=$work/config.json

# Holds that the activation, run over the config at $1 as a switch runs
# it, stops, where that config is $2, and ends what it says by the mend.
stops() {
  if bash "$laid" "$1" 2> "$work/said"; then
    echo "a switch ended as done over a config that $2, which holds no row" \
      "this machine declares: stop it in modules/pi/harness-settings.nix"
    exit 1
  fi
  grep -q '^pi-harness: .*then switch again\.$' "$work/said" || {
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

# Holds that the activation, run over the config at $1, which $2, ends
# well and leaves the declared rows in it.
lays() {
  bash "$laid" "$1" 2> "$work/said" || {
    said=$(< "$work/said")
    echo "a switch stopped over a config it could lay the rows in, one that" \
      "$2: $said"
    exit 1
  }
  jq -e '.sections.workplace.hidden == [{"home": ".local/state/tideline/"}]' \
    "$1" > /dev/null || {
    written=$(< "$1")
    echo "a switch ended as done over a config that $2, and it holds no" \
      "declared row: $written"
    exit 1
  }
}

echo '{"version":1}' > "$file"
lays "$file" 'holds no section'
echo '   ' > "$file"
lays "$file" 'holds blanks alone'
: > "$file"
lays "$file" 'holds no byte'
rm -f "$file"
lays "$file" "isn't there"
lays "$work/new/pi/config.json" "isn't there, nor its folder"

# Holds that the activation stops over a config holding $1, which $2,
# and leaves it as it stood.
leaves() {
  printf '%s\n' "$1" > "$file"
  stops "$file" "$2"
  [ "$(< "$file")" = "$1" ] || {
    written=$(< "$file")
    echo "a config that $2 was written over rather than left to be read:" \
      "$written"
    exit 1
  }
  grep -q "isn't one JSON object" "$work/said" || {
    said=$(< "$work/said")
    echo "a switch stopped over a config that $2 and the settings program" \
      "didn't say so above the stop, which sends the person to its line: $said"
    exit 1
  }
}

leaves 'not json' "isn't JSON"
leaves '{} {}' 'holds two configs'
leaves '[]' 'holds a list'

# A config that is itself a link stays the link it is, and what it
# leads to as it stood: a plain file laid in its place would hold what
# nobody read.
rm -f "$file"
was='{"sections":{"review":{"a":1}}}'
printf '%s\n' "$was" > "$work/led.json"
ln -s led.json "$file"
stops "$file" 'is a link'
led=$(< "$work/led.json")
if [ ! -L "$file" ] || [ "$led" != "$was" ]; then
  echo "a config that is a link was written over, or what it leads to was" \
    "($led): leave a link as it is in modules/pi/settings.sh"
  exit 1
fi
grep -q "is a link, so it's left as it is" "$work/said" || {
  said=$(< "$work/said")
  echo "a switch stopped over a config that is a link and the settings" \
    "program didn't say so above the stop, which sends the person to its" \
    "line: $said"
  exit 1
}
rm -f "$file"

# A link that leads nowhere holds nothing a person could read, so the
# plain file is laid in its place as a config that isn't there is.
ln -s gone.json "$file"
lays "$file" 'is a link that leads nowhere'
if [ -L "$file" ] || [ -e "$work/gone.json" ]; then
  echo "a config that is a link leading nowhere was left a link, or the" \
    "rows were written where it pointed: lay a plain file in its place in" \
    "modules/pi/settings.sh"
  exit 1
fi
rm -f "$file"

mkdir "$work/shut"
chmod 0500 "$work/shut"
stops "$work/shut/config.json" "can't be written"
