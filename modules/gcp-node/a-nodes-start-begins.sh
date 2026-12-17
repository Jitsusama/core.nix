# shellcheck shell=bash
# What a test of the node's start begins from, read into it by its first
# lines, in the folder it runs in: how it fails, and the folder root
# would have kept of the metadata, for the machine made-test of the maker
# home in the realm work, with a folder for the links and one for
# stand-ins.
fail() {
  echo "the node's start $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

mkdir -p said links bin
echo '{}' >said/declared.json
echo work >said/realm
echo made-test >said/name
echo home >said/from

# Lays the start at $1 as start.sh, reading its account's home, its
# links and the room bar's words in the folder $2 rather than where a
# made machine keeps them: the home at $2/no-home, which no test makes,
# so no start here keeps a maker or reads the builder's own home. It
# fails where the start no longer names all three, as a test would then
# read the machine's own.
lays_start() {
  sed -e "s|^home=/home/mycelium\$|home=$2/no-home|" \
    -e "s|^links=/home/mycelium/.local/state/mycelium/links\$|links=$2/links|" \
    -e "s|^peerArgs=/var/lib/room-bar/link/args\$|peerArgs=$2/args|" "$1" >start.sh
  local moved
  moved=$(grep -cF -- "$2" start.sh) || moved=0
  [[ "${moved}" == 3 ]] ||
    fail "no longer reads its home, its links and the bar's words where this test lays them"
}
