# shellcheck shell=bash # The check runs it with bash.
# Starts the node of the mycelium named first on the table of senses named
# second, hands it the sound lines of the file named third, which it must
# take, and each unsound line of the file named fourth alone, which it must
# refuse and take a sound one after: the check
# slack-says-its-senses-as-the-locked-node-takes-them, in checks.nix. The
# source the lines are of is slack, and what a failure calls it Slack,
# unless named fifth and sixth, as the calendar's check names them
# (../../google/checks.nix). It
# works in the folder it's run in, with bwrap and timeout on its path, and
# ends the node it started however it ends itself.
#
# The node owns its runtime folder and reads its home and state from set
# places, so it runs as the one user of a root made here, which needs the
# build's sandbox to let a user namespace be made.
set -euo pipefail

mycelium=$1 table=$2 sound=$3 unsound=$4 source=${5:-slack} named=${6:-Slack}

# Says what was wrong, $1, and what the files named after it hold.
fail() {
  echo "$1" >&2
  shift
  [ $# = 0 ] || cat "$@" >&2
  exit 1
}

mkdir -p root/etc root/home root/state root/run root/nix/store root/proc root/dev root/tmp
chmod 700 root/run
cp "$table" root/etc/senses.json

# What runs a command as the one user of the root made above.
inside=(
  bwrap --die-with-parent --unshare-user --uid 0 --gid 0 --bind "$PWD/root" /
  --ro-bind /nix/store /nix/store --proc /proc --dev /dev
  --setenv HOME /home --setenv XDG_STATE_HOME /state --setenv XDG_RUNTIME_DIR /run
)
"${inside[@]}" true || fail "this build's sandbox lets no user namespace be made, which the locked \
node is started in, so nothing was asked of it"

# The reader's words $2 on, said to the node with $1 handed in; how it
# ended is kept in $ended. A mycelium still running after 20 s is told to
# end, and killed 5 s on if it hasn't.
say() {
  local handed=$1
  shift
  ended=0
  "${inside[@]}" timeout -k 5 20 "$mycelium" --realm harbour receptors "$@" \
    <"$handed" >said 2>told || ended=$?
}

node=
# Ends the node, which bwrap takes with it, and waits for both to go; a
# node already gone is no fault.
stop() {
  [ -z "$node" ] || kill "$node" 2>/dev/null || true
  [ -z "$node" ] || wait "$node" 2>/dev/null || true
}
trap stop EXIT

"${inside[@]}" "$mycelium" --realm harbour node --senses /etc/senses.json >journal 2>&1 &
node=$!

# The node answers once it has read its table: a reader's first words are
# asked until it does or sixty seconds have passed, however long each ask
# took, one the node took and never answered among them.
deadline=$((SECONDS + 60))
while :; do
  say /dev/null wants "$source"
  if [ "$ended" = 0 ] || ! kill -0 "$node" 2>/dev/null || [ "$SECONDS" -ge "$deadline" ]; then
    break
  fi
  sleep 0.5
done
[ "$ended" = 0 ] || fail "the locked node, started on the table a machine sensing $named \
gives it, didn't say what cells want of $named (ended $ended):" said told journal

say "$sound" found "$source"
[ "$ended" = 0 ] || fail "the locked node didn't take every line as the reader hands one and of \
the shapes and fields senses.json says, plain and at the longest (ended $ended):" said told "$sound"

while IFS= read -r line; do
  printf '%s\n' "$line" >one
  say one found "$source"
  case $ended in
  0 | 124 | 137)
    fail "the locked node didn't refuse a line no reader may hand on (ended $ended):" \
      one said told
    ;;
  # Any other end is a refusal, whatever the node says of it.
  *) ;;
  esac
  # A node that had stopped answering would fail the line as well.
  say "$sound" found "$source"
  [ "$ended" = 0 ] || fail "the locked node took no sound line after refusing one \
(ended $ended):" one said told journal
done <"$unsound"
