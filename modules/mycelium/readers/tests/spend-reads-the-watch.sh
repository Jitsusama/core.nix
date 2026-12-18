#!/usr/bin/env bash
# Holds the program a machine's spend reader is told for its word to
# reading a watch as the machine packages it, with the socat and every
# other program it packages and none of this check's own, its path
# emptied: a stand-in watch listening on the socket under the account's
# runtime folder, which answers each ask by a line and hangs up only
# once the asker has, as the watch does, is asked the two tallies by a
# connection each and said as the
# account's whole dollars; a collection beside the socket is said as a
# hypha's; a watch that isn't listening is ended 69, as is an account
# with no runtime folder; and it is told to read half a round short of
# its minute.
#
# Usage: readers/tests/spend-reads-the-watch.sh EXECSTART WORD
#
# EXECSTART is the reader unit's whole command, whose `--hosts` names
# the file of hosts it is told, and WORD the machine's word.
set -euo pipefail

reader=$1
word=$2
fail() {
	echo "spend-reads-the-watch: $*" >&2
	exit 1
}

read -ra words <<<"$reader"
told=""
for i in "${!words[@]}"; do
	if [[ ${words[i]} == --hosts ]]; then told=${words[i + 1]}; fi
done
[[ -n $told ]] || fail "the reader names no file of hosts: $reader"
program=$(jq -r --arg word "$word" '.hosts[$word].programs[0]' "$told")
every=$(jq -r --arg word "$word" '.hosts[$word].every' "$told")
[[ $every == 30 ]] || fail "the reader is told to read each $every s, not 30: $told"

work=$(mktemp -d)
watch=""
trap '[ -z "$watch" ] || kill "$watch" 2>/dev/null; rm -rf "$work"' EXIT
export XDG_RUNTIME_DIR=$work/run
folder=$XDG_RUNTIME_DIR/spend-watch
mkdir -p "$folder" "$work/state"
now=$(date +%s)
today=$(date -d "@$now" +%F)
to=$(($(date -u -d "$today" +%s) / 86400))
first=$(($(date -u -d "${today%-*}-01" +%s) / 86400))

# The stand-in watch's answer to one connection: the tally the report
# asked for, summed half a minute ago, and every ask kept. It then
# reads on until the asker is done, as the watch does.
cat >"$work/answers" <<EOF
#!$BASH
read -r ask
echo "\$ask" >>"$work/asks"
case \$(jq -r '.report' <<<"\$ask") in
today/budget) total=412.99 from=$to ;;
this-month/budget) total=3051.5 from=$first ;;
*) total="" ;;
esac
if [ -n "\$total" ]; then
	echo "{\"id\":1,\"tally\":{\"at\":$((now - 30)).5,\"from\":\$from,\"to\":$to,\"total\":\$total}}"
else
	echo '{"id":1,"error":{"code":"no-line","message":"none here"}}'
fi
cat >/dev/null
EOF
chmod +x "$work/answers"

asked() {
	ended=0
	for unit in "$@"; do
		printf '{"unit":"%s","fields":{}}\n' "$unit"
	done | STATE_DIRECTORY=$work/state env PATH=/var/empty "$program" read \
		>"$work/said" 2>"$work/why" || ended=$?
	said=$(cat "$work/said")
	why=$(cat "$work/why")
	asks=$(cat "$work/asks" 2>/dev/null || true)
}

# No watch listens yet, and none has written.
asked "spend/$word" "spend/$word/hyphae/HKFY60"
[[ $ended == 69 && -z $said ]] ||
	fail "with no watch it ended $ended and said: $said: $why"

socat "UNIX-LISTEN:$folder/socket,fork" "EXEC:$work/answers" &
watch=$!
for _ in $(seq 100); do
	[ -S "$folder/socket" ] && break
	sleep 0.1
done
[ -S "$folder/socket" ] || fail "the stand-in watch never listened"

asked "spend/$word"
want="{\"unit\":\"spend/$word\",\"fields\":{\"today\":412,\"month\":3051}}"
[[ $ended == 0 && $said == "$want" ]] ||
	fail "of the account it ended $ended and said: $said: $why"
[[ $asks == *today/budget*$'\n'*this-month/budget* && $asks != *$'\n'*$'\n'* ]] ||
	fail "the watch was asked other than the two reports, once each: $asks"

# A hypha, from the collection the watch writes beside its socket.
jq -cn '{v: 1, questsOverNames: "month", questsOver: {"QEST-20261218-HKFY60":
	{today: {dollars: 12.7}, month: {dollars: 40.2}}}}' >"$folder/collection.json"
asked "spend/$word/hyphae/HKFY60" "spend/$word"
want="$want
{\"unit\":\"spend/$word/hyphae/HKFY60\",\"fields\":{\"today\":12,\"month\":40}}"
[[ $ended == 0 && $said == "$want" ]] ||
	fail "of the account and a hypha it ended $ended and said: $said: $why"

# An account with no runtime folder has no watch to ask.
ended=0
echo "{\"unit\":\"spend/$word\",\"fields\":{}}" |
	env -u XDG_RUNTIME_DIR PATH=/var/empty "$program" read >"$work/said" 2>/dev/null || ended=$?
[[ $ended == 69 && ! -s $work/said ]] || fail "with no runtime folder it ended $ended"
