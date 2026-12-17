# shellcheck shell=bash
# The node's start (node-starts.sh, $1) counts a build on trial and
# points back one that never committed (KP0L6A 1843a406; B6X0L3
# 6a99d114): beside mycelium.was, its first start leaves mycelium.started
# and runs the trial; its second points links/mycelium back at what .was
# names, or removes it where .was names no build, for the image's own,
# leaves mycelium.pointed-back naming the trial, kept if a start cut off
# partway left one, and removes .was and .started, a .started that is a
# link to nothing or a folder, holding files or not, read as a start too,
# and a .was that is a folder as naming no build; takes away a
# mycelium.started left with no .was, a folder holding files too, saying
# so (1OGSE7 436ffe75, 404ca6d9, 570708fc); and each start
# counted
# so says MYCELIUM_START_COUNTED=1 to the node, and none other does; and
# every start says MYCELIUM_OWN_BUILD, the image's own build, whichever
# build it starts (B6X0L3 8c61ec97). Run
# against stand-in builds in the store: the image's own ($2), the trial
# ($3) and the build it replaced ($4), each saying which it is, and a nix
# that says each is signed by the unit's key, as the start asks it
# (a-node-starts-no-build-its-keys-dont-sign.sh holds that asking).
set -o errexit
set -o nounset
set -o pipefail

source=$1
pin=$2
trial=$3
old=$4
here=${PWD}
# How it fails and what root kept are every such test's,
# handed in by their store path; shellcheck reads them from here.
# shellcheck source=SCRIPTDIR/a-nodes-start-begins.sh
source "${begins:?a-nodes-start-begins.sh, by its path}"
printf '#!%s\nexit 0\n' "${BASH}" >bin/nix
chmod +x bin/nix
sed -e "s|^home=/home/mycelium\$|home=${here}/no-home|" \
  -e "s|^links=/home/mycelium/.local/state/mycelium/links\$|links=${here}/links|" "${source}" >start.sh
cmp -s "${source}" start.sh && fail "no longer keeps its links at mycelium's own folder"
# Started once, as the unit starts it, saying what $2 says and that the
# unit's own build is the image's own, else failing as $1 says.
runs() {
  local said
  said=$(env -i PATH="${PATH}" said="${here}/said" kit=/nix/store/kit \
    senses=/nix/store/senses workerUid=1001 \
    MYCELIUM_TAKE_KEY=house-1:key nix="${here}/bin/nix" \
    mycelium="${pin}/bin/mycelium" "${BASH}" start.sh 2>&1) ||
    fail "ends in error $1" "${said}"
  [[ "${said}" == "$2 own=${pin}" ]] || fail "$1" "${said}"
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

runs "runs other than the image's own, uncounted, with no link" "pin counted="

link "${trial}" mycelium
link "${old}" mycelium.was
runs "runs other than the trial, counted, at its first start" "trial counted=1"
[[ -e links/mycelium.started && -L links/mycelium.was ]] ||
  fail "counts no first start of a build on trial"

runs "runs other than the build the trial replaced, counted, at the trial's second start" "old counted=1"
points mycelium "${old}" "points back no trial that never committed"
points mycelium.pointed-back "${trial}" "leaves no word of the trial it pointed back from"
[[ ! -e links/mycelium.started && ! -L links/mycelium.was ]] ||
  fail "keeps a trial's count once it pointed back"
runs "runs other than the build pointed back to, uncounted, once pointed back" "old counted="

rm links/mycelium.pointed-back
link "${trial}" mycelium
link none mycelium.was
: >links/mycelium.started
runs "runs other than the image's own when the trial replaced no build" "pin counted=1"
[[ ! -L links/mycelium && ! -e links/mycelium ]] ||
  fail "keeps a link to a trial that replaced no build"
points mycelium.pointed-back "${trial}" "leaves no word of the trial it pointed back from"

# Cut off after its link moved back, before the count went.
link "${old}" mycelium
link "${old}" mycelium.was
: >links/mycelium.started
runs "runs other than the build pointed back to when a start cut off partway" "old counted=1"
points mycelium.pointed-back "${trial}" "names the build it pointed back to as the trial"

rm links/mycelium.pointed-back
link "${trial}" mycelium
runs "runs other than a committed build, uncounted" "trial counted="

# A commit cut off between its removes: mycelium.started left alone,
# and taken away, saying so, and the next take's first start counted as
# its first.
tookAway=$'mycelium-node: took away a mycelium.started left with no trial\n'
: >links/mycelium.started
runs "runs other than a committed build beside a lone mycelium.started, uncounted" "${tookAway}trial counted="
[[ ! -e links/mycelium.started ]] || fail "keeps a mycelium.started counted for no trial"
ln -s -- "${here}/gone" links/mycelium.started
runs "runs other than a committed build beside a mycelium.started linked to nothing, uncounted" "${tookAway}trial counted="
[[ ! -L links/mycelium.started ]] || fail "keeps a mycelium.started linked to nothing"
mkdir links/mycelium.started
runs "runs other than a committed build beside a mycelium.started that is a folder, uncounted" "${tookAway}trial counted="
[[ ! -e links/mycelium.started ]] || fail "keeps a mycelium.started that is a folder"
mkdir -p links/mycelium.started/held
: >links/mycelium.started/held/mark
runs "runs other than a committed build beside a mycelium.started that is a folder holding files, uncounted" "${tookAway}trial counted="
[[ ! -e links/mycelium.started ]] || fail "keeps a mycelium.started that is a folder holding files"
link "${old}" mycelium.was
runs "runs other than the next take's trial, counted, at its first start" "trial counted=1"
points mycelium "${trial}" "points back a trial at its first start"

# Beside mycelium.was, a mycelium.started linked to nothing is a start
# all the same: the trial pointed back, nothing written through the link.
rm links/mycelium.started
ln -s -- "${here}/gone" links/mycelium.started
runs "runs other than the build the trial replaced beside a mycelium.started linked to nothing" "old counted=1"
[[ ! -e gone ]] || fail "writes through a mycelium.started linked to nothing"
[[ ! -L links/mycelium.started && ! -L links/mycelium.was ]] ||
  fail "keeps a trial's count linked to nothing once it pointed back"
points mycelium.pointed-back "${trial}" "leaves no word of the trial it pointed back from"
# And a folder there, the same, ending in no error.
rm links/mycelium.pointed-back
link "${trial}" mycelium
link "${old}" mycelium.was
mkdir links/mycelium.started
runs "runs other than the build the trial replaced beside a mycelium.started that is a folder" "old counted=1"
[[ ! -e links/mycelium.started && ! -L links/mycelium.was ]] ||
  fail "keeps a trial's count that is a folder once it pointed back"
# A folder holding files at mycelium.was and at mycelium.started, both
# taken away, the trial pointed back to the image's own as one that
# replaced no build (1OGSE7 570708fc).
rm links/mycelium.pointed-back
link "${trial}" mycelium
mkdir -p links/mycelium.was/held links/mycelium.started/held
: >links/mycelium.was/held/mark
: >links/mycelium.started/held/mark
runs "runs other than the image's own beside a mycelium.was that is a folder" "pin counted=1"
[[ ! -e links/mycelium.started && ! -e links/mycelium.was && ! -e links/mycelium ]] ||
  fail "keeps a trial's marks that are folders holding files once it pointed back"
points mycelium.pointed-back "${trial}" "leaves no word of the trial it pointed back from"
echo "the node's start counts a build on trial and points back one that never committed"
