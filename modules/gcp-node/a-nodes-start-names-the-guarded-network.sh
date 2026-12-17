# shellcheck shell=bash
# The node's start (node-starts.sh, $1) names the network a room's node
# guards, by one `--guards` and its name, to a mycelium that says, asked
# `node --help` in the realm, that it knows the word, and starts one that
# doesn't without it, nor one whose help names only a longer word that
# starts the same, since an unknown word stops the node starting (FCF1K1
# 8fc0ef51). The name is the one the start was built to give, given here
# as ${guards}: the one mycelium names as always guarded ($3, from
# mycelium/src/guarded.rs), letter for letter, while it names one, and a
# made-up one where it names none; a start built to name none gives no
# such word at all. The mycelium a made machine runs ($2) knows the
# word in the help the start reads, its standard output alone, and a node of
# it started by the start's words for it, in the realm work, with folders of
# its own, takes the word and says as it starts that it guards that network;
# and that help knows every word the start gives a node, so none it gives
# unasked stops a node starting.
# Run against a stand-in for the image's mycelium, written here, that answers
# `--help` as the made machine's mycelium does, or with the help a file
# holds where there is one, and otherwise says each word it was given, a
# line each.
set -o errexit
set -o nounset
set -o pipefail

source=$1
mycelium=$2
always=${3-}
here=${PWD}
# How it fails and what root kept are every such test's,
# handed in by their store path; shellcheck reads them from here.
# shellcheck source=SCRIPTDIR/a-nodes-start-begins.sh
source "${begins:?a-nodes-start-begins.sh, by its path}"
mkdir -p home run state
# What the made machine's mycelium says, asked for its node's help in the
# realm work, as the start asks it, its errors set aside as the start sets
# them aside.
help=$(env -i HOME="${here}/home" XDG_RUNTIME_DIR="${here}/run" XDG_STATE_HOME="${here}/state" \
  "${mycelium}" --realm work node --help 2>node.help-errors) ||
  fail "can't be checked: the made machine's mycelium gave no help for its node" "$(<node.help-errors)"
[[ "${help}" =~ (^|[[:space:]])--guards[[:space:]] ]] ||
  fail "can't name the network to the made machine's mycelium, which doesn't know --guards" "${help}"
printf '%s\n' "${help}" >knowing
# The image's mycelium: asked for its help, it says what `given` holds
# where there is one, else the made machine's; otherwise it says each word.
cat >bin/mycelium <<STAND
#!${BASH}
for word in "\$@"; do
  if [[ \${word} == --help ]]; then
    if [[ -e ${here}/given ]]; then cat ${here}/given; else cat ${here}/knowing; fi
    exit 0
  fi
done
printf '%s\n' "\$@"
STAND
chmod +x bin/mycelium
lays_start "${source}" "${here}"
# Starts the node, built to name the network ${built}, failing as $1
# says where it ends in error, and leaves the words it gave in ${said},
# a line each.
built=${always:-made-up-network}
starts() {
  said=$(env -i PATH="${PATH}" XDG_RUNTIME_DIR="${here}" said="${here}/said" kit=/nix/store/kit \
    workerUid=1001 senses=/nix/store/senses mycelium="${here}/bin/mycelium" guards="${built}" \
    "${BASH}" start.sh 2>&1) || fail "ends in error $1" "${said}"
}

# Built to name none, it gives no such word, to a mycelium that knows it.
built='' starts "built to name no network"
[[ "${said}" != *--guards* ]] ||
  fail "names a guarded network though it was built to name none" "${said}"

starts "to a mycelium that knows --guards"
mapfile -t words <<<"${said}"
named=()
for ((at = 0; at < ${#words[@]}; at++)); do
  [[ "${words[at]}" != --guards ]] || named+=("${words[at + 1]-}")
done
((${#named[@]} == 1)) ||
  fail "names other than one guarded network to a mycelium that knows the word: ${named[*]-none}" "${said}"
network=${named[0]}
[[ ${network} =~ ^[a-z0-9][a-z0-9._-]*$ ]] ||
  fail "names the guarded network by no plain name: ${network@Q}" "${said}"
[[ "${network}" == "${built}" ]] ||
  fail "names ${network@Q}, not ${built@Q}, the network it was built to name" "${said}"

# Every word the start gives a node is one the made machine's mycelium
# knows for its node, by the help the start itself reads: given each
# word it gives only where its unit or its build names something for
# it, it gives them all, and each word after `node` is in that help
# whole. One mycelium no longer knew would stop the node starting, and
# only on a machine already made.
reader=/nix/store/0123456789abcdfghijklmnpqrsvwxyz-reader/bin/reader
said=$(env -i PATH="${PATH}" XDG_RUNTIME_DIR="${here}" said="${here}/said" kit=/nix/store/kit \
  workerUid=1001 senses=/nix/store/senses mycelium="${here}/bin/mycelium" guards="${built}" \
  feeds=made-up=/run/made-up-feed recalls="${reader}" entries="${reader}" \
  taints=/var/lib/mycelium-taints/vias-taints "${BASH}" start.sh 2>&1) ||
  fail "ends in error given every word it may give" "${said}"
mapfile -t words <<<"${said}"
for word in --guards --feeds-dir --recalls-with --entries-with --vias-taints; do
  [[ $'\n'"${said}"$'\n' == *$'\n'"${word}"$'\n'* ]] ||
    fail "gives no ${word} where it is named something for it" "${said}"
done
after=0
for word in "${words[@]}"; do
  [[ ${word} != node ]] || after=1
  ((after)) && [[ ${word} == --* ]] || continue
  [[ "${help}" =~ (^|[[:space:],])${word}([[:space:]=,]|$) ]] ||
    fail "gives ${word}, which the made machine's mycelium doesn't know for its node" "${help}"
done

grep -v -e '--guards' knowing >given
starts "to a mycelium that doesn't know --guards"
[[ "${said}" != *--guards* ]] ||
  fail "names a guarded network to a mycelium that doesn't know the word, which would never start" "${said}"
sed -e 's/--guards/--guards-elsewhere/g' knowing >given
starts "to a mycelium whose help names only --guards-elsewhere"
[[ "${said}" != *--guards* ]] ||
  fail "names a guarded network to a mycelium whose help names only a longer word, which would never start" "${said}"
rm given

# The made machine's mycelium takes the word as the start gives it, and
# its node says as it starts that it guards that network: read as it
# comes, the node stopped once it has said so, or once it ends.
node=${here}/node
mkdir -p "${node}"/{home,run,state,data,cache}
guarding="guards each network its start names, and reads a machine that always reaches one as a worker: ${network}"
: >node.log
env -i HOME="${node}/home" XDG_RUNTIME_DIR="${node}/run" XDG_STATE_HOME="${node}/state" \
  XDG_DATA_HOME="${node}/data" XDG_CACHE_HOME="${node}/cache" \
  "${mycelium}" --realm work node --machine made-test --guards "${network}" >node.log 2>&1 &
running=$!
heard=0
for ((tries = 0; tries < 600; tries++)); do
  if grep -qF -- "${guarding}" node.log; then
    heard=1
    break
  fi
  kill -0 "${running}" 2>/dev/null || break
  sleep 0.1
done
kill "${running}" 2>/dev/null || true
wait "${running}" 2>/dev/null || true
((heard)) || grep -qF -- "${guarding}" node.log ||
  fail "gives a word the made machine's node doesn't start guarding by" "$(<node.log)"
echo "a room's node starts naming the network it was built to name"
