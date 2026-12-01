#!/usr/bin/env bash
# Holds starts-its-link.sh to what mycelium's PROTOCOL.md asks of a unit
# that starts a node: the build its link names or its own, a start on a
# build on trial counted before anything starts, a second start pointed
# back, and the node told so with its own build and its take key.
#
# Usage: tests/starts-its-link.sh STARTS-ITS-LINK
#
# Each build here is a stand-in folder whose bin/mycelium writes what it
# was started as, and with what, to a file the case reads.
set -euo pipefail

starts=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

fail() {
	echo "starts-its-link: $*" >&2
	exit 1
}

# A stand-in build named $1, whose program records how it was started.
build() {
	mkdir -p "$work/$1/bin"
	cat >"$work/$1/bin/mycelium" <<EOF
#!$BASH
printf '%s\n' "$1 \$* counted=\${MYCELIUM_START_COUNTED-unset} own=\${MYCELIUM_OWN_BUILD-unset} key=\${MYCELIUM_TAKE_KEY-unset}" >"$work/ran"
EOF
	chmod +x "$work/$1/bin/mycelium"
}

build own
build taken
build before

# Starts a node of the state folder as the case left it, with the key
# given, and says what ran.
start() {
	local key=$1
	"$starts" "$work/state" "$work/own" "$key" -- --realm here node
	cat "$work/ran"
}

fresh() {
	rm -rf "$work/state" "$work/ran"
	mkdir -p "$work/state/links"
}

links=$work/state/links

# No link: the unit's own build, told its own build and the key.
fresh
ran=$(start "cache-1:key=")
[ "$ran" = "own --realm here node counted=1 own=$work/own key=cache-1:key=" ] ||
	fail "with no link it ran: $ran"

# No key: told none, as a variable set to nothing.
fresh
ran=$(start "")
[ "$ran" = "own --realm here node counted=1 own=$work/own key=" ] ||
	fail "with no key it ran: $ran"

# A link to a build: that build.
fresh
ln -s "$work/taken" "$links/mycelium"
ran=$(start "")
[[ $ran == "taken "* ]] || fail "with a link to a build it ran: $ran"

# A link to a build that's gone: its own, rather than nothing.
fresh
ln -s "$work/gone" "$links/mycelium"
ran=$(start "")
[[ $ran == "own "* ]] || fail "with a link to a build that's gone it ran: $ran"

# The first start on trial: counted, and the build on trial runs.
fresh
ln -s "$work/taken" "$links/mycelium"
ln -s "$work/before" "$links/mycelium.was"
ran=$(start "")
[[ $ran == "taken "* ]] || fail "the first start on trial ran: $ran"
[ -e "$links/mycelium.started" ] || fail "the first start on trial wasn't counted"
[ -L "$links/mycelium.was" ] || fail "the first start on trial ended its trial"

# The second start on trial: pointed back before anything starts, with
# the root of the build before let go.
ln -s "$work/before" "$links/mycelium.before"
ran=$(start "")
[[ $ran == "before "* ]] || fail "the second start on trial ran: $ran"
now=$(readlink "$links/mycelium")
[ "$now" = "$work/before" ] ||
	fail "the second start on trial left the link at $now"
back=$(readlink "$links/mycelium.pointed-back")
[ "$back" = "$work/taken" ] ||
	fail "the second start on trial left no word of the build it pointed back from"
for gone in mycelium.was mycelium.started mycelium.before; do
	[ ! -e "$links/$gone" ] && [ ! -L "$links/$gone" ] ||
		fail "the second start on trial left $gone"
done

# A second start on trial over no build to go back to: the link goes,
# and the unit's own build runs.
fresh
ln -s "$work/taken" "$links/mycelium"
ln -s none "$links/mycelium.was"
: >"$links/mycelium.started"
ran=$(start "")
[[ $ran == "own "* ]] || fail "pointing back to none ran: $ran"
[ ! -L "$links/mycelium" ] || fail "pointing back to none left the link"
back=$(readlink "$links/mycelium.pointed-back")
[ "$back" = "$work/taken" ] ||
	fail "pointing back to none left no word of the build it pointed back from"

# A second start on trial whose build before is gone: the link goes.
fresh
ln -s "$work/taken" "$links/mycelium"
ln -s "$work/gone" "$links/mycelium.was"
: >"$links/mycelium.started"
ran=$(start "")
[[ $ran == "own "* ]] || fail "pointing back to a gone build ran: $ran"
[ ! -L "$links/mycelium" ] || fail "pointing back to a gone build left the link"

# A point-back cut short after the link moved: ended, and the build it
# went back to isn't named as the one it came from.
fresh
ln -s "$work/before" "$links/mycelium"
ln -s "$work/before" "$links/mycelium.was"
: >"$links/mycelium.started"
ran=$(start "")
[[ $ran == "before "* ]] || fail "ending a point-back cut short ran: $ran"
[ ! -L "$links/mycelium.pointed-back" ] ||
	fail "ending a point-back cut short named the build it went back to"
[ ! -L "$links/mycelium.was" ] || fail "ending a point-back cut short left its trial"

# A count left with no trial: taken away, so the next take's first
# start isn't pointed back.
fresh
ln -s "$work/taken" "$links/mycelium"
: >"$links/mycelium.started"
ran=$(start "")
[[ $ran == "taken "* ]] || fail "with a count left over it ran: $ran"
[ ! -e "$links/mycelium.started" ] || fail "a count left with no trial stayed"

# A first start: no state folder at all, so its own build, told so.
rm -rf "$work/state" "$work/ran"
ran=$(start "")
[ "$ran" = "own --realm here node counted=1 own=$work/own key=" ] ||
	fail "with no state folder it ran: $ran"

# A start on trial it can't count: the node starts all the same, not
# told the start was counted, so it counts it itself.
fresh
ln -s "$work/taken" "$links/mycelium"
ln -s "$work/before" "$links/mycelium.was"
chmod a-w "$links"
ran=$(start "" 2>/dev/null)
chmod u+w "$links"
[[ $ran == "taken "*" counted=unset "* ]] || fail "a start it couldn't count ran: $ran"

# Words not split by a separator: refused, rather than read as words.
fresh
code=0
"$starts" "$work/state" "$work/own" "" --realm here 2>/dev/null || code=$?
[ "$code" = 64 ] || fail "words without -- ended $code, not 64 for asked wrongly"

# Its help: its name first, and nothing started.
fresh
help=$("$starts" --help)
[[ $help == "starts-its-link "* ]] || fail "its help opened: ${help%%$'\n'*}"
[ ! -e "$work/ran" ] || fail "asking for its help started a node"

echo "starts-its-link: every case held"
