# shellcheck shell=bash
# A room's store keeps free by its root disk's size (room-nix-free.sh,
# $1, run as it ships, with errexit, nounset and pipefail): it writes
# the collector's keep and stop, 120 GiB and 135 GiB on a disk of
# 480 GB or more, a quarter and nine thirty-seconds on a smaller one;
# and nothing where the size can't be read, so the collector's own
# stand.
set -o nounset
fail() {
  echo "a room's store $1" >&2
  [[ -z ${2-} || ! -e $2 ]] || cat -- "$2" >&2
  exit 1
}
here=$(pwd)
mkdir -p bin
# df as the root disk's own: says what `said` holds, and ends as
# `ends` says where it is there.
printf -v sizeSaid '%q' "${here}/said"
printf -v sizeEnds '%q' "${here}/ends"
cat >bin/df <<EOF
#!${BASH}
if [[ \$* != "-B1 --output=size /" ]]; then echo "df asked \$*" >&2; exit 2; fi
cat ${sizeSaid}
if [[ -e ${sizeEnds} ]]; then exit "\$(<${sizeEnds})"; fi
EOF
chmod 0755 bin/df
gib=$((1024 * 1024 * 1024))
# keeps SIZE MIN MAX CASE: on a disk of SIZE bytes it writes MIN and
# MAX, and those alone.
keeps() {
  printf '     1B-blocks\n%s\n' "$1" >said
  rm -f conf
  PATH=${here}/bin:${PATH} "${BASH}" -o errexit -o nounset -o pipefail "${script}" "${here}/conf" >out 2>&1 || fail "ends other than 0 $4" out
  printf 'keep=%s\nstop=%s\n' "$2" "$3" >want
  cmp -s want conf || fail "doesn't keep $2 and collect to $3 $4" conf
  [[ ! -e conf.new ]] || fail "leaves its half-written file $4"
}
script=$1
keeps 200000000000 50000000000 56250000000 "on a disk of 200 GB"
keeps 479999999999 119999999999 134999999999 "on a disk just under 480 GB"
keeps 480000000000 $((120 * gib)) $((135 * gib)) "on a disk of 480 GB"
keeps 500000000000 $((120 * gib)) $((135 * gib)) "on a disk of 500 GB"
keeps 1000000000000 $((120 * gib)) $((135 * gib)) "on a disk of 1000 GB"
# refuses CASE: where df says what `said` holds, it ends other than 0
# and writes nothing.
refuses() {
  rm -f conf
  status=0
  PATH=${here}/bin:${PATH} "${BASH}" -o errexit -o nounset -o pipefail "${script}" "${here}/conf" >out 2>&1 || status=$?
  [[ ${status} != 0 ]] || fail "ends 0 $1" out
  [[ ! -e conf && ! -e conf.new ]] || fail "writes a file $1" conf
  grep -qF "can't be read" out || fail "doesn't say the size can't be read $1" out
}
printf '     1B-blocks\n' >said
refuses "where df gives no size"
printf '     1B-blocks\n0\n' >said
refuses "where df gives a size of none"
printf '     1B-blocks\n500000000000\n' >said
echo 1 >ends
refuses "where df fails"
rm ends
echo "a room's store keeps free by its disk"
