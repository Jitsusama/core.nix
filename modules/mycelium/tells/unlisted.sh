#!/usr/bin/env bash
# Asks a realm's providers which machines they rent, once, has mycelium
# lay them against what its node's book names, and tells groups of the
# realm's mesh of each machine that has run on no list for two hours.
#
# Usage: unlisted.sh MYCELIUM REALM FROM [GROUP...] -- PROGRAM...
#
# MYCELIUM is the program, REALM the realm read and sent in, FROM the name
# a finding is sent from, each GROUP one it goes to, as `mycelium send`
# names them, and each PROGRAM a provider's program, asked once as
# `PROGRAM list` by `mycelium balance --provider`.
#
# On 15 December 2026 a machine a script had started outside the node
# took no work and stood paid for fourteen hours, since nothing laid the
# provider's own list beside the node's. A session's hand check found the
# next inside seventeen minutes; this is that check with no session in
# its path.
#
# What is found is always printed, so the unit's journal keeps each
# hour's, and mycelium keeps it for the hour's line and every read of the
# balance to say. A machine that runs on no list is in that line each
# hour. Once it has been read so for two hours it is told as a finding,
# in a line of its own, once: each machine told is kept by name, and the
# name is let go when the machine is on no such list any more, so one
# that comes back is told again. A finding the node didn't send is not
# kept as told, is tried again the next hour, and fails this run once the
# rest were tried. With no GROUP nothing is told, and nothing kept as
# told.
#
# It stops no machine and releases none: saying is the whole of it.
#
# Where a provider's program fails, or the node doesn't answer, it ends
# as mycelium did, having kept and told nothing: a list cut short would
# read as machines gone.
#
# Asked with fewer words than its usage, or with no `--` and a program
# after it, it ends 64 and reads nothing.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
	cat <<'EOF'
mycelium-tells-unlisted  say machines rented on no list

  Asks each PROGRAM once which machines it rents, has
  mycelium lay them against what the node's book names,
  and prints what that found. A machine two hours running
  on no list is sent as a finding to each GROUP from FROM,
  once. It stops nothing. Its hourly unit runs it.

USAGE
  mycelium-tells-unlisted MYCELIUM REALM FROM [GROUP...] \
    -- PROGRAM...

EXAMPLES
  mycelium-tells-unlisted mycelium home BALANCE \
    peer.kelp01 -- /bin/cistern-cell

EXIT
  0     what was found was printed, and told where due
  1     the node didn't send a finding
  64    asked wrongly: fewer words than its usage, or no
        program after `--`
  else  mycelium's own code, where a provider or the node
        gave it no answer
EOF
	exit 0
	;;
*) ;;
esac

usage="mycelium-tells-unlisted MYCELIUM REALM FROM [GROUP...] -- PROGRAM..."
if (($# < 5)); then
	echo "tells-unlisted: asked with $# words, fewer than its usage: $usage" >&2
	exit 64
fi
mycelium=$1 realm=$2 from=$3
shift 3
groups=()
while (($# > 0)) && [[ "$1" != -- ]]; do
	groups+=("$1")
	shift
done
if (($# < 2)); then
	echo "tells-unlisted: asked with no program after \`--\`: $usage" >&2
	exit 64
fi
shift
asks=()
for program in "$@"; do
	asks+=(--provider "$program")
done

found=$("$mycelium" --realm "$realm" balance "${asks[@]}" -o json)
jq -r '.said | gsub("\\p{Cc}"; " ")' <<<"$found"

# The machines told already, a name a line, and those of them still
# running on no list, which alone stay kept.
state="${XDG_STATE_HOME:-$HOME/.local/state}/mycelium"
kept="$state/told-unlisted"
told=()
if [[ -r "$kept" ]]; then
	mapfile -t told <"$kept"
fi
standing=$(jq -r '.running_on_no_list[].machine' <<<"$found")
stands=()
if [[ -n "$standing" ]]; then
	mapfile -t stands <<<"$standing"
fi
still=()
for machine in "${told[@]}"; do
	for one in "${stands[@]}"; do
		if [[ "$one" == "$machine" ]]; then
			still+=("$machine")
			break
		fi
	done
done

failed=0
findings=$(jq -c '.findings[]' <<<"$found")
if ((${#groups[@]} > 0)) && [[ -n "$findings" ]]; then
	while IFS= read -r finding; do
		machine=$(jq -r '.machine' <<<"$finding")
		for one in "${still[@]}"; do
			if [[ "$one" == "$machine" ]]; then
				continue 2
			fi
		done
		line=$(jq -r '.said | gsub("\\p{Cc}"; " ")' <<<"$finding")
		answer=$("$mycelium" --realm "$realm" send --from "$from" --intent finding --text - \
			"${groups[@]}" <<<"$line") || answer="mycelium ended $?: $answer"
		if ! jq -e '.Ok.Sent' >/dev/null 2>&1 <<<"$answer"; then
			echo "tells-unlisted: the node didn't send the finding of $machine: $answer" >&2
			failed=1
			continue
		fi
		still+=("$machine")
	done <<<"$findings"
fi

mkdir -p "$state"
if ((${#still[@]} > 0)); then
	printf '%s\n' "${still[@]}" >"$kept"
else
	rm -f "$kept"
fi
exit "$failed"
