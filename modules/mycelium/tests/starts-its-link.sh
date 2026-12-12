#!/usr/bin/env bash
# Holds starts-its-link.sh to what mycelium's PROTOCOL.md asks of a unit
# that starts a node: the build its link names or its own, a start on a
# build on trial counted before anything starts, a second start pointed
# back, and the node told so with its own build and its take key.
#
# Usage: tests/starts-its-link.sh STARTS-ITS-LINK
#
# Each build here is a stand-in folder whose bin/mycelium writes what it
# was started as, and with what, to a file the case reads. Long because
# its cases share the one store of stand-in builds, and the helpers
# that start a node and read what it was told, made once at its top.
set -euo pipefail

starts=$1
work=$(mktemp -d)
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
# The builds are entries of a store of the test's own, named as nix
# names them, a 32-letter hash and a dash before the name, and the
# script is told it is the store.
store=$work/store
export STARTS_ITS_LINK_STORE=$store
hash=$(printf '%032d' 0)
own=$store/${hash//0/a}-own
taken=$store/${hash//0/b}-taken
before=$store/${hash//0/c}-before
older=$store/${hash//0/d}-older
gone=$store/${hash//0/f}-gone

fail() {
	echo "starts-its-link: $*" >&2
	exit 1
}

# A stand-in build at $1, whose program records how it was started,
# opening with the name after the hash of the build it was run as, so a
# case sees which path ran, not only which file.
build() {
	mkdir -p "$1/bin"
	cat >"$1/bin/mycelium" <<EOF
#!$BASH
as=\${0%/bin/mycelium}
printf '%s\n' "\${as##*-} \$* counted=\${MYCELIUM_START_COUNTED-unset} own=\${MYCELIUM_OWN_BUILD-unset} key=\${MYCELIUM_TAKE_KEY-unset} also=\${MYCELIUM_TAKE_KEY_ALSO-unset}" >"$work/ran"
EOF
	chmod +x "$1/bin/mycelium"
}

build "$own"
build "$taken"
build "$before"
# A folder outside the store that holds a program as a build would.
build "$work/elsewhere-elsewhere"

# Starts a node of the state folder as the case left it, with the key
# given, and says what ran.
start() {
	local key=$1
	"$starts" "$work/state" "$own" "$key" -- --realm here node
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
[ "$ran" = "own --realm here node counted=1 own=$own key=cache-1:key= also=" ] ||
	fail "with no link it ran: $ran"

# No key: told none, as a variable set to nothing.
fresh
ran=$(start "")
[ "$ran" = "own --realm here node counted=1 own=$own key= also=" ] ||
	fail "with no key it ran: $ran"

# More keys than one: the first as the key a build that knows one key
# reads, and the rest as the words of a variable of their own, which
# such a build reads past. Whatever the service manager's environment
# names for either is written over, an empty word as much as a key.
fresh
ran=$(MYCELIUM_TAKE_KEY=stray-1:key= MYCELIUM_TAKE_KEY_ALSO=stray-2:key= \
	start "cache-1:key= cache-2:key= cache-3:key=")
[ "$ran" = "own --realm here node counted=1 own=$own key=cache-1:key= also=cache-2:key= cache-3:key=" ] ||
	fail "with three keys it ran: $ran"
fresh
ran=$(MYCELIUM_TAKE_KEY_ALSO=stray-2:key= start "cache-1:key=")
[ "$ran" = "own --realm here node counted=1 own=$own key=cache-1:key= also=" ] ||
	fail "with one key and another in its environment it ran: $ran"

# Keys beside no first are none, as the unit refuses them before any
# start: a node with no first key takes no build.
fresh
ran=$(start " cache-2:key=")
[ "$ran" = "own --realm here node counted=1 own=$own key= also=" ] ||
	fail "with keys beside no first it ran: $ran"

# And with no key given, a key the service manager's environment
# names is written over by none: the one stray that would have a node
# that takes nothing take.
fresh
ran=$(MYCELIUM_TAKE_KEY=stray-1:key= MYCELIUM_TAKE_KEY_ALSO=stray-2:key= start "")
[ "$ran" = "own --realm here node counted=1 own=$own key= also=" ] ||
	fail "with no key and two in its environment it ran: $ran"

# From here to the cases of a node given no key, each node is one that
# takes builds, so each is started with a key: given none, it starts as
# its own build whatever its link names.
takes=cache-1:key=

# A link to a build: that build.
fresh
ln -s "$taken" "$links/mycelium"
ran=$(start "$takes")
[[ $ran == "taken "* ]] || fail "with a link to a build it ran: $ran"

# A link to a build that's gone: its own, rather than nothing, and the
# journal told so and which build started.
fresh
ln -s "$gone" "$links/mycelium"
ran=$(start "$takes")
[[ $ran == "own "* ]] || fail "with a link to a build that's gone it ran: $ran"
said=$("$starts" "$work/state" "$own" "$takes" -- node 2>&1 >/dev/null)
[[ $said == *"names $gone, which is no build"* ]] ||
	fail "a link to a build that's gone went unsaid: $said"
[[ $said == *"starts $own/bin/mycelium"* ]] ||
	fail "the journal wasn't told which build started: $said"

# A link named from where it stands rather than the root: no build, even
# where the unit's working folder holds one of that name.
fresh
ln -s "${taken##*/}" "$links/mycelium"
ran=$(cd "$store" && start "$takes")
[[ $ran == "own "* ]] || fail "with a relative link it ran: $ran"

# A link to a folder outside the store: no build, however it looks, since
# no take signed what it holds.
fresh
ln -s "$work/elsewhere-elsewhere" "$links/mycelium"
ran=$(start "$takes" 2>/dev/null)
[[ $ran == "own "* ]] || fail "with a link outside the store it ran: $ran"

# A link to a folder in the store that isn't one of its entries, below
# one or named with no hash: no build, since only an entry is what nix
# built and a take signed.
build "$taken/inner"
build "$store/no-hash"
for not_an_entry in "$taken/inner" "$store/no-hash"; do
	fresh
	ln -s "$not_an_entry" "$links/mycelium"
	ran=$(start "$takes" 2>/dev/null)
	[[ $ran == "own "* ]] || fail "with a link to $not_an_entry it ran: $ran"
done

# An entry of the store that is itself a link leading out of it: no
# build, since any account can build one, and what it leads to could be
# anything.
escape=$store/${hash//0/e}-escape
ln -s "$work/elsewhere-elsewhere" "$escape"
fresh
ln -s "$escape" "$links/mycelium"
ran=$(start "$takes" 2>/dev/null)
[[ $ran == "own "* ]] || fail "with a link to a store entry leading out of the store it ran: $ran"

# An entry of the store whose program is a link leading out of it: no
# build, since the program is followed to where it ends.
leads_out=$store/$hash-leads-out
mkdir -p "$leads_out/bin"
ln -s "$work/elsewhere-elsewhere/bin/mycelium" "$leads_out/bin/mycelium"
fresh
ln -s "$leads_out" "$links/mycelium"
ran=$(start "$takes" 2>/dev/null)
[[ $ran == "own "* ]] || fail "with a store entry whose program leads out of the store it ran: $ran"

# An entry of the store whose program leads to another entry's: that
# program, run where it ends, so the start names the entry it ends in.
leads_on=$store/${hash//0/a}-leads-on
mkdir -p "$leads_on/bin"
ln -s "$taken/bin/mycelium" "$leads_on/bin/mycelium"
fresh
ln -s "$leads_on" "$links/mycelium"
said=$("$starts" "$work/state" "$own" "$takes" -- node 2>&1 >/dev/null)
ran=$(cat "$work/ran")
[[ $ran == "taken "* ]] || fail "with a store entry whose program leads to another entry's it ran: $ran"
taken_real=$(realpath "$taken")
[[ $said == *"starts $taken_real/bin/mycelium"* ]] ||
	fail "a program leading to another entry's didn't start where it ends: $said"

# An entry of the store whose program leads out of it and back in: what
# runs is where it ended when judged, so a hop outside the store that
# changes after the check can't swap the program.
out_and_back=$store/${hash//0/b}-out-and-back
mkdir -p "$out_and_back/bin" "$work/hop"
ln -s "$taken/bin/mycelium" "$work/hop/mycelium"
ln -s "$work/hop/mycelium" "$out_and_back/bin/mycelium"
fresh
ln -s "$out_and_back" "$links/mycelium"
said=$("$starts" "$work/state" "$own" "$takes" -- node 2>&1 >/dev/null)
[[ $said == *"starts $taken_real/bin/mycelium"* ]] ||
	fail "a program going out of the store and back started by its hops: $said"

# An entry of the store whose program is a folder: no build, so the
# node starts as its own rather than not at all.
folder=$store/${hash//0/c}-folder
mkdir -p "$folder/bin/mycelium"
fresh
ln -s "$folder" "$links/mycelium"
"$starts" "$work/state" "$own" "$takes" -- --realm here node 2>/dev/null ||
	fail "with a store entry whose program is a folder, no node started"
ran=$(cat "$work/ran")
[[ $ran == "own "* ]] || fail "with a store entry whose program is a folder it ran: $ran"

# An entry of the store whose program can't be run: no build, so the
# node starts as its own rather than not at all.
unrun=$store/$hash-unrun
build "$unrun"
chmod a-x "$unrun/bin/mycelium"
fresh
ln -s "$unrun" "$links/mycelium"
"$starts" "$work/state" "$own" "$takes" -- --realm here node 2>/dev/null ||
	fail "with a store entry whose program can't be run, no node started"
ran=$(cat "$work/ran")
[[ $ran == "own "* ]] || fail "with a store entry whose program can't be run it ran: $ran"

# A second start on trial whose build before is outside the store: the
# store rule holds for the point-back too, so its own build runs and
# the link goes, rather than what mycelium.was names.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$work/elsewhere-elsewhere" "$links/mycelium.was"
: >"$links/mycelium.started"
ran=$(start "$takes" 2>/dev/null)
[[ $ran == "own "* ]] || fail "pointing back to a build outside the store ran: $ran"
[ ! -L "$links/mycelium" ] || fail "pointing back to a build outside the store left the link"

# The first start on trial: counted, and the build on trial runs. The
# word that it was to go onward is its own and stays, for the node it
# starts to read.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$before" "$links/mycelium.was"
ln -s "$taken" "$links/mycelium.onward"
ran=$(start "$takes")
[[ $ran == "taken "*" counted=1 "* ]] || fail "the first start on trial ran: $ran"
[ -e "$links/mycelium.started" ] || fail "the first start on trial wasn't counted"
[ -L "$links/mycelium.was" ] || fail "the first start on trial ended its trial"
word=$(readlink "$links/mycelium.onward" || true)
[ "$word" = "$taken" ] || fail "the first start on trial took away its word"

# The second start on trial: pointed back before anything starts, with
# the root of the build gone back to kept, so nothing collects it. The
# word that the build on trial was to go onward goes with its trial: the
# node gone back to may be from before the word and would leave it
# standing for a later take of that build.
ln -s "$before" "$links/mycelium.before"
ran=$(start "$takes")
[[ $ran == "before "* ]] || fail "the second start on trial ran: $ran"
now=$(readlink "$links/mycelium" || true)
[ "$now" = "$before" ] ||
	fail "the second start on trial left the link at $now"
back=$(readlink "$links/mycelium.pointed-back" || true)
[ "$back" = "$taken" ] ||
	fail "the second start on trial left no word of the build it pointed back from"
for left in mycelium.was mycelium.started mycelium.onward; do
	[ ! -e "$links/$left" ] && [ ! -L "$links/$left" ] ||
		fail "the second start on trial left $left"
done
kept=$(readlink "$links/mycelium.before" || true)
[ "$kept" = "$before" ] ||
	fail "the second start on trial let go of the root of the build it went back to"

# A count that is a link, which no node lays, is no count, whether it
# names nothing, a file or a folder: it is taken away and said with
# what it named, the only word of who laid it, the start is counted
# as a first one in a file of its own, and nothing is written through
# the link to wherever it named. So a build is never pointed back
# unstarted.
echo kept >"$work/named-file"
mkdir -p "$work/named-folder"
for named in "$work/through" "$work/named-file" "$work/named-folder"; do
	fresh
	ln -s "$taken" "$links/mycelium"
	ln -s "$before" "$links/mycelium.was"
	ln -s "$named" "$links/mycelium.started"
	said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
		fail "a count that is a link to $named started no node"
	ran=$(cat "$work/ran")
	[[ $ran == "taken "*" counted=1 "* ]] ||
		fail "with a count that is a link to $named it ran: $ran"
	[ -f "$links/mycelium.started" ] && [ ! -L "$links/mycelium.started" ] ||
		fail "a first start over a count that was a link to $named left no count of its own"
	[[ $said == *"a count that is a link, naming $named, is taken away"* ]] ||
		fail "a count that was a link to $named went unsaid: $said"
done
[ ! -e "$work/through" ] || fail "a count that is a link was written through"
held=$(cat "$work/named-file")
[ "$held" = kept ] || fail "a count that is a link to a file was written through: $held"

# Whatever else stands where the count goes is a count, as the node
# reads it, which asks only whether something stands there. A folder
# or a pipe is never opened to find out: a pipe would hold the start
# for as long as nothing read it.
for stands in folder pipe; do
	fresh
	ln -s "$taken" "$links/mycelium"
	ln -s "$before" "$links/mycelium.was"
	if [ "$stands" = folder ]; then
		mkdir "$links/mycelium.started"
	else
		mkfifo "$links/mycelium.started"
	fi
	said=$(timeout 30 "$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
		fail "a $stands where the count goes started no node, or held its start"
	ran=$(cat "$work/ran")
	[[ $ran == "before "* ]] || fail "with a $stands where the count goes it ran: $ran"
	[[ $said == *"a build on trial started twice, so the link points back from $taken"* ]] ||
		fail "a point-back over a $stands where the count goes went unsaid: $said"
done

# A link the script can't take away is no count either, whatever it
# names, and is never written through or so much as opened, which a
# pipe it named would hold: the count is made only where nothing
# stands. It holds whoever runs this but root, whom a folder's mode
# doesn't stop.
runs_as=$(id -u)
if [ "$runs_as" != 0 ]; then
	mkfifo "$work/named-pipe"
	for named in "$work/through" "$work/named-file" "$work/named-pipe"; do
		fresh
		ln -s "$taken" "$links/mycelium"
		ln -s "$before" "$links/mycelium.was"
		ln -s "$named" "$links/mycelium.started"
		chmod a-w "$links"
		said=$(timeout 30 "$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) || {
			chmod u+w "$links"
			fail "a count that is a link to $named it can't take away started no node, or held it"
		}
		chmod u+w "$links"
		ran=$(cat "$work/ran")
		[[ $ran == "taken "* && $ran != *" counted=1 "* ]] ||
			fail "with a count that is a link to $named it can't take away it ran: $ran"
		[[ $said == *"couldn't take away a count that is a link, naming $named"* ]] ||
			fail "a count that is a link to $named it can't take away went unsaid: $said"
		[[ $said == *"couldn't count a start on trial, so the node counts it itself"* ]] ||
			fail "a start not counted past a link to $named went unsaid: $said"
	done
	[ ! -e "$work/through" ] || fail "a count it couldn't take away was written through"
	held=$(cat "$work/named-file")
	[ "$held" = kept ] || fail "a count it couldn't take away was written through: $held"
fi

# What the link named is said plain as it points back too: a byte
# that steers a terminal as much as one that ends a line, and every
# byte past plain text with them, since a terminal reading UTF-8
# takes two of those as one that steers it. The same goes in a locale
# that reads text as more than bytes as in one that doesn't.
# The second target is text whole in the locale that reads more than
# bytes, so it is said plain only where the line is read as bytes.
targets=($'z\xff\xc2\x9b2J\n<2>forged\e[2J' $'caf\xc3\xa9\xc2\x9b2J')
plain=('z???2J?<2>forged?[2J' 'caf????2J')
for locale in C C.UTF-8; do
	for each in 0 1; do
		fresh
		ln -s "${targets[each]}" "$links/mycelium"
		ln -s "$before" "$links/mycelium.was"
		: >"$links/mycelium.started"
		said=$(LC_ALL=$locale "$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
			fail "a point-back from a link naming a line of its own started no node"
		[[ $said != *$'\n<2>'* && $said != *$'\e'* && $said != *$'\x9b'* ]] ||
			fail "under $locale a link's target reached the journal as it stood: $said"
		[[ $said == *"the link points back from ${plain[each]}"* ]] ||
			fail "under $locale a point-back from a link naming a line went unsaid: $said"
	done
done

# A second start on trial over no build to go back to: the link goes,
# and so does the root before, which names no build to go back to.
fresh
ln -s "$taken" "$links/mycelium"
ln -s none "$links/mycelium.was"
ln -s "$older" "$links/mycelium.before"
# A word that names another build than the one on trial goes too.
ln -s "$older" "$links/mycelium.onward"
: >"$links/mycelium.started"
ran=$(start "$takes")
[[ $ran == "own "* ]] || fail "pointing back to none ran: $ran"
[ ! -L "$links/mycelium" ] || fail "pointing back to none left the link"
[ ! -L "$links/mycelium.onward" ] || fail "pointing back to none left a word of another build"
back=$(readlink "$links/mycelium.pointed-back" || true)
[ "$back" = "$taken" ] ||
	fail "pointing back to none left no word of the build it pointed back from"
[ ! -L "$links/mycelium.before" ] || fail "pointing back to none left the root before"

# A second start on trial whose build before is gone: the link goes, the
# word of the build it pointed back from stays, and the root before goes.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$gone" "$links/mycelium.was"
ln -s "$older" "$links/mycelium.before"
: >"$links/mycelium.started"
ran=$(start "$takes")
[[ $ran == "own "* ]] || fail "pointing back to a gone build ran: $ran"
[ ! -L "$links/mycelium" ] || fail "pointing back to a gone build left the link"
back=$(readlink "$links/mycelium.pointed-back" || true)
[ "$back" = "$taken" ] ||
	fail "pointing back to a gone build left no word of the build it pointed back from"
[ ! -L "$links/mycelium.before" ] || fail "pointing back to a gone build left the root before"

# A point-back cut short after the link moved: ended, keeping the word
# it gave of the build it came from before the link moved, and never
# naming the build it went back to as that one.
fresh
ln -s "$before" "$links/mycelium"
ln -s "$before" "$links/mycelium.was"
ln -s "$taken" "$links/mycelium.pointed-back"
: >"$links/mycelium.started"
ran=$(start "$takes")
[[ $ran == "before "* ]] || fail "ending a point-back cut short ran: $ran"
back=$(readlink "$links/mycelium.pointed-back" || true)
[ "$back" = "$taken" ] ||
	fail "ending a point-back cut short left pointed-back naming $back"
[ ! -L "$links/mycelium.was" ] || fail "ending a point-back cut short left its trial"

# A second start on trial with no link: the link is made to name the
# build before, and no build is said to be pointed back from.
fresh
ln -s "$before" "$links/mycelium.was"
: >"$links/mycelium.started"
ran=$(start "$takes")
[[ $ran == "before "* ]] || fail "pointing back with no link ran: $ran"
now=$(readlink "$links/mycelium" || true)
[ "$now" = "$before" ] || fail "pointing back with no link left the link at $now"
[ ! -L "$links/mycelium.pointed-back" ] ||
	fail "pointing back with no link named a build it pointed back from"

# A point-back that can't move the link: the build before runs all the
# same, told no count, and the trial stands with the link as it was, so
# the next start points back again.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$before" "$links/mycelium.was"
: >"$links/mycelium.started"
chmod a-w "$links"
# The node still starts here, so the script's journal is read from its
# error output, and a failure to start is this case's own fail line.
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a point-back that couldn't move the link started no node"
ran=$(cat "$work/ran")
chmod u+w "$links"
[[ $ran == "before "*" counted=unset "* ]] ||
	fail "a point-back that couldn't move the link ran: $ran"
for kept in mycelium.was mycelium.started; do
	[ -e "$links/$kept" ] || [ -L "$links/$kept" ] ||
		fail "a point-back that couldn't move the link ended its trial: $kept is gone"
done
now=$(readlink "$links/mycelium" || true)
[ "$now" = "$taken" ] || fail "a point-back that couldn't move the link moved it to $now"
[[ $said == *"its trial stands"* ]] ||
	fail "a point-back that couldn't move the link went unsaid: $said"

# A point-back that says so but then can't move the link, as where the
# sibling it moves over the link is a folder: the word that it pointed
# back goes again, since a node reading it lets go of the root of the
# build the link still names.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$before" "$links/mycelium.was"
ln -s "$taken" "$links/mycelium.onward"
: >"$links/mycelium.started"
mkdir -p "$links/.mycelium.new/full"
ran=$(start "$takes" 2>/dev/null)
[[ $ran == "before "*" counted=unset "* ]] ||
	fail "a point-back whose link wouldn't move ran: $ran"
# Its trial stands, so the word of that trial does.
[ -L "$links/mycelium.onward" ] ||
	fail "a point-back whose link wouldn't move took the word of a trial that stands"
now=$(readlink "$links/mycelium" || true)
[ "$now" = "$taken" ] || fail "a point-back whose link wouldn't move left it at $now"
[ ! -L "$links/mycelium.pointed-back" ] ||
	fail "a point-back whose link wouldn't move still said it pointed back"
[ -L "$links/mycelium.was" ] || fail "a point-back whose link wouldn't move ended its trial"

# A point-back cut short after the link moved, whose retry can't move the
# link again: the word it gave of the build it came from stays, as the
# only word of it, since the link no longer names that build.
fresh
ln -s "$before" "$links/mycelium"
ln -s "$before" "$links/mycelium.was"
ln -s "$taken" "$links/mycelium.pointed-back"
: >"$links/mycelium.started"
mkdir -p "$links/.mycelium.new/full"
ran=$(start "$takes" 2>/dev/null)
[[ $ran == "before "*" counted=unset "* ]] ||
	fail "a retried point-back cut short whose link wouldn't move ran: $ran"
back=$(readlink "$links/mycelium.pointed-back" || true)
[ "$back" = "$taken" ] ||
	fail "a retried point-back cut short whose link wouldn't move lost the word of the build it came from"

# A point-back over no build to go back to whose link won't go, here a
# folder in its place that names no build: the root before stays, since
# the trial isn't over, and so does the trial.
fresh
mkdir "$links/mycelium"
ln -s none "$links/mycelium.was"
ln -s "$older" "$links/mycelium.before"
: >"$links/mycelium.started"
ran=$(start "$takes" 2>/dev/null)
[[ $ran == "own "*" counted=unset "* ]] ||
	fail "a point-back to none that couldn't remove the link ran: $ran"
[ -L "$links/mycelium.before" ] ||
	fail "a point-back to none that couldn't remove the link let go of the root before"
[ -L "$links/mycelium.was" ] ||
	fail "a point-back to none that couldn't remove the link ended its trial"

# A point-back that can't take the word away, here a folder in its
# place: said, and the link points back and the node starts all the
# same, since a node kept down could be mended by no take.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$before" "$links/mycelium.was"
: >"$links/mycelium.started"
mkdir -p "$links/mycelium.onward/full"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a point-back that couldn't take the word away started no node"
ran=$(cat "$work/ran")
[[ $ran == "before "*" counted=1 "* ]] ||
	fail "a point-back that couldn't take the word away ran: $ran"
[[ $said == *"couldn't take away the word that the build was to go onward"* ]] ||
	fail "a point-back that couldn't take the word away went unsaid: $said"
[ ! -L "$links/mycelium.was" ] ||
	fail "a point-back that couldn't take the word away left its trial"

# A count left with no trial: taken away, so the next take's first
# start isn't pointed back.
fresh
ln -s "$taken" "$links/mycelium"
: >"$links/mycelium.started"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a count left with no trial started no node"
ran=$(cat "$work/ran")
[[ $ran == "taken "* ]] || fail "with a count left over it ran: $ran"
[ ! -e "$links/mycelium.started" ] || fail "a count left with no trial stayed"
[[ $said == *"a count left with no trial is taken away"* ]] ||
	fail "a count taken away with no trial went unsaid: $said"

# A word left with no trial, by a node from before the word or a hand
# going back: taken away, so a later take of the build it names isn't
# read as asking a passing it never asked.
fresh
ln -s "$before" "$links/mycelium"
ln -s "$taken" "$links/mycelium.onward"
ran=$(start "$takes")
[[ $ran == "before "* ]] || fail "with a word left over it ran: $ran"
[ ! -L "$links/mycelium.onward" ] || fail "a word left with no trial stayed"

# And so is one that names the very build the link does, as a trial
# that passed on a node from before the word leaves it. The journal
# says the word went and what it named, since taking it changes what
# a later take would do.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$taken" "$links/mycelium.onward"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a word of the link's own build left with no trial started no node"
[ ! -L "$links/mycelium.onward" ] ||
	fail "a word of the link's own build left with no trial stayed"
[[ $said == *"a word left with no trial, naming $taken, is taken away"* ]] ||
	fail "a word taken away with no trial went unsaid: $said"

# A word naming a build that's gone, as a hand going back under the
# help before this script leaves once the build is collected: taken
# away and said all the same, since a later take of that build would
# bring the path back under it.
fresh
ln -s "$before" "$links/mycelium"
ln -s "$gone" "$links/mycelium.onward"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a word of a build that's gone left with no trial started no node"
[ ! -L "$links/mycelium.onward" ] ||
	fail "a word of a build that's gone left with no trial stayed"
[[ $said == *"a word left with no trial, naming $gone, is taken away"* ]] ||
	fail "a word of a build that's gone taken away went unsaid: $said"

# A word names what whoever laid it chose, and the journal reads a
# line's opening for its level and its unit: what it named is said
# with no byte that ends a line, so it writes no line of its own.
fresh
ln -s "$before" "$links/mycelium"
ln -s $'x\n<2>starts-its-link: starts forged' "$links/mycelium.onward"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a word naming a line of its own started no node"
[[ $said != *$'\n<2>'* ]] ||
	fail "a word's target wrote a line of its own in the journal: $said"
[[ $said == *"naming x?<2>starts-its-link: starts forged, is taken away"* ]] ||
	fail "a word naming a line of its own went unsaid: $said"

# And so is a link that names no build.
fresh
ln -s $'y\n<2>starts-its-link: starts forged' "$links/mycelium"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a link naming a line of its own started no node"
[[ $said != *$'\n<2>'* ]] ||
	fail "a link's target wrote a line of its own in the journal: $said"
[[ $said == *"links/mycelium names y?<2>starts-its-link: starts forged, which is no build"* ]] ||
	fail "a link naming a line of its own went unsaid: $said"

# A start with nothing left over says only what it starts.
fresh
ln -s "$taken" "$links/mycelium"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a start with nothing left over started no node"
[[ $said == "starts-its-link: starts "* ]] && [[ $said != *$'\n'* ]] ||
	fail "a start with nothing left over said more than what it starts: $said"

# One that can't be taken away, here a folder in its place: said, and
# the node starts all the same.
fresh
ln -s "$before" "$links/mycelium"
mkdir -p "$links/mycelium.onward/full"
said=$("$starts" "$work/state" "$own" "$takes" -- --realm here node 2>&1 >/dev/null) ||
	fail "a word left with no trial that wouldn't go started no node"
ran=$(cat "$work/ran")
[[ $ran == "before "* ]] || fail "with a word that wouldn't go it ran: $ran"
[[ $said == *"couldn't take away a word left with no trial"* ]] ||
	fail "a word left with no trial that wouldn't go went unsaid: $said"

# A first start: no state folder at all, so its own build, told so.
rm -rf "$work/state" "$work/ran"
ran=$(start "")
[ "$ran" = "own --realm here node counted=1 own=$own key= also=" ] ||
	fail "with no state folder it ran: $ran"

# A start on trial it can't count: the node starts all the same, not
# told the start was counted, so it counts it itself.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$before" "$links/mycelium.was"
chmod a-w "$links"
ran=$(start "$takes" 2>/dev/null)
chmod u+w "$links"
[[ $ran == "taken "*" counted=unset "* ]] || fail "a start it couldn't count ran: $ran"

# Words not split by a separator: refused, rather than read as words.
fresh
code=0
"$starts" "$work/state" "$own" "" --realm here 2>/dev/null || code=$?
[ "$code" = 64 ] || fail "words without -- ended $code, not 64 for asked wrongly"

# Its help: its name first, and nothing started.
fresh
help=$("$starts" --help)
[[ $help == "starts-its-link "* ]] || fail "its help opened: ${help%%$'\n'*}"
# Going back by hand takes the word away too, where it would else
# stand until the next start with no trial.
for file in mycelium.was mycelium.started mycelium.linked "mycelium.onward," \
	mycelium.onward-to mycelium.unproved mycelium.pointed-back mycelium.taken mycelium.before; do
	[[ $help == *"$file"* ]] ||
		fail "its help names no $file to remove in going back by hand"
done
[[ $help == *"a start given a key again goes by it"* ]] ||
	fail "its help doesn't say a key given again starts what the link names"
[ ! -e "$work/ran" ] || fail "asking for its help started a node"

# A stand-in build named $1 that answers `node --help` with $2, as a
# build says what a node takes, and ends that 0 unless $3 says
# otherwise; one told to end 124 never answers, and waits to be
# stopped. Started as anything else it records its name and words.
listing() {
	mkdir -p "$store/$hash-$1/bin"
	cat >"$store/$hash-$1/bin/mycelium" <<EOF
#!$BASH
if [ "\$*" = "node --help" ]; then
	if [ ${3-0} = 124 ]; then exec sleep 600; fi
	printf '%s\n' '$2'
	exit ${3-0}
fi
printf '%s\n' "$1 \$*" >"$work/ran"
EOF
	chmod +x "$store/$hash-$1/bin/mycelium"
}
# Starts a node told where the here mark is, and says what ran; what
# the journal was told goes to the file `said`.
marked() {
	"$starts" "$work/state" "$own" "$takes" -- --realm here node --here-mark /a/mark --eases \
		2>"$work/said"
	cat "$work/ran"
}
listing knows '      --here-mark <FILE>
  -h, --help'
# A longer flag that opens the same is no word that it takes this one.
listing older '      --here-marks <FILE>
      --eases
  -h, --help'
listing silent ''
# Each of these lists no --here-mark as the script reads help, so a
# script that judged by it would leave the word out.
listing broken '      --eases
  -h, --help' 3
listing hung '' 124
listing styled "      $(printf '\033[1m--here-mark\033[0m <FILE>\n  -h, \033[1m--help\033[0m')"

# A linked build whose help lists the late word: told it.
fresh
ln -s "$store/$hash-knows" "$links/mycelium"
ran=$(marked)
[ "$ran" = "knows --realm here node --here-mark /a/mark --eases" ] ||
	fail "a linked build that lists --here-mark ran: $ran"

# A linked build from before the word: not told it or its value, the
# rest as given, and the journal told, since a node told a word it
# doesn't know ends before it does anything.
fresh
ln -s "$store/$hash-older" "$links/mycelium"
ran=$(marked)
[ "$ran" = "older --realm here node --eases" ] ||
	fail "a linked build from before --here-mark ran: $ran"
[[ $(<"$work/said") == *"takes no --here-mark, so it isn't told --here-mark /a/mark"* ]] ||
	fail "a word left unsaid went unsaid in the journal: $(<"$work/said")"

# The pair as the last two words, as a further realm's node is told
# it, and as the only words after the node's own.
for told in "--realm here node" "node"; do
	fresh
	ln -s "$store/$hash-older" "$links/mycelium"
	read -ra first <<<"$told"
	"$starts" "$work/state" "$own" "$takes" -- "${first[@]}" --here-mark /a/mark 2>/dev/null
	[ "$(<"$work/ran")" = "older $told" ] ||
		fail "a linked build from before the word, told it last, ran: $(<"$work/ran")"
done

# The word with no value after it is no pair to take away: it stands,
# for the node to say what is wrong with it.
fresh
ln -s "$store/$hash-older" "$links/mycelium"
"$starts" "$work/state" "$own" "$takes" -- node --here-mark 2>/dev/null
[ "$(<"$work/ran")" = "older node --here-mark" ] ||
	fail "a late word with no value ran: $(<"$work/ran")"

# A linked build whose help says nothing, ends badly, never ends or
# comes styled judges nothing: every word is said, as before, and the
# journal told. The one that never ends is stopped at ten seconds,
# which this case waits out.
for mute in silent broken hung styled; do
	fresh
	ln -s "$store/$hash-$mute" "$links/mycelium"
	ran=$(marked)
	[ "$ran" = "$mute --realm here node --here-mark /a/mark --eases" ] ||
		fail "a linked build whose help is $mute ran: $ran"
	[[ $(<"$work/said") == *"couldn't read what"*"takes, its help "*", so it is told every word"* ]] ||
		fail "help that is $mute went unsaid in the journal: $(<"$work/said")"
done

# The unit's own build is judged by its source, never asked: told the
# word, and nothing said of what it takes.
fresh
ran=$(marked)
[[ $ran == "own --realm here node --here-mark /a/mark --eases "* ]] ||
	fail "its own build, told the word, ran: $ran"
[[ $(<"$work/said") != *"takes"* ]] ||
	fail "its own build was asked what it takes: $(<"$work/said")"

# No late word among the words: a linked build isn't asked either.
fresh
ln -s "$store/$hash-silent" "$links/mycelium"
"$starts" "$work/state" "$own" "$takes" -- --realm here node 2>"$work/said"
[[ $(<"$work/said") != *"takes"* ]] ||
	fail "a linked build given no late word was asked what it takes: $(<"$work/said")"

# The networks a node guards are a late word too, said once for each: a
# linked build from before the word is told none of them, the rest as
# given, and the journal is told of each; one whose help lists the word
# is told each, in order.
listing guards '      --guards <NETWORK>
  -h, --help'
fresh
ln -s "$store/$hash-older" "$links/mycelium"
"$starts" "$work/state" "$own" "$takes" -- --realm here node --guards moor --eases --guards a.net_2 \
	2>"$work/said"
[ "$(<"$work/ran")" = "older --realm here node --eases" ] ||
	fail "a linked build from before --guards ran: $(<"$work/ran")"
for network in moor a.net_2; do
	[[ $(<"$work/said") == *"takes no --guards, so it isn't told --guards $network"* ]] ||
		fail "a network left unsaid went unsaid in the journal: $(<"$work/said")"
	[[ $(<"$work/said") == *"the network $network is guarded here only if that build holds it by itself"* ]] ||
		fail "the journal didn't say what a network left unsaid comes to: $(<"$work/said")"
done
# Both late words, as a unit that names a network gives them, to a
# build that knows the one and not the other: told the one it knows.
fresh
ln -s "$store/$hash-knows" "$links/mycelium"
"$starts" "$work/state" "$own" "$takes" -- --realm here node --here-mark /a/mark --guards moor --eases \
	2>"$work/said"
[ "$(<"$work/ran")" = "knows --realm here node --here-mark /a/mark --eases" ] ||
	fail "a linked build that lists --here-mark and no --guards ran: $(<"$work/ran")"
[[ $(<"$work/said") != *"isn't told --here-mark"* ]] ||
	fail "a word the linked build lists was said to go unsaid: $(<"$work/said")"
fresh
ln -s "$store/$hash-guards" "$links/mycelium"
"$starts" "$work/state" "$own" "$takes" -- --realm here node --guards moor --guards a.net_2 \
	2>"$work/said"
[ "$(<"$work/ran")" = "guards --realm here node --guards moor --guards a.net_2" ] ||
	fail "a linked build that lists --guards ran: $(<"$work/ran")"

# A node given no key takes no build, so it starts as its own whatever
# its link names, and the journal is told once that the link is set
# aside, that a start given a key again goes by it, and each file to
# remove to stay back, the node's own list when it lets a link go
# (mycelium's src/take/pointed.rs) and the roots last. Nothing there
# is moved.
fresh
ln -s "$taken" "$links/mycelium"
ln -s "$taken" "$links/mycelium.taken"
said=$("$starts" "$work/state" "$own" "" -- --realm here node 2>&1 >/dev/null) ||
	fail "a node given no key whose link names a build started no node"
ran=$(cat "$work/ran")
[ "$ran" = "own --realm here node counted=1 own=$own key= also=" ] ||
	fail "a node given no key whose link names a build ran: $ran"
[[ $said == *"gives this node no key, so it takes no build and starts as its own, setting aside links/mycelium, which names $taken; a start given a key again goes by that link, so to stay back remove first, from $links: mycelium, then mycelium.was, mycelium.started, mycelium.linked, mycelium.onward, mycelium.onward-to, mycelium.unproved and mycelium.pointed-back, and last mycelium.taken and mycelium.before, its roots"$'\n'* ]] ||
	fail "a taken build set aside by a node given no key wasn't said whole: $said"
lines=$(grep -c . <<<"$said")
[ "$lines" = 2 ] ||
	fail "a node given no key said more than its one line and what it starts: $said"
[[ $said == *"starts $own/bin/mycelium"* ]] ||
	fail "a node given no key wasn't said to start as its own: $said"
now=$(readlink "$links/mycelium" || true)
[ "$now" = "$taken" ] || fail "a node given no key had its link moved to $now"
[ -L "$links/mycelium.taken" ] || fail "a node given no key lost the root of the build it took"

# And so with a link that names no build, said as what it names.
fresh
ln -s "$gone" "$links/mycelium"
said=$("$starts" "$work/state" "$own" "" -- node 2>&1 >/dev/null) ||
	fail "a node given no key whose link names no build started no node"
[[ $said == *"setting aside links/mycelium, which names $gone; "* ]] ||
	fail "a link naming no build, left by a node given no key, went unsaid: $said"

# A link that names the unit's own build is nothing to stay back from:
# only what it starts is said.
fresh
ln -s "$own" "$links/mycelium"
said=$("$starts" "$work/state" "$own" "" -- node 2>&1 >/dev/null) ||
	fail "a node given no key whose link names its own build started no node"
[ "$said" = "starts-its-link: starts $own/bin/mycelium" ] ||
	fail "a node given no key whose link names its own build said: $said"

# A trial left beside the link, on its first start or its second, is
# the node's to settle: this counts nothing and points nothing back,
# and tells the node no count, so the node, which isn't the build on
# trial, points the link back itself. A count the service manager's
# environment names is no count told either.
[ -x "$before/bin/mycelium" ] ||
	fail "the build before, which the trial's record names, is no build here: $before"
for second in 0 1; do
	fresh
	ln -s "$taken" "$links/mycelium"
	ln -s "$before" "$links/mycelium.was"
	if [ "$second" = 1 ]; then : >"$links/mycelium.started"; fi
	ran=$(MYCELIUM_START_COUNTED=1 start "" 2>"$work/said")
	[[ $(<"$work/said") == *"setting aside links/mycelium, which names $taken; "* ]] ||
		fail "a trial's link set aside went unsaid (second start: $second): $(<"$work/said")"
	lines=$(grep -c . "$work/said" || true)
	[ "$lines" = 2 ] ||
		fail "more was said of a trial left than its link and what starts: $(<"$work/said")"
	was=$(readlink "$links/mycelium.was" || true)
	[ "$was" = "$before" ] ||
		fail "a node given no key had its trial's record moved to $was (second start: $second)"
	[[ $ran == "own "*" counted=unset "* ]] ||
		fail "a node given no key with a trial left (second start: $second) ran: $ran"
	now=$(readlink "$links/mycelium" || true)
	[ "$now" = "$taken" ] ||
		fail "a node given no key had its trial's link moved to $now (second start: $second)"
	[ -L "$links/mycelium.was" ] ||
		fail "a node given no key had its trial ended here (second start: $second)"
	if [ "$second" = 0 ]; then
		[ ! -e "$links/mycelium.started" ] ||
			fail "a node given no key had a start counted on a trial that isn't its build's"
	else
		[ -f "$links/mycelium.started" ] ||
			fail "a node given no key had its trial's count taken away"
	fi
	[ ! -L "$links/mycelium.pointed-back" ] ||
		fail "a node given no key was said to be pointed back (second start: $second)"
done

# What a trial left with none still goes, key or no key, so a take
# after a key is given again isn't pointed back on its first start.
fresh
ln -s "$taken" "$links/mycelium"
: >"$links/mycelium.started"
ran=$(start "" 2>"$work/said")
[[ $ran == "own "* ]] || fail "a node given no key with a count left over ran: $ran"
[[ $(<"$work/said") == *"left with no trial"*"is taken away"* ]] ||
	fail "a count swept where the node is given no key went unsaid: $(<"$work/said")"
[ ! -e "$links/mycelium.started" ] ||
	fail "a count left with no trial stayed where the node is given no key"

# Keys beside no first key are no key: the link's build isn't started.
fresh
ln -s "$taken" "$links/mycelium"
ran=$(start " cache-2:key=" 2>/dev/null)
[[ $ran == "own "*" key= also=" ]] ||
	fail "a node given keys beside no first, whose link names a build, ran: $ran"

# No link and no key: only what it starts is said.
fresh
said=$("$starts" "$work/state" "$own" "" -- node 2>&1 >/dev/null) ||
	fail "a node given no key and no link started no node"
[[ $said == "starts-its-link: starts $own/bin/mycelium" ]] ||
	fail "a node given no key and no link said more than what it starts: $said"

# Its help says a node given no key starts as its own.
[[ $help == *"or where KEYS"* ]] ||
	fail "its help doesn't say what a node given no key starts as"

echo "starts-its-link: every case held"
