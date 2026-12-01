#!/usr/bin/env bash
# Starts a Linux node as the build its own link names, as mycelium's
# PROTOCOL.md says a unit does once a node can take mycelium: the link
# `links/mycelium` in the node's state folder where it names a build, and
# the unit's own build otherwise.
#
# Usage: starts-its-link.sh STATE OWN KEY -- WORDS...
#
# STATE is the node's state folder, OWN the unit's own build (a store
# path holding bin/mycelium), KEY the one key a take of mycelium must be
# signed by, as nix writes a key it trusts, or '' for none. WORDS are
# the node's words after its program.
#
# While a take's build is on trial (`links/mycelium.was` is there), this
# counts each start before anything starts, so even a build that dies at
# once is pointed back: the first start leaves `links/mycelium.started`,
# and a second finds it and points the link back at what `mycelium.was`
# names, or takes the link away where that names no build, leaving
# `links/mycelium.pointed-back` naming the build it pointed back from for
# the node it starts to say. Where it can't move the link, the trial
# stands, so the next start points back again, and this one runs what it
# would have gone back to. It tells the node so with
# MYCELIUM_START_COUNTED, gives it its own build as MYCELIUM_OWN_BUILD
# and the key as MYCELIUM_TAKE_KEY; a build from before takes ignores all
# three, and a newer one starts itself again with each as its flag.
#
# A count left with no trial, by a trial ended before it was cleared, is
# taken away, so the next take's first start isn't pointed back. What
# keeps the trial's files is done as well as it can be and the node
# starts all the same, since a node kept down could be mended by no
# take: a start it couldn't count isn't said to be counted, so the node
# counts it itself, as the protocol asks of a node started without the
# variable.
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
set -euo pipefail

case "${1:-}" in
-h | --help)
	cat <<'EOF'
starts-its-link  start a node as the build its link names

  Starts mycelium as the build links/mycelium in STATE
  names, or as OWN where it names none. A build on
  trial that starts twice is pointed back first. The
  node's unit runs it.

USAGE
  starts-its-link STATE OWN KEY -- WORDS...

EXAMPLES
  starts-its-link ~/.local/state/mycelium OWN '' -- node

EXIT
  64    asked wrongly: no -- after KEY
  else  the node's own code
EOF
	exit 0
	;;
*) ;;
esac

state=${1-}
own=${2-}
key=${3-}
[ "${4-}" = -- ] || {
	echo "starts-its-link: asked wrongly: words go after STATE OWN KEY and --" >&2
	echo "  usage: starts-its-link STATE OWN KEY -- WORDS..." >&2
	exit 64
}
shift 4

links=$state/links
link=$links/mycelium

# What a link names, or nothing where it isn't one.
names() {
	readlink -- "$1" 2>/dev/null || true
}

# Says what couldn't be done, for the journal, and goes on.
couldnt() {
	echo "starts-its-link: couldn't $*; the node starts all the same" >&2
}

counted=1
# Where a point-back couldn't move the link, this start runs what it
# would have gone back to all the same.
run_back=
if [ -L "$links/mycelium.was" ]; then
	if [ -e "$links/mycelium.started" ]; then
		from=$(names "$link")
		was=$(names "$links/mycelium.was")
		# Said before the link moves, so a point-back cut short after it
		# moved has already named the build it pointed back from.
		if [ -n "$from" ] && [ "$from" != "$was" ]; then
			ln -sfn -- "$from" "$links/mycelium.pointed-back" ||
				couldnt "say the build it points back from"
		fi
		back=1
		# A build is a folder with an executable bin/mycelium in it.
		if [ "$was" != none ] && [ -n "$was" ] && [ -x "$was/bin/mycelium" ]; then
			# By a sibling moved over it, so nothing reads a link half made.
			{
				ln -sfn -- "$was" "$links/.mycelium.new" &&
					mv -fT -- "$links/.mycelium.new" "$link"
			} || back=0
			run_back=$was
		else
			rm -f -- "$link" || back=0
			run_back=$own
			# mycelium.before roots the build gone back to, so it goes only
			# where there is none, as the node's own point-back does.
			rm -f -- "$links/mycelium.before" || couldnt "let go of the root before"
		fi
		if [ "$back" = 0 ]; then
			# The trial stands, so the next start points back again.
			couldnt "point the link back from ${from:-no link}, so its trial stands and this start runs $run_back"
		else
			run_back=
			rm -f -- "$links/mycelium.was" "$links/mycelium.started" ||
				couldnt "end the trial's files"
			if [ -n "$from" ] && [ "$from" != "$was" ]; then
				echo "starts-its-link: a build on trial started twice, so the link points back from $from" >&2
			elif [ -n "$from" ]; then
				echo "starts-its-link: a point-back cut short is ended; the link already names $from" >&2
			else
				echo "starts-its-link: a build on trial started twice with no link, so its trial ends" >&2
			fi
		fi
	else
		: 2>/dev/null >"$links/mycelium.started" || {
			counted=0
			couldnt "count a start on trial, so the node counts it itself"
		}
	fi
elif [ -e "$links/mycelium.started" ]; then
	rm -f -- "$links/mycelium.started" || couldnt "take away a count left with no trial"
fi

program=$own/bin/mycelium
named=$(names "$link")
if [ -n "$run_back" ]; then
	program=$run_back/bin/mycelium
elif [ -n "$named" ] && [ -x "$named/bin/mycelium" ]; then
	program=$named/bin/mycelium
fi

if [ "$counted" = 1 ]; then
	export MYCELIUM_START_COUNTED=1
fi
export MYCELIUM_OWN_BUILD="$own" MYCELIUM_TAKE_KEY="$key"
exec "$program" "$@"
