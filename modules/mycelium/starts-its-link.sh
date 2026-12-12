#!/usr/bin/env bash
# Starts a Linux node as the build its own link names, as mycelium's
# PROTOCOL.md says a unit does once a node can take mycelium: the link
# `links/mycelium` in the node's state folder where it names a build, and
# the unit's own build otherwise.
#
# A node given no key takes no build, so a unit that gives none starts
# its own build whatever its link names. Before this it started the
# link's build all the same, so a machine whose keys were unset to go
# back from a take went on starting the build it took until a hand
# removed the link. A link such a unit leaves is set aside and never
# moved here, so a start given a key again goes by it: each start says
# so, with what to remove to stay back, unless the link names the
# unit's own build. A trial left beside it is neither counted nor
# pointed back here: the node this starts isn't the build on trial, so
# it points the link back and lets the trial's record go itself
# (mycelium's src/take/started.rs).
#
# Usage: starts-its-link.sh STATE OWN KEYS -- WORDS...
#
# STATE is the node's state folder, OWN the unit's own build (a store
# path holding bin/mycelium), KEYS the keys a take of mycelium must be
# signed by one of, each as nix writes a key it trusts, a space between
# them, or '' for none. The first is the one a build that knows one key
# takes by, and is '' before a space where there is none. WORDS are the
# node's words after its program.
#
# While a take's build is on trial (`links/mycelium.was` is there), this
# counts each start before anything starts, so even a build that dies at
# once is pointed back: the first start leaves `links/mycelium.started`,
# and a second finds it and points the link back at what `mycelium.was`
# names, or takes the link away where that names no build, leaving
# `links/mycelium.pointed-back` naming the build it pointed back from for
# the node it starts to say, and taking away `links/mycelium.onward`,
# the word that the build on trial was to go onward, which a node from
# before the word would leave. Where it can't move the link, the trial
# stands, so the next start points back again, and this one runs what it
# would have gone back to, with no count. It leaves no pointed-back where
# the link still names the build on trial, and keeps one where a
# point-back cut short had moved the link already, since that names the
# build gone back to. It tells the node a counted start with
# MYCELIUM_START_COUNTED, gives it its own build as MYCELIUM_OWN_BUILD,
# the first key as MYCELIUM_TAKE_KEY and the rest as the words of
# MYCELIUM_TAKE_KEY_ALSO; a build from before takes ignores all four,
# and a newer one starts itself again with each as its flag. The keys
# beside the first go in a variable of their own since a build that
# knows one key reads MYCELIUM_TAKE_KEY whole as that key: given two
# there it would take no build, and never the one that reads both.
#
# A count left with no trial, by a trial ended before it was cleared, is
# taken away, so the next take's first start isn't pointed back, and so
# is a word left with none, which a node lays only with its trial. What
# keeps the trial's files is done as well as it can be and the node
# starts all the same, since a node kept down could be mended by no
# take: a start it couldn't count isn't said to be counted, so the node
# counts it itself, as the protocol asks of a node started without the
# variable.
#
# The unit's words are judged by the source its own build was made
# from, and a build a link names may be from before one of them: a
# node told a word it doesn't know ends 64 before it does anything, and
# the unit starts it again for ever. So where the build about to start
# isn't the unit's own and the words hold one of the late ones (`late`
# below, each with the one value after it), that build is asked what a
# node takes, and a late word its help doesn't list goes unsaid, with
# its value, and the journal is told. Help that can't be read, or says
# nothing, judges nothing: every word is said, as before this.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
	cat <<'EOF'
starts-its-link  start a node as the build its link names

  Starts mycelium as the build links/mycelium in STATE
  names, or as OWN where it names none or where KEYS
  is '': a node given no key takes no build. A build
  on trial that starts twice is pointed back first. A
  linked build is told no late word, as --here-mark,
  that its node help doesn't list. The node's unit
  runs it. To go back from a take, unset the take
  keys, switch and start the node again: it starts
  as OWN while it is given no key. The link stays,
  and a start given a key again goes by it, so to
  stay back remove first, from links in STATE:
  mycelium, then mycelium.was, mycelium.started,
  mycelium.linked, mycelium.onward,
  mycelium.onward-to, mycelium.unproved and
  mycelium.pointed-back, and last mycelium.taken
  and mycelium.before, the roots of the taken build
  and the one before it.

USAGE
  starts-its-link STATE OWN KEYS -- WORDS...

EXAMPLES
  starts-its-link ~/.local/state/mycelium OWN '' -- node

EXIT
  64    asked wrongly: no -- after KEYS
  else  the node's own code
EOF
	exit 0
	;;
*) ;;
esac

state=${1-}
own=${2-}
keys=${3-}
# The first key, and the rest: what stands before the first space, and
# what stands after it.
key=${keys%% *}
also=
[ "$key" = "$keys" ] || also=${keys#* }
# Keys beside no first are none: a node with no first key takes no
# build, whatever build of mycelium reads the rest.
[ -n "$key" ] || also=
[ "${4-}" = -- ] || {
	echo "starts-its-link: asked wrongly: words go after STATE OWN KEYS and --" >&2
	echo "  usage: starts-its-link STATE OWN KEYS -- WORDS..." >&2
	exit 64
}
shift 4

links=$state/links
link=$links/mycelium

# What a link names, or nothing where it isn't one.
names() {
	readlink -- "$1" 2>/dev/null || true
}

# The store a build must be an entry of. The unit sets it, and only the
# script's tests name another, for builds of their own.
store=${STARTS_ITS_LINK_STORE:-/nix/store}
store_real=$(realpath -e -- "$store" 2>/dev/null || echo "$store")

# Whether a link's target is a build: an entry of the store, one name
# below it of a 32-letter hash, a dash and a name, with an executable
# bin/mycelium in it that ends in the store. The node checks that the
# take key signed a build before it points the link at it (mycelium's
# PROTOCOL.md), and whatever else can write the link runs as the account
# already, so this holds the link's shape, not the signature: a folder
# the account can write could change after the node checked it, and a
# relative target would be read from the unit's working folder, not
# links/. Any account can build a store entry that is itself a link, or
# holds one, leading out of the store, so the program is followed to
# where it ends, a file, and that end is what runs: a hop outside the store on the way could
# change between the check and the start, but the store's own can't.
# It answers in built, 1 or 0, and ends, the program to run, rather than
# by its status, so no caller runs it as a condition, where set -e would
# stop for nothing inside it.
judge_build() {
	local entry=${1#"$store"/}
	built=0 ends=
	[ "$entry" != "$1" ] || return 0
	[[ $entry =~ ^[0-9a-z]{32}-[^/]+$ ]] || return 0
	ends=$(realpath -e -- "$1/bin/mycelium" 2>/dev/null) || return 0
	if [[ $ends == "$store_real"/* ]] && [ -f "$ends" ] && [ -x "$ends" ]; then
		built=1
	else
		ends=
	fi
}

# Says a line for the journal. What a link names is whatever was laid
# there, and the journal reads a line's opening for its level, so a
# byte that ends a line or steers a terminal is said as a question
# mark and no target writes a line of its own. Every byte past plain
# text goes the same way: a terminal that reads UTF-8 takes two of
# them as a control, and the paths and words this says are plain.
# Read as bytes, so the same ones go whatever locale the unit runs
# under and whether or not the target is text in it.
say() {
	local LC_ALL=C
	local words=$*
	echo "starts-its-link: ${words//[^[:print:]]/?}" >&2
}

# Says what couldn't be done, for the journal, and goes on.
couldnt() {
	say "couldn't $*; the node starts all the same"
}

counted=1
# Where a point-back couldn't move the link, this start runs what it
# would have gone back to all the same.
run_back=
if [ -z "$key" ] && [ -L "$links/mycelium.was" ]; then
	# No key, so the unit's own build starts below, which is no build
	# on trial: nothing is counted or pointed back here, and the node is
	# told no count, so it settles the trial it finds itself.
	counted=0
elif [ -L "$links/mycelium.was" ]; then
	# A link where the count goes is no count, whatever it names, since
	# a node counts with a file of its own and lays no link there. It
	# goes before the start is counted, which never writes through a
	# link: read as a count, it would have a build pointed back that
	# never ran. What it named is said, the only word of who laid it.
	if [ -L "$links/mycelium.started" ]; then
		laid=$(names "$links/mycelium.started")
		if rm -f -- "$links/mycelium.started"; then
			say "a count that is a link, naming $laid, is taken away"
		else
			couldnt "take away a count that is a link, naming $laid"
		fi
	fi
	# Whatever else stands there is a count, as the node reads it,
	# which asks only whether something stands. A link that wouldn't
	# go is none.
	if [ -e "$links/mycelium.started" ] && [ ! -L "$links/mycelium.started" ]; then
		from=$(names "$link")
		was=$(names "$links/mycelium.was")
		# Said before the link moves, so a point-back cut short after it
		# moved has already named the build it pointed back from.
		if [ -n "$from" ] && [ "$from" != "$was" ]; then
			ln -sfn -- "$from" "$links/mycelium.pointed-back" ||
				couldnt "say the build it points back from"
		fi
		back=1
		judge_build "$was"
		was_program=$ends
		if [ "$built" = 1 ]; then
			# By a sibling moved over it, so nothing reads a link half made.
			{
				ln -sfn -- "$was" "$links/.mycelium.new" &&
					mv -fT -- "$links/.mycelium.new" "$link"
			} || back=0
			run_back=$was_program
		else
			run_back=$own/bin/mycelium
			# mycelium.before roots the build gone back to, so it goes only
			# where there is none, as the node's own point-back does, and
			# only once the link no longer names the build on trial.
			if rm -f -- "$link"; then
				rm -f -- "$links/mycelium.before" || couldnt "let go of the root before"
			else
				back=0
			fi
		fi
		if [ "$back" = 0 ]; then
			# The trial stands, so the next start points back again. Where
			# the link still names the build on trial, pointed-back goes
			# again: a node reading it lets go of mycelium.taken, which
			# roots that build. Where the link already names the build gone
			# back to, or none, as after a point-back cut short, the word
			# that point-back gave stays, as the only word of where it came
			# from. This start counted nothing, so it says so by giving the
			# node no count.
			if [ -n "$from" ] && [ "$from" != "$was" ]; then
				rm -f -- "$links/mycelium.pointed-back" ||
					couldnt "take back the word that it pointed back"
			fi
			counted=0
			couldnt "point the link back from ${from:-no link}, so its trial stands and this start runs $run_back"
		else
			run_back=
			# The word that the build on trial was to go onward ends with
			# its trial, whatever it names: a node takes it away as a
			# trial ends either way, so none is live once the link is
			# back, and the node gone back to may be from before the
			# word. A start cut short between the two is finished by
			# the next either way: as a point-back cut short while the
			# trial's files stand, or by the sweep below once they went.
			rm -f -- "$links/mycelium.onward" ||
				couldnt "take away the word that the build was to go onward"
			rm -f -- "$links/mycelium.was" "$links/mycelium.started" ||
				couldnt "end the trial's files"
			if [ -n "$from" ] && [ "$from" != "$was" ]; then
				say "a build on trial started twice, so the link points back from $from"
			elif [ -n "$from" ]; then
				say "a point-back cut short is ended; the link already names $from"
			else
				say "a build on trial started twice with no link, so its trial ends"
			fi
		fi
	elif
		# Made only where nothing stands, and never through a link that
		# wouldn't go, which is not so much as opened: it may name what
		# holds whoever opens it.
		[ -L "$links/mycelium.started" ] || ! (
			set -o noclobber
			: >"$links/mycelium.started"
		) 2>/dev/null
	then
		counted=0
		couldnt "count a start on trial, so the node counts it itself"
	fi
else
	# No build is on trial, so what one left is nobody's. A count, left
	# by a trial ended before it was cleared, would have the next take's
	# first start pointed back. A word that a build was to go onward,
	# left by a node from before the word or by a hand going back, would
	# have a later take of the build it names read as asking a passing
	# it never asked; a node lays the word only with its trial, and
	# before the trial's own file, so none is live here. Each is said as
	# it goes, since taking it away changes what a later take does. A
	# word left while a node runs on is this script's only at that
	# node's next start: a node that knows the word takes any away as
	# it takes a build, and one from before the word can't.
	for left in count:mycelium.started word:mycelium.onward; do
		what=${left%%:*}
		file=$links/${left#*:}
		if [ -L "$file" ] || [ -e "$file" ]; then
			named=$(names "$file")
			if rm -f -- "$file"; then
				say "a $what left with no trial${named:+, naming $named,} is taken away"
			else
				couldnt "take away a $what left with no trial, at $file"
			fi
		fi
	done
fi

program=$own/bin/mycelium
named=$(names "$link")
judge_build "$named"
if [ -z "$key" ]; then
	# One line, whatever else the link names: it is what a hand going
	# back reads to know the build it took is no longer started, that a
	# key given again would start it, and what the node itself removes
	# when it lets a link go (mycelium's src/take/pointed.rs) with what
	# this script leaves beside it. A link naming the unit's own build
	# is nothing to stay back from, and is left unsaid.
	if [ -n "$named" ] && [ "$named" != "$own" ]; then
		say "the unit gives this node no key, so it takes no build and starts as its own, setting aside links/mycelium, which names $named; a start given a key again goes by that link, so to stay back remove first, from $links: mycelium, then mycelium.was, mycelium.started, mycelium.linked, mycelium.onward, mycelium.onward-to, mycelium.unproved and mycelium.pointed-back, and last mycelium.taken and mycelium.before, its roots"
	fi
elif [ -n "$run_back" ]; then
	program=$run_back
elif [ "$built" = 1 ]; then
	program=$ends
elif [ -n "$named" ]; then
	say "links/mycelium names $named, which is no build, so the node starts as its own"
fi
say "starts $program"

# Each of the three is set whatever it holds, so nothing the service
# manager's environment names for a build or a key stands in for what
# the unit gave, in the build's start or where it is asked its help.
export MYCELIUM_OWN_BUILD="$own" MYCELIUM_TAKE_KEY="$key" MYCELIUM_TAKE_KEY_ALSO="$also"

# The words a build from before them would end on, each given with one
# value. A word the node gains later joins them, for as long as a link
# may name a build from before it. --guards is said once for each
# network, each time with its one value, and each pair is judged by
# itself: a build from before the word guards the one network it names
# itself whatever it is told and no other, and telling it the word
# would end the node at every start, so the word goes unsaid and the
# journal says the network is guarded only if the build holds it.
late=(--here-mark --guards)
holds_late=0
for word in "$@"; do
	for one in "${late[@]}"; do
		if [ "$word" = "$one" ]; then holds_late=1; fi
	done
done
if [ "$program" != "$own/bin/mycelium" ] && [ "$holds_late" = 1 ]; then
	# Ten seconds is a hundred times what printing help takes, and well
	# inside the unit's start: a build whose help hangs is stopped then,
	# with what it started in its own group, and the node starts. Its
	# help is asked plain, since a styled flag reads as no flag at all,
	# and is taken only where it lists the one flag every build's help
	# does, read the same way: help in another shape judges nothing.
	asked=0
	takes=$(
		NO_COLOR=1 CLICOLOR_FORCE=0 timeout -k 2 10 "$program" node --help 2>/dev/null </dev/null
	) || asked=$?
	if [ "$asked" = 0 ] && [[ $takes =~ (^|[[:space:]])--help([[:space:]=,]|$) ]]; then
		kept=()
		while [ $# -gt 0 ]; do
			unknown=0
			for one in "${late[@]}"; do
				# The whole flag, as the check of the node's flags reads it,
				# so a longer one that opens the same isn't taken for it.
				if [ "$1" = "$one" ] && [ $# -ge 2 ] &&
					! [[ $takes =~ (^|[[:space:]])"$one"([[:space:]=,]|$) ]]; then
					unknown=1
				fi
			done
			if [ "$unknown" = 1 ]; then
				say "$program takes no $1, so it isn't told $1 $2"
				if [ "$1" = --guards ]; then
					say "the network $2 is guarded here only if that build holds it by itself"
				fi
				shift 2
			else
				kept+=("$1")
				shift
			fi
		done
		set -- "${kept[@]}"
	elif [ "$asked" = 0 ]; then
		couldnt "read what $program takes, its help listing no --help, so it is told every word"
	else
		couldnt "read what $program takes, its help ending $asked, so it is told every word"
	fi
fi

# Unset where nothing was counted, so a count the service manager's
# environment names tells no node its start was.
if [ "$counted" = 1 ]; then
	export MYCELIUM_START_COUNTED=1
else
	unset MYCELIUM_START_COUNTED
fi
exec "$program" "$@"
