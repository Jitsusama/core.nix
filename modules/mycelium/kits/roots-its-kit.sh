# shellcheck shell=bash
# Roots the kit a node's link leads to, as the node starts.
#
# A node given its kit by a link (given.nix) checks the folder the link
# leads to once, as it starts, and goes on naming that folder to each
# run and in its machine's record for as long as it runs, whatever the
# link leads to since. No word of the node names that folder, so no
# generation keeps it for the node: once the generations that laid it
# are gone and the store is collected, the node would name a folder
# that isn't there. This keeps it, by a root in the node's own state
# folder that each start replaces.
#
# Usage: roots-its-kit ROOT LINK [-- PROGRAM WORD...]
#
# ROOT is where the root is laid and LINK the path the node is given
# its kit by. Given a program, it then becomes that program, as a Mac's
# node is started, whose service has no step before its start; given
# none it ends, as the step before a Linux node's start does.
#
# A kit that can't be rooted never keeps a node down: it is said, and
# the node starts all the same. A store that doesn't answer is asked to
# end after 30 s and killed 5 s on. The root's folder isn't made here:
# the store's command makes it where it is missing, as a node's first
# start on a booted machine shows
# (tests/vm/admin/switch-lays-a-node-s-kit.nix).
#
# Its help takes the shape every command of ours does (docs/commands.md),
# by hand.
case "${1:-}" in
-h | --help)
  cat <<'EOF'
roots-its-kit  keep the kit a node's link leads to

  Roots, at ROOT, the folder LINK leads to now, so
  the store keeps the kit a node checked as it
  started for as long as the node runs. Given a
  PROGRAM after --, it then becomes that program,
  as a Mac's node is started. A kit that can't be
  rooted is said, and keeps nothing from starting.
  A node's unit runs it.

USAGE
  roots-its-kit ROOT LINK [-- PROGRAM WORD...]

EXAMPLES
  roots-its-kit ~/.local/state/mycelium/mycelium.kit \
    /etc/profiles/per-user/me/share/mycelium/kits/home

EXIT
  0     rooted, or said why not
  64    asked wrongly: too few words, or a program
        not after --
  else  the program's own code
EOF
  exit 0
  ;;
*) ;;
esac

if (($# < 2)); then
  echo "roots-its-kit: asked wrongly: a root and a link come first" >&2
  echo "  usage: roots-its-kit ROOT LINK [-- PROGRAM WORD...]" >&2
  exit 64
fi
root=$1
link=$2
shift 2

# The folder the link leads to now, kept at the root.
roots() {
  local folder
  folder=$(realpath -e -- "$link") || return
  timeout -k 5 30 nix-store --add-root "$root" --realise "$folder" >/dev/null
}

roots || echo "roots-its-kit: the kit $link leads to isn't kept at $root; the node starts all the same" >&2

if (($# > 0)); then
  if [[ $1 != -- ]]; then
    echo "roots-its-kit: the program to become comes after --, not $1" >&2
    exit 64
  fi
  shift
  if (($# == 0)); then
    echo "roots-its-kit: no program comes after --" >&2
    exit 64
  fi
  exec "$@"
fi
