# shellcheck shell=bash
# Runs pi's settings program (modules/pi/settings.nix) over a settings file
# as pi leaves it. Core's settings go in and every key pi wrote stays; a
# file already holding them isn't written again; one that isn't JSON is
# refused and left as it was; a missing one is made; a machine's own
# settings, given to the second program, go in beside core's; one
# dropped from the declaration goes, unless changed since or unrecorded;
# and a file that is a link is written as a plain file in its place.
# usage: pi-keeps-its-own-settings.sh <core's program> <a machine's program>
set -euo pipefail

program=$1
machines=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/agent"
file=$work/agent/settings.json

fail() {
  echo "$1"
  exit 1
}

# Holds the file to a jq test, saying what's wrong when it fails.
holds() {
  jq -e "$1" "$file" > /dev/null || fail "$2: $(cat "$file")"
}

# As pi writes it, with a reserve of its own that core's replaces.
echo '{"theme":"jitsusama","lastChangelogVersion":"1.3.0",'\
'"compaction":{"enabled":true,"reserveTokens":16384},"terminal":{"showImages":false}}' > "$file"
"$program" "$file"
holds '.theme == "jitsusama" and .lastChangelogVersion == "1.3.0"' "a key pi wrote went"
holds '.compaction == {"enabled": true, "reserveTokens": 64000, "keepRecentTokens": 10000}' "core's compaction didn't go in"
holds '.terminal == {"showImages": false, "hyperlinks": true}' "core's links didn't go in beside pi's own terminal settings"
holds '.steeringMode == "all"' "messages typed during a turn would still arrive one per model call"
holds '.httpIdleTimeoutMs == 900000' "a model call slow to start answering would still be cut at 300 seconds"

touch -d 2000-01-01 "$file"
"$program" "$file"
[ "$(stat -c %Y "$file")" = "$(date -d 2000-01-01 +%s)" ] ||
  fail "a file already holding core's settings was written again"

echo '{"theme":' > "$file"
if "$program" "$file"; then
  fail "a file that isn't JSON was taken"
fi
[ "$(cat "$file")" = '{"theme":' ] || fail "a file that isn't JSON was changed: $(cat "$file")"

# jq merges each of two objects, so the pair would be written as two.
echo '{} {}' > "$file"
if "$program" "$file"; then
  fail "a file holding two objects was taken"
fi
pair=$(< "$file")
[ "$pair" = '{} {}' ] || fail "a file holding two objects was changed: $pair"

rm "$file"
"$program" "$file"
holds '.compaction.reserveTokens == 64000' "a missing file wasn't made with core's settings"

echo '{"theme":"jitsusama","defaultModel":"picked-in-pi"}' > "$file"
"$machines" "$file"
holds '.theme == "jitsusama" and .defaultModel == "a-model"' "a machine's setting didn't go in"
holds '.compaction.reserveTokens == 64000' "core's settings didn't go in beside a machine's"

# A setting no longer declared, as after a revert, goes at the next switch,
# every key pi wrote staying.
holds '.aMachinesOwn == "here"' "a machine's own setting didn't go in"
"$program" "$file"
holds 'has("aMachinesOwn") | not' "a setting no longer declared outlived its declaration"
holds '.theme == "jitsusama" and .compaction.reserveTokens == 64000' \
  "a key pi wrote or one still declared went with a dropped setting"

# One pi or a person changed since it was declared is theirs, and stays.
"$machines" "$file"
jq '.aMachinesOwn = "picked-in-pi"' "$file" > "$work/changed"
mv "$work/changed" "$file"
"$program" "$file"
holds '.aMachinesOwn == "picked-in-pi"' "a value pi wrote over a dropped setting was taken away"

# With no record of what was declared, as at the first switch keeping one,
# nothing goes, though the setting was declared and is dropped now.
"$machines" "$file"
rm "$file.declared"
"$program" "$file"
holds '.aMachinesOwn == "here"' "a setting went with no record that it was ever declared"

# A record that isn't one JSON object is no record: nothing goes, and the
# switch carries on.
"$machines" "$file"
echo '{"aMachinesOwn":"here"} {}' > "$file.declared"
"$program" "$file" || fail "a broken record of what was declared stopped the switch"
holds '.aMachinesOwn == "here"' "a setting went on a broken record"

# A file that is a link is written as a plain file in the link's place,
# as pi's option says, and what it led to is left as it was.
rm "$file"
echo '{"theme":"jitsusama"}' > "$work/led.json"
ln -s "$work/led.json" "$file"
"$program" "$file"
[ ! -L "$file" ] || fail "pi's settings file was left a link, which its option says the merge replaces"
holds '.theme == "jitsusama" and .compaction.reserveTokens == 64000' \
  "a link's own key or core's settings didn't go into the plain file"
led=$(< "$work/led.json")
[ "$led" = '{"theme":"jitsusama"}' ] || fail "what a link led to was written over: $led"
