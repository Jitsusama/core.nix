# shellcheck shell=bash
# Checks the quest backup reads the settings its module writes, and that
# the file holds what two accounts were told: one that names a machine and
# an identity, on a machine that keeps every sign of Joel at it, and one
# that names only a remote and a recipient, on a machine that keeps none.
#
# The program refuses a key it doesn't read, or a value of the wrong kind,
# with 78 before it does anything (src/settings.rs). So each account's own
# command is asked what a restore would bring, in a home that holds
# nothing, and has to get as far as finding that no identity it was told
# of is there, which it says with 64 and only once the settings read. The
# first is asked with a shared flag before the command, where the kit
# takes one, so the command names its settings however the line is typed.
#
# The command names them in the environment, so a settings file typed by
# hand is read in their place, as a restore into a scratch home needs: one
# naming no remote is refused for that, 78, where the account's own would
# have got as far as the identities. And a line that asks for help reaches
# the program as it was typed.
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
  grep -o '/nix/store/[^ ]*-quest-backup\.json' "$1/bin/quest-backup" | head -n 1 || true
}

# A dry run of a restore by the command given, typed as the words after it,
# which must read its settings and find no identity.
reads_its_settings() {
  local command=$1 status=0
  shift
  "$command/bin/quest-backup" "$@" 2> "$work/said" || status=$?
  cat "$work/said"
  [ "$status" -eq 64 ] || fail "a dry run ended $status, not 64 as one with no identity does"
  grep -q 'nothing here can open the chain' "$work/said" \
    || fail "a dry run didn't get as far as looking for an identity"
}

reads_its_settings "$watched" --color never restore --from another --dry-run
reads_its_settings "$unwatched" restore --from another --dry-run

jq -n --arg root "$work" '{
  quests: ($root + "/q"), rules: ($root + "/r.json"),
  memory: ($root + "/m.db"), repository: ($root + "/b.git")
}' > "$work/own.json"
status=0
"$watched/bin/quest-backup" restore --config "$work/own.json" --from another --dry-run \
  2> "$work/said" || status=$?
cat "$work/said"
[ "$status" -eq 78 ] || fail "a restore told settings of its own ended $status, not 78"
grep -q 'restoring needs a remote' "$work/said" \
  || fail "a restore told settings of its own read the account's in their place"
"$watched/bin/quest-backup" --help > /dev/null || fail "the command's help ended $?"

told='.remote == "https://git.example/someone/quests.git"
  and .recipients == ["age1someone"]
  and (.repository | endswith("/quest-backup/quests.git"))
  and (.here.call | length) == 1'
file=$(settings_of "$watched")
[ -n "$file" ] || fail "the watched account's command names no settings"
jq -e "$told"' and .machine == "a-machine" and .identities == ["/nowhere/age/tpm.txt"]
  and .here.mark == "someone-at-the-machine"
  and (.here.seen | endswith("/rhythm/seen"))' "$file" > /dev/null \
  || fail "an account that keeps every sign isn't told what it named, or a sign"
file=$(settings_of "$unwatched")
[ -n "$file" ] || fail "the unwatched account's command names no settings"
jq -e "$told"' and .machine == null and .identities == []
  and (.here | has("mark") or has("seen") | not)' "$file" > /dev/null \
  || fail "an account that names no machine and keeps no sign is told one, or a mark or minutes nothing writes"
