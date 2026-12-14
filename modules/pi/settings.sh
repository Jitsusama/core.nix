# shellcheck shell=bash
# Puts the settings declared for pi, the JSON file $DECLARED names, in the
# settings file pi keeps (settings.nix says why it's merged, not replaced).
# Its help and failures take the shape every command of ours does
# (docs/commands.md), by hand.

case "${1:-}" in
-h | --help)
  cat << 'EOF'
pi-settings  put the settings declared for pi in pi's file

  Keeps every key pi wrote and gives the declared ones
  their values. A setting declared last time and not now
  goes, unless pi's file holds another value for it. A
  file that isn't one JSON object, as one that isn't
  JSON, holds two or holds a list, is left for a person
  to look at; one of blanks alone is written as an empty
  one is. A file that is a link is written as a plain
  file in the link's place, unless LINKS is left, which
  leaves a link that leads somewhere for a person to
  read, with no declared setting written. Every switch
  runs it.

EXAMPLES
  pi-settings ~/.pi/agent/settings.json

EXIT
  0   done, or nothing to change
  1   the file isn't one JSON object, or is a link that
      is left, so it's left as it is and nothing declared
      is written
  64  asked wrongly
EOF
  exit 0
  ;;
*) ;;
esac

if [ "$#" -ne 1 ]; then
  printf '%s\n' "pi-settings takes pi's settings file" \
    "  try  pi-settings --help" >&2
  exit 64
fi

file=$1
# What was declared at the last switch, so a setting since dropped from the
# declaration leaves pi's file rather than outliving the revert that
# dropped it. A program that forgets nothing keeps no such record.
ledger=$file.declared
forgets=${FORGETS:-yes}
# The write below lays a plain file in a link's place, holding what the
# link's target said. A program told to leave links leaves that for a
# person, who reads the target first. A link that leads nowhere holds
# nothing to read, so it takes the plain file as it always did.
if [ "${LINKS:-replaced}" = left ] && [ -L "$file" ] && [ -e "$file" ]; then
  printf '%s\n' "pi-settings: $file is a link, so it's left as it is" \
    "  and no declared setting was written. Read what it leads to, make it" \
    "  a plain file here, then switch again." >&2
  exit 1
fi
mkdir -p "$(dirname "$file")"
current='{}'
if [ -s "$file" ]; then
  current=$(cat "$file")
  # A file of blanks alone holds nothing, as one of no bytes does: jq
  # reads none from it and says so of nothing, so it would be left as
  # it is, unsaid.
  [[ $current =~ [^[:space:]] ]] || current='{}'
fi
# Asked before anything is made beside the file. jq merges each of two
# objects and writes both, so a file of two would be written over as two
# and said as done.
if ! jq -se 'length == 1 and (.[0] | type == "object")' <<< "$current" > /dev/null 2>&1; then
  printf '%s\n' "pi-settings: $file isn't one JSON object, so it's left as it is." \
    "  Mend it by hand or move it aside, then switch again." >&2
  exit 1
fi
before='{}'
if [ "$forgets" = yes ] && [ -s "$ledger" ] &&
  jq -se 'length == 1 and (.[0] | type == "object")' "$ledger" > /dev/null 2>&1; then
  before=$(cat "$ledger")
fi
merged=$(mktemp "$file.XXXXXX")
kept=
trap 'rm -f "$merged" ${kept:+"$kept"}' EXIT
# Replaces the record with $1, as one write, when this program keeps one.
record() {
  [ "$forgets" = yes ] || return 0
  kept=$(mktemp "$ledger.XXXXXX")
  printf '%s\n' "$1" > "$kept"
  chmod 0644 "$kept"
  mv "$kept" "$ledger"
  kept=
}
# A leaf declared before and not now goes only while pi's file still holds
# the value declared, since a value pi or a person wrote since is theirs.
# A path into an array is a whole value, never taken apart.
# shellcheck disable=SC2016 # A jq program, whose $names are jq's.
forget='
  def at($path): try getpath($path) catch null;
  ($before[0]) as $was | ($declared[0]) as $now
  | reduce ($was | paths(type != "object") | select(all(.[]; type == "string"))) as $path
      (.;
        if ($now | at($path)) != null then .
        elif at($path) == ($was | at($path)) then delpaths([$path])
        else . end)
  | . * $now'
if ! jq --slurpfile declared "$DECLARED" --argjson before "[$before]" "$forget" \
  <<< "$current" > "$merged"; then
  printf '%s\n' "pi-settings: $file couldn't be merged with what is declared, so it's left" \
    "  as it is. jq's line above says why; mend what it names, then switch again." >&2
  exit 1
fi
# The record first names what was declared and what is now, then pi's file
# is written, then the record names what is now alone: a switch cut anywhere
# leaves a record naming every declared setting pi's file may hold, so the
# next switch can still drop one, added or dropped.
was=$(jq -S . <<< "$before")
now=$(jq -S . "$DECLARED")
if [ "$now" != "$was" ]; then
  both=$(jq -S -n --argjson was "$before" --argjson now "$now" '$was * $now')
  [ "$both" = "$was" ] || record "$both"
fi
# Written only when something changed, so pi's file keeps its time.
if ! { [ -s "$file" ] && cmp -s <(jq -S . <<< "$current") <(jq -S . "$merged"); }; then
  chmod 0644 "$merged"
  mv "$merged" "$file"
fi
[ "$now" = "$was" ] || record "$now"
