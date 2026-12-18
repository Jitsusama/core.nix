#!/usr/bin/env bash
# Holds the program a machine's spend reader is told for its word to
# reading a watch as the machine packages it, with the socat and every
# other program it packages and none of this check's own, its path
# emptied: a stand-in watch listening on the socket under the account's
# runtime folder, which answers each ask by a line and hangs up only
# once the asker has, as the watch does, is asked the two tallies by a
# connection each and said as the whole dollars the machine's budgets
# that aren't the person's own paid; the program names the folder the
# watch reads the realm's hyphae from, the reader's realm and those
# budgets, where a hypha with no folder is unsaid; the script it runs,
# given a folder of hyphae made here, says a collection beside the
# socket as a hypha's, finding and reading that folder with the
# programs the machine packages; a watch that isn't listening is ended
# 69, as is an account with no runtime folder; and it is told to read
# half a round short of its minute.
#
# Usage: readers/tests/spend-reads-the-watch.sh EXECSTART WORD HYPHAE REALM BUDGET...
#
# EXECSTART is the reader unit's whole command, whose `--hosts` names
# the file of hosts it is told, WORD the machine's word, HYPHAE the
# folder the machine's watch reads hyphae from, REALM the realm the
# reader's node is of and each BUDGET one the machine declares as
# money not the person's own, in the order the program is given them.
set -euo pipefail

reader=$1
word=$2
hyphae=$3
realm=$4
budgets=("${@:5}")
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
grep -qF -- "\"\$XDG_RUNTIME_DIR/spend-watch\" $hyphae \\" "$program" ||
	fail "the reader's program isn't given the watch's folder of hyphae, $hyphae: $program"
[[ ${#budgets[@]} -gt 0 ]] || fail "it was given no budget the machine declares as the realm's"
grep -qxF -- "  $realm ${budgets[*]}" "$program" ||
	fail "the reader's program doesn't end on its node's realm and the budgets that" \
		"aren't the person's own, $realm ${budgets[*]}: $program"
counts=$(grep -o '/nix/store/[^ ]*/bin/mycelium-spend-counts' "$program" | head -n 1) || counts=""
[[ -x $counts ]] || fail "the reader's program runs no mycelium-spend-counts: $program"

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
# asked for, summed half a minute ago, naming the machine's first
# budget of the realm's beside a plan that paid nothing and, while
# the file `mine` stands, a key of the person's own that paid, and
# every ask kept. It then reads on until the asker is done, as the
# watch does.
cat >"$work/answers" <<EOF
#!$BASH
read -r ask
echo "\$ask" >>"$work/asks"
case \$(jq -r '.report' <<<"\$ask") in
today/budget) total=412.99 paid=400.5 mine=12.49 from=$to ;;
this-month/budget) total=3051.5 paid=3039.25 mine=12.25 from=$first ;;
*) total="" ;;
esac
if [ -n "\$total" ]; then
	[ -e "$work/mine" ] || { total=\$paid mine=0; }
	names="[[\"planted\",0,false,0],[\"${budgets[0]}\",\$paid,false,0]"
	names="\$names,[\"mine\",\$mine,false,0]]"
	echo "{\"id\":1,\"tally\":{\"at\":$((now - 30)).5,\"from\":\$from,\"to\":$to,\"total\":\$total," \
		"\"names\":\$names}}"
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
touch "$work/mine"

asked "spend/$word"
want="{\"unit\":\"spend/$word\",\"fields\":{\"today\":400,\"month\":3039}}"
[[ $ended == 0 && $said == "$want" ]] ||
	fail "of the account it ended $ended and said: $said: $why"
[[ $asks == *today/budget*$'\n'*this-month/budget* && $asks != *$'\n'*$'\n'* ]] ||
	fail "the watch was asked other than the two reports, once each: $asks"

# A hypha the watch names, from the collection it writes beside its
# socket, is unsaid for good by the program, whose folder of hyphae
# holds none here: the account is said and it ends as having read all
# it could. First in a month the person's own key paid in, where no
# hypha is said whatever a folder shows, then in one it paid nothing in.
jq -cn '{v: 1, questsOverNames: "month", questsOver: {"QEST-20261218-HKFY60":
	{today: {dollars: 12.7}, month: {dollars: 40.2}}}}' >"$folder/collection.json"
asked "spend/$word/hyphae/HKFY60" "spend/$word"
[[ $ended == 0 && $said == "$want" && $why == *"no hypha is said this month"* ]] ||
	fail "of the account and a hypha in a month its own key paid in it ended $ended and" \
		"said: $said: $why"
rm "$work/mine"
asked "spend/$word/hyphae/HKFY60" "spend/$word"
unshown="not shown to be the realm's in $hyphae: HKFY60"
[[ $ended == 0 && $said == "$want" && $why == *"$unshown" ]] ||
	fail "of the account and a hypha no folder shows it ended $ended and said: $said: $why"

# The script the program runs, given a folder that shows the hypha to
# be the realm's, says it, with the find, head, tr and awk the machine
# packages for it.
mkdir -p "$work/hyphae/QEST-20261218-HKFY60"
printf '%s\n' --- "realm: $realm" --- >"$work/hyphae/QEST-20261218-HKFY60/README.md"
ended=0
printf '{"unit":"%s","fields":{}}\n' "spend/$word/hyphae/HKFY60" "spend/$word" |
	env PATH=/var/empty "$counts" read "$word" "$folder" "$work/hyphae" "$realm" \
		"${budgets[@]}" >"$work/said" 2>"$work/why" || ended=$?
said=$(cat "$work/said")
why=$(cat "$work/why")
want="$want
{\"unit\":\"spend/$word/hyphae/HKFY60\",\"fields\":{\"today\":12,\"month\":40}}"
[[ $ended == 0 && $said == "$want" ]] ||
	fail "of the account and a hypha it ended $ended and said: $said: $why"

# An account with no runtime folder has no watch to ask.
ended=0
echo "{\"unit\":\"spend/$word\",\"fields\":{}}" |
	env -u XDG_RUNTIME_DIR PATH=/var/empty "$program" read >"$work/said" 2>/dev/null || ended=$?
[[ $ended == 69 && ! -s $work/said ]] || fail "with no runtime folder it ended $ended"
