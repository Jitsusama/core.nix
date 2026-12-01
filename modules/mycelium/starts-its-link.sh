#!/usr/bin/env bash
# Starts a Linux node as the build its own link names, as mycelium's
# PROTOCOL.md says a unit does once a node can take mycelium: the link
# `links/mycelium` in the node's state folder where it names a build, and
# the unit's own build otherwise.
#
# Usage: starts-its-link.sh STATE OWN [KEY] -- WORDS...
#
# STATE is the node's state folder, OWN the unit's own build (a store
# path holding bin/mycelium), KEY the one key a take of mycelium must be
# signed by, as nix writes a key it trusts, or nothing for none. WORDS
# are the node's words after its program.
#
# While a take's build is on trial (`links/mycelium.was` is there), this
# counts each start before anything starts, so even a build that dies at
# once is pointed back: the first start leaves `links/mycelium.started`,
# and a second finds it and points the link back at what `mycelium.was`
# names, or takes the link away where that names no build, leaving
# `links/mycelium.pointed-back` naming the build it pointed back from for
# the node it starts to say. It tells the node so with
# MYCELIUM_START_COUNTED, gives it its own build as MYCELIUM_OWN_BUILD
# and the key as MYCELIUM_TAKE_KEY; a build from before takes ignores all
# three, and a newer one starts itself again with each as its flag.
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
  starts-its-link ~/.local/state/mycelium OWN '' -- --realm work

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

# Points the link at $1 by a sibling moved over it, so nothing reads a
# link half made.
point() {
	ln -sfn -- "$1" "$links/.mycelium.new"
	mv -fT -- "$links/.mycelium.new" "$link"
}

if [ -L "$links/mycelium.was" ]; then
	if [ -e "$links/mycelium.started" ]; then
		from=$(names "$link")
		was=$(names "$links/mycelium.was")
		# A build is a folder with an executable bin/mycelium in it.
		if [ "$was" != none ] && [ -n "$was" ] && [ -x "$was/bin/mycelium" ]; then
			point "$was"
		else
			rm -f -- "$link"
		fi
		rm -f -- "$links/mycelium.before" "$links/mycelium.was" "$links/mycelium.started"
		if [ -n "$from" ]; then
			ln -sfn -- "$from" "$links/mycelium.pointed-back"
		fi
		echo "starts-its-link: a build on trial started twice, so the link points back from $from" >&2
	else
		: >"$links/mycelium.started"
	fi
fi

program=$own/bin/mycelium
named=$(names "$link")
if [ -n "$named" ] && [ -x "$named/bin/mycelium" ]; then
	program=$named/bin/mycelium
fi

export MYCELIUM_START_COUNTED=1 MYCELIUM_OWN_BUILD="$own" MYCELIUM_TAKE_KEY="$key"
exec "$program" "$@"
