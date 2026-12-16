# shellcheck shell=bash
# Checks the quest backup reads the settings its module writes, and that
# the file holds what two accounts were told: one on a machine that keeps
# every sign of Joel at it, and one on a machine that keeps none.
#
# The program refuses a key it doesn't read with 78 before it does
# anything (src/settings.rs). So the first account's own command is asked
# what a restore would bring, in a home that holds nothing, and has to get
# as far as finding that none of the identities it was told of is there,
# which it says with 64 and only once the settings read.
#
# usage: reads-the-settings-it-is-given.sh <watched command> <unwatched command>
set -euo pipefail

watched=$1
unwatched=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export HOME=$work/home
mkdir -p "$HOME"

fail() {
  echo "$1" >&2
  exit 1
}

# The settings file a command's wrapper names.
settings_of() {
  grep -o '/nix/store/[^ ]*-quest-backup\.json' "$1/bin/quest-backup" | head -n 1
}

status=0
"$watched/bin/quest-backup" restore --from another --dry-run 2> "$work/said" || status=$?
cat "$work/said"
[ "$status" -eq 64 ] || fail "a dry run ended $status, not 64 as one with no identity does"
grep -q 'nothing here can open the chain' "$work/said" \
  || fail "a dry run didn't get as far as looking for an identity"

told='.remote == "https://git.example/someone/quests.git" and .machine == "a-machine"
  and .recipients == ["age1someone"] and .identities == ["/nowhere/age/tpm.txt"]
  and (.repository | endswith("/quest-backup/quests.git"))
  and (.here.call | length) == 1'
file=$(settings_of "$watched")
[ -n "$file" ] || fail "the watched account's command names no settings"
jq -e "$told"' and .here.mark == "someone-at-the-machine"
  and (.here.seen | endswith("/rhythm/seen"))' "$file" > /dev/null \
  || fail "an account that keeps every sign isn't told what it named, or a sign"
file=$(settings_of "$unwatched")
[ -n "$file" ] || fail "the unwatched account's command names no settings"
jq -e "$told"' and (.here | has("mark") or has("seen") | not)' "$file" > /dev/null \
  || fail "an account that keeps no sign is told a mark or minutes nothing writes"
