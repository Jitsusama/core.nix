# shellcheck shell=bash
# The node's start (node-starts.sh, $1) runs a build of mycelium it took
# only while a key its unit names now signs it, so taking a key out of
# the unit withdraws a build that key let in, which nothing else would:
# a build taken and committed is otherwise run as it is at every start
# (9R6RA6 9877b56b). Each key is one the unit gives as MYCELIUM_TAKE_KEY,
# or as MYCELIUM_TAKE_KEY_ALSO beside a house key that isn't empty, as
# core reads them (mycelium/src/take/keys.rs). A build signed by none of
# them is withdrawn: its link and any trial's marks go, the start says
# so and runs the image's own. Where the store can't say, the image's
# own runs and the link stays for a start that can. The image's own
# build, linked, is run without asking. What is real: nix itself,
# checking signatures made here with keys made here, in a store of the
# test's own that holds the stand-in builds ($2 the image's own, $3 a
# trial, $4 a build it replaced) as closureInfo registers them ($5).
set -o errexit
set -o nounset
set -o pipefail

source=$1
pin=$2
trial=$3
old=$4
registration=$5
here=${PWD}
fail() {
  echo "the node's start $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

mkdir -p said links home
export HOME=${here}/home
echo '{}' >said/declared.json
echo work >said/realm
echo made-test >said/name
echo home >said/from
sed -e "s|^home=/home/mycelium\$|home=${here}/no-home|" \
  -e "s|^links=/home/mycelium/.local/state/mycelium/links\$|links=${here}/links|" "${source}" >start.sh
cmp -s "${source}" start.sh && fail "no longer keeps its links at mycelium's own folder"

store=${here}/store
nix-store --store "${store}" --load-db <"${registration}"
for key in house signer gone; do
  nix --extra-experimental-features nix-command key generate-secret --key-name "${key}-1" >"${key}.sk"
  nix --extra-experimental-features nix-command key convert-secret-to-public <"${key}.sk" >"${key}.pk"
done
house=$(<house.pk)
signer=$(<signer.pk)
sign() {
  nix --extra-experimental-features nix-command store sign --store "${store}" --key-file "$1.sk" "$2"
}
sign gone "${trial}"
sign signer "${old}"

# Started once with the house key $1 and the key beside it $2, against
# the store $3, saying what $5 says, else failing as $4 says.
runs() {
  local said
  said=$(env -i PATH="${PATH}" HOME="${HOME}" NIX_REMOTE="$3" said="${here}/said" \
    kit=/nix/store/kit senses=/nix/store/senses workerUid=1001 \
    MYCELIUM_TAKE_KEY="$1" MYCELIUM_TAKE_KEY_ALSO="$2" nix="${nix}" \
    mycelium="${pin}/bin/mycelium" "${BASH}" start.sh 2>&1) ||
    fail "ends in error $4" "${said}"
  [[ "${said}" == "$5" ]] || fail "$4" "${said}"
}
link() {
  ln -sfn -- "$1" "links/$2"
}
# links/$1 leads to $2, else failing as $3 says.
points() {
  local at
  at=$(readlink -- "links/$1") || at=
  [[ "${at}" == "$2" ]] || fail "$3" "${at}"
}
gone() {
  [[ ! -L "links/$1" && ! -e "links/$1" ]] || fail "$2"
}
nix=$(command -v nix)
ranPin="pin counted= own=${pin}"
# What a start that withdrew the build $1, then ran the image's own,
# says, left in ${expect}.
withdrew() {
  printf -v expect 'mycelium-node: withdrew %s, which no key the unit names signs; the image'"'"'s own starts\n%s' \
    "$1" "${ranPin}"
}
# What a start that couldn't check the build $1, then ran the image's
# own, says, left in ${expect}.
unchecked() {
  printf -v expect 'mycelium-node: no store said whether a key the unit names signs %s; the image'"'"'s own starts\n%s' \
    "$1" "${ranPin}"
}

link "${trial}" mycelium
withdrew "${trial}"
runs "${house}" "${signer}" "${store}" "runs a build no key the unit names signs" "${expect}"
gone mycelium "keeps the link to a build no key the unit names signs"

link "${old}" mycelium
runs "${house}" "${signer}" "${store}" "runs other than a build the key beside the house key signs" \
  "old counted= own=${pin}"
points mycelium "${old}" "withdraws a build the key beside the house key signs"

withdrew "${old}"
runs "${house}" "" "${store}" "runs a build only a key taken out of the unit signs" "${expect}"
gone mycelium "keeps the link to a build only a key taken out of the unit signs"

link "${old}" mycelium
withdrew "${old}"
runs "" "${signer}" "${store}" "reads the key beside the house key where the house key is empty" "${expect}"
gone mycelium "keeps the link to a build signed beside an empty house key"

# A trial no key signs, at its first start: withdrawn with its marks,
# so it is neither run nor counted, nor pointed back to at the next.
link "${trial}" mycelium
link "${old}" mycelium.was
withdrew "${trial}"
runs "${house}" "${signer}" "${store}" "runs or counts a trial no key the unit names signs" "${expect}"
gone mycelium "keeps the link to a trial no key the unit names signs"
gone mycelium.was "keeps the build a withdrawn trial replaced"
gone mycelium.started "keeps the count of a withdrawn trial"

sign house "${trial}"
link "${trial}" mycelium
runs "${house}" "" "${store}" "runs other than a build the house key signs" \
  "trial counted= own=${pin}"
points mycelium "${trial}" "withdraws a build the house key signs"

unchecked "${trial}"
runs "${house}" "${signer}" dummy:// "runs a build no store could check, or says nothing of it" "${expect}"
points mycelium "${trial}" "withdraws a build no store could check"

link "${pin}" mycelium
runs "${house}" "${signer}" dummy:// "asks of the image's own build, linked" "${ranPin}"
points mycelium "${pin}" "withdraws the image's own build"

echo "the node's start runs a build it took only while a key its unit names signs it"
