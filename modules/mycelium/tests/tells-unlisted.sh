#!/usr/bin/env bash
# Holds tells/unlisted.sh to what its unit needs of it: each provider's
# program handed to one `mycelium balance --provider`, what that found
# printed, a machine two hours on no list sent as a finding to each
# group, once, and told again only once it left that list and came back;
# a finding the node didn't send tried again; no group, nothing told; a
# read that failed ending as mycelium did with nothing told or kept; and
# words short of its usage ending 64 with nothing read.
#
# Usage: tests/tells-unlisted.sh TELLS-UNLISTED
#
# The mycelium here is a stand-in that writes each call's words, and what
# a send was given on standard input, to files the cases read.
set -euo pipefail

tells=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export XDG_STATE_HOME="$work/state"
told="$XDG_STATE_HOME/mycelium/told-unlisted"
# The words the unit gives it, and the same naming no group.
asked=("$tells" "$work/mycelium" home BALANCE peer.kelp01 quest.reef -- /bin/cell /bin/tank)
ungrouped=("$tells" "$work/mycelium" home BALANCE -- /bin/cell)

fail() {
	echo "tells-unlisted: $*" >&2
	exit 1
}

sent_well='{"Ok":{"Sent":{"id":"0a1b2c3d"}}}'
refused='{"Refused":{"code":"flow","why":"no flow reaches that realm"}}'

# What a read found: each of MACHINES running on no list, and each of
# DUE two hours so, with its finding.
found() {
	jq -cn --arg machines "$1" --arg due "${2:-}" '
		($machines | split(" ")) as $machines | ($due | split(" ")) as $due | {
		at: "2026-12-16T12:00:00Z", provider_running: ($machines | length), book_running: 0,
		running_on_no_list: [$machines[] | { machine: ., since: "2026-12-16T10:00:00Z" }],
		running_unlinked: [], stopped_on_no_list: [], listed_not_running: [],
		old: false, differs: ($machines | length > 0),
		said: "the provider reads \($machines | length) running, the book names 0",
		findings: [$due[] | { machine: ., said: "\(.) runs at its provider and is on no list" }]
	}'
}

# A stand-in mycelium, written once, that says and ends as the files
# standin lays tell it. Each call is kept as how many words it had, then
# the words, and each send's line as a line of `sent`.
cat >"$work/mycelium" <<EOF
#!$BASH
echo "\$#: \$*" >>"$work/calls"
if [ "\$3" = send ]; then
	cat >>"$work/sent"
	exec cat "$work/answers"
fi
cat "$work/says"
exit "\$(<"$work/ends")"
EOF
chmod +x "$work/mycelium"

# Has the stand-in's `balance` say $1 and end ${3:-0}, and its `send`
# answer ${2:-sent well}, with no call kept from before.
standin() {
	rm -f "$work"/calls "$work"/sent
	printf '%s\n' "$1" >"$work/says"
	printf '%s\n' "${3:-0}" >"$work/ends"
	printf '%s\n' "${2:-$sent_well}" >"$work/answers"
}

# Has the stand-in say a read that found each of MACHINES ($1) on no
# list and each of DUE ($2) two hours so, its `send` answering as
# standin's does.
finds() {
	local said
	said=$(found "$1" "${2:-}")
	standin "$said" "${3:-}"
}

# Fails saying $3 unless the file $1 holds $2, its lines as one.
holds() {
	local held
	held=$(paste -sd' ' "$1")
	[ "$held" = "$2" ] || fail "$3: $held"
}

# A machine an hour on no list is printed in what was found and told to
# nobody: each program is handed to the one read.
finds osprey
said=$("${asked[@]}") || fail "an hour with a machine on no list failed"
[ "$said" = "the provider reads 1 running, the book names 0" ] || fail "it printed: $said"
read_as=$(cat "$work/calls")
[ "$read_as" = "9: --realm home balance --provider /bin/cell --provider /bin/tank -o json" ] ||
	fail "the providers weren't read as asked: $read_as"
[ ! -e "$work/sent" ] || fail "a machine an hour on no list was told"
[ ! -e "$told" ] || fail "a machine an hour on no list was kept as told"

# Two hours on, it is sent as a finding to each group and kept as told.
finds osprey osprey
"${asked[@]}" >/dev/null || fail "a machine two hours on no list failed"
sent_as=$(sed -n 2p "$work/calls")
want="11: --realm home send --from BALANCE --intent finding --text - peer.kelp01 quest.reef"
[ "$sent_as" = "$want" ] || fail "the finding wasn't sent as asked: $sent_as"
holds "$work/sent" "osprey runs at its provider and is on no list" "what was sent read"
holds "$told" osprey "the machine told wasn't kept by name"

# The hour after tells nobody again; a second machine due is told alone.
finds osprey osprey
"${asked[@]}" >/dev/null || fail "the hour after a finding failed"
[ ! -e "$work/sent" ] || fail "a finding was told a second hour"
finds 'osprey skiff' 'osprey skiff'
"${asked[@]}" >/dev/null || fail "a second machine due failed"
holds "$work/sent" "skiff runs at its provider and is on no list" \
	"the second machine wasn't told alone"
holds "$told" "osprey skiff" "both weren't kept as told"

# A machine that left the list is let go, so one that comes back is told
# again.
finds skiff skiff
"${asked[@]}" >/dev/null || fail "an hour with one machine gone failed"
holds "$told" skiff "the machine gone was still kept as told"
finds 'osprey skiff' 'osprey skiff'
"${asked[@]}" >/dev/null || fail "a machine come back failed"
holds "$work/sent" "osprey runs at its provider and is on no list" \
	"a machine come back wasn't told again"
finds ''
"${asked[@]}" >/dev/null || fail "an hour with none on no list failed"
[ ! -e "$told" ] || fail "nothing on no list still kept a machine as told"

# A finding the node didn't send fails, isn't kept as told, and is tried
# again the next hour.
finds osprey osprey "$refused"
if "${asked[@]}" >/dev/null 2>"$work/why"; then
	fail "a finding the node refused ended well"
fi
grep -q "didn't send the finding of osprey" "$work/why" || fail "a refused finding wasn't said"
[ ! -e "$told" ] || fail "a refused finding was kept as told"
finds osprey osprey
"${asked[@]}" >/dev/null || fail "the hour after a refused finding failed"
[ -e "$work/sent" ] || fail "a refused finding wasn't tried again"
rm -f "$told"

# With no group nothing is told, nor kept as told, and it ends well.
finds osprey osprey
said=$("${ungrouped[@]}") || fail "a finding with no group to tell failed"
[ "$said" = "the provider reads 1 running, the book names 0" ] || fail "no group printed: $said"
holds "$work/calls" "7: --realm home balance --provider /bin/cell -o json" "no group asked"
[ ! -e "$told" ] || fail "a finding told to nobody was kept as told"

# A read that failed ends as mycelium did, telling and keeping nothing.
standin "" "" 3
ended=0
"${asked[@]}" >/dev/null 2>&1 || ended=$?
[ "$ended" -eq 3 ] || fail "a read that failed ended $ended, not as mycelium did"
calls=$(wc -l <"$work/calls")
[ "$calls" -eq 1 ] || fail "a read that failed still sent"
[ ! -e "$told" ] || fail "a read that failed kept a machine as told"

# Asked with fewer words than its usage, or with no program after `--`,
# it ends 64, having read nothing.
finds osprey
wrongly() {
	local ended=0
	"$@" 2>"$work/why" || ended=$?
	[ "$ended" -eq 64 ] || fail "asked with $(($# - 1)) words it ended $ended, not 64"
	grep -q 'MYCELIUM REALM FROM \[GROUP...\] -- PROGRAM...' "$work/why" ||
		fail "asked with $(($# - 1)) words it didn't say its usage"
	[ ! -e "$work/calls" ] || fail "asked with $(($# - 1)) words it still ran mycelium"
}
wrongly "${asked[@]:0:4}"
wrongly "${asked[@]:0:6}"
wrongly "${asked[@]:0:5}" --
