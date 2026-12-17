# shellcheck shell=bash # a-machine.sh, which reads it, runs under bash.
# How the machine left is cordoned before anything is asked of it, and
# how that is lifted where the emptying is called off: a part of
# a-machine.sh, which reads it from its own folder once it knows what
# it was asked.
#
# A cordon is the taint an emptying lays: the key `cordoned`, whose
# effect is `never`, so nothing is started or landed on a machine
# while its sessions are moved away. It is laid twice, since each node
# places its own starts. The machine's own declaration says it, so the
# starts its sessions ask stay off it: only root writes that, so the
# program asks the machine's act `cordon`, which its node runs as its
# configuration declares, unless the node's list says the declaration
# holds the taint already. And a line of the placing node's file of
# taints says it, `MACHINE cordoned being emptied onto MACHINE`, so
# that node's starts and a carry's landing stay off it. The file is
# rewritten whole beside itself and renamed, under the lock every
# writer of it takes (the file's name and `.lock`), waited for thirty
# seconds. A line another laid for the machine is left as it is.

# As a-machine.sh sets them, said here too so that this file read
# alone says how a failure inside it ends.
set -euo pipefail
shopt -s inherit_errexit

# What it was asked, which a-machine.sh sets before it reads this.
: "${from:?a-machine.sh reads this once it knows the machine left}"
: "${asks[0]:?a-machine.sh reads this once it knows whom it asks}"
: "${cordons?}" "${dry?}" "${to?}"

# How the act last asked ended, how the last rewriting of the file
# did, and why a rewriting failed, each set by the function that
# names it below.
act_ended=0 wrote=0 unwritten=""

# `yes` where the node's list says the machine left declares the
# taint, and nothing where it doesn't or the list can't be read.
declares_cordon() {
	local list
	list=$(listed machines 2>/dev/null)
	if [[ -n "$list" ]]; then
		jq -r --arg from "$from" '
			[.Ok.Machines[] | select(.name == $from) | .declared.taints // [] | .[]
				| select(.key == "cordoned" and .effect == "never")]
			| if length > 0 then "yes" else empty end' 2>/dev/null <<<"$list" || :
	fi
}

# Asks the machine left its act `$1`, what it says passed through
# with no control character in it, and keeps how the act ended
# (`act_ended`).
acts() {
	act_ended=0
	"${asks[@]}" act "$1" --on "$from" </dev/null 2>&1 |
		tr -d '\000-\010\013-\037\177' || act_ended=$?
}

# The file with this program's lines for the machine left taken away,
# whichever machine each names it emptied onto (`lift`), or its line
# laid where no cordon of the machine stands in it (`lay`). It keeps
# how that ended (`wrote`): 75 where the lock wasn't had, another
# number where the file couldn't be written, and then why
# (`unwritten`). It is written whole to a file mktemp makes beside
# it, new and at a name nobody could lay ahead as a link, then
# renamed over it, and the lock is opened to add, so one laid as a
# link empties nothing.
rewrites() {
	local next
	wrote=0 unwritten=""
	(
		flock -w 30 9 || exit 75
		umask 077
		if [[ "$1" == lay ]] &&
			awk -v m="$from" '$1 == m && $2 == "cordoned" { found = 1 }
				END { exit !found }' "$cordons"; then
			exit 0
		fi
		next=$(mktemp "$cordons.XXXXXXXX") || exit 1
		if {
			awk -v m="$from" -v lift="$1" '!(lift == "lift" && $1 == m &&
				index($0, m " cordoned being emptied onto ") == 1)' "$cordons"
			if [[ "$1" == lay ]]; then
				printf '%s cordoned being emptied onto %s\n' "$from" "$to"
			fi
		} >"$next" && mv "$next" "$cordons"; then
			exit 0
		fi
		rm -f "$next"
		exit 1
	) 9>>"$cordons.lock" || wrote=$?
	if ((wrote == 75)); then
		unwritten="$cordons stayed locked 30 seconds; run it again"
	elif ((wrote != 0)); then
		unwritten="$cordons is no file that can be written;"
		unwritten+=" name the placing node's file of taints"
	fi
}

# Cordons the machine left, where a file of taints was named: its own
# declaration first, then its line. Either failing, the run ends 69
# with nothing asked.
cordoned() {
	local own="act cordon ran" says
	[[ -n "$cordons" ]] || return 0
	if ((dry == 1)); then
		say "would cordon $from by its own act cordon and a line in $cordons"
		return 0
	fi
	if [[ ! -f "$cordons" || ! -w "$cordons" ]]; then
		say "$from can't be cordoned, so nothing is asked: $cordons is no file that" \
			"can be written; name the placing node's file of taints"
		exit 69
	fi
	says=$(declares_cordon)
	if [[ "$says" == yes ]]; then
		own="declaration says it already"
	else
		acts cordon
		if ((act_ended != 0)); then
			say "$from can't be cordoned, so nothing is asked:" \
				"its own act cordon ended $act_ended; what it said is above"
			exit 69
		fi
	fi
	rewrites lay
	if ((wrote != 0)); then
		say "$from can't be cordoned, so nothing is asked: $unwritten"
		if [[ "$own" == act* ]]; then
			say "$from's own $own before that; --calls-off lifts it"
		fi
		exit 69
	fi
	say "cordons $from before anything is asked: its own $own, and $cordons names it"
}

# Lifts the cordon of the machine left, the emptying being called off:
# its own act `uncordon`, then this program's line. It asks nothing
# else and ends the run.
lifted() {
	if [[ -z "$cordons" ]]; then
		wrong "--calls-off wants --from MACHINE and --cordons FILE, whose cordon it lifts"
	fi
	acts uncordon
	if ((act_ended != 0)); then
		say "$from's cordon can't be lifted:" \
			"its own act uncordon ended $act_ended; what it said is above"
		exit 69
	fi
	rewrites lift
	if ((wrote != 0)); then
		say "$from's cordon can't be lifted: $unwritten"
		exit 69
	fi
	if awk -v m="$from" '$1 == m && $2 == "cordoned" { found = 1 }
		END { exit !found }' "$cordons"; then
		say "lifts $from's cordon: its own act uncordon ran;" \
			"a line another laid in $cordons names it still"
	else
		say "lifts $from's cordon: its own act uncordon ran, and $cordons names it no more"
	fi
	exit 0
}
