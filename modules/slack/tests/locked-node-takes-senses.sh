# shellcheck shell=bash # The check runs it with bash.
# Starts the node of the mycelium named first on the table of senses named
# second, hands it the sound lines of the file named third, which it must
# take, and each unsound line of the file named fourth alone, which it must
# refuse and take a sound one after: the check
# slack-says-its-senses-as-the-locked-node-takes-them, in checks.nix. It
# works in the folder it's run in, with bwrap and timeout on its path.
#
# The node owns its runtime folder and reads its home and state from set
# places, so it runs as the one user of a root made here, which needs the
# build's sandbox to let a user namespace be made.
set -euo pipefail

mycelium=$1 table=$2 sound=$3 unsound=$4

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
  bwrap --unshare-user --uid 0 --gid 0 --bind "$PWD/root" /
  --ro-bind /nix/store /nix/store --proc /proc --dev /dev
  --setenv HOME /home --setenv XDG_STATE_HOME /state --setenv XDG_RUNTIME_DIR /run
)
"${inside[@]}" true || fail "this build's sandbox lets no user namespace be made, which the locked \
node is started in, so nothing was asked of it"

# The reader's words $2 on, said to the node with $1 handed in; how it
# ended is kept in $ended.
say() {
  local handed=$1
  shift
  ended=0
  "${inside[@]}" timeout 20 "$mycelium" --realm harbour receptors "$@" \
    <"$handed" >said 2>told || ended=$?
}

"${inside[@]}" "$mycelium" --realm harbour node --senses /etc/senses.json >journal 2>&1 &
node=$!

# The node answers once it has read its table: a reader's first words are
# asked until it does, for twenty seconds at most.
for _ in {1..40}; do
  say /dev/null wants slack
  if [ "$ended" = 0 ] || ! kill -0 "$node" 2>/dev/null; then
    break
  fi
  sleep 0.5
done
[ "$ended" = 0 ] || fail "the locked node, started on the table a machine sensing Slack \
gives it, didn't say what cells want of Slack (ended $ended):" said told journal

say "$sound" found slack
[ "$ended" = 0 ] || fail "the locked node didn't take every line of the shapes and fields \
senses.json says, plain and at the reader's longest (ended $ended):" said told "$sound"

while IFS= read -r line; do
  printf '%s\n' "$line" >one
  say one found slack
  case $ended in
  0 | 124 | 137)
    fail "the locked node didn't refuse a line no reader may hand on (ended $ended):" \
      one said told
    ;;
  # Any other end is a refusal, whatever the node says of it.
  *) ;;
  esac
  # A node that had stopped answering would fail the line as well.
  say "$sound" found slack
  [ "$ended" = 0 ] || fail "the locked node took no sound line after refusing one \
(ended $ended):" one said told journal
done <"$unsound"

kill "$node"
