# shellcheck shell=bash
# A room's one collector (room-store-collects.sh, $1, run as it ships,
# with errexit, nounset and pipefail) takes one pass of nix-store --gc,
# freeing what brings the store up to its stop, only once less than its
# keep is free; takes keep and stop from room-nix-free's file, and a
# large disk's 120 GiB and 135 GiB where that file is missing or
# doesn't name both, the stop over the keep; and
# collects nothing where the free space can't be read.
set -o nounset
fail() {
  echo "a room's collector $1" >&2
  [[ -z ${2-} || ! -e $2 ]] || cat -- "$2" >&2
  exit 1
}
here=$(pwd)
mkdir -p bin
# df as the store's disk: says what `said` holds, and ends as `ends`
# says where it is there. nix-store writes what it was asked to `asked`.
# Each file's name is quoted for the stand-in's own shell, which reads
# the words after a backslash as its own.
printf -v dfSays '%q' "${here}/said"
printf -v dfEnds '%q' "${here}/ends"
printf -v gcAsked '%q' "${here}/asked"
cat >bin/df <<EOF
#!${BASH}
if [[ \$* != "-B1 --output=avail /nix/store" ]]; then echo "df asked \$*" >&2; exit 2; fi
cat ${dfSays}
if [[ -e ${dfEnds} ]]; then exit "\$(<${dfEnds})"; fi
EOF
cat >bin/nix-store <<EOF
#!${BASH}
echo "\$*" >>${gcAsked}
EOF
chmod 0755 bin/df bin/nix-store
gib=$((1024 * 1024 * 1024))
script=$1
# looks FREE WANT CASE: with FREE bytes free it ends 0 and asks
# nix-store for WANT (`--gc --max-freed N`), or for nothing where WANT
# is empty.
looks() {
  printf '     Avail\n%s\n' "$1" >said
  rm -f asked
  PATH=${here}/bin:${PATH} "${BASH}" -o errexit -o nounset -o pipefail "${script}" "${here}/conf" >out 2>&1 || fail "ends other than 0 $3" out
  if [[ -z $2 ]]; then
    [[ ! -e asked ]] || fail "collects $3" asked
  else
    printf '%s\n' "$2" >want
    cmp -s want asked || fail "doesn't take one pass of '$2' $3" asked
  fi
}
printf 'keep=1000\nstop=1500\n' >conf
looks 400 "--gc --max-freed 1100" "under its keep"
looks 999 "--gc --max-freed 501" "just under its keep"
looks 1000 "" "at its keep"
looks 5000 "" "well over its keep"
printf 'keep=\nstop=1500\nother=7\nkeep=-3\n' >conf
looks $((120 * gib - 1)) "--gc --max-freed $((15 * gib + 1))" "where its file names no keep"
printf 'keep=1500\nstop=1000\n' >conf
looks $((120 * gib - 1)) "--gc --max-freed $((15 * gib + 1))" "where its file's stop is under its keep"
rm conf
looks $((120 * gib - 1)) "--gc --max-freed $((15 * gib + 1))" "where its file is missing"
grep -qF "isn't there" out || fail "doesn't say its file isn't there" out
looks $((120 * gib)) "" "at a large disk's keep where its file is missing"
# refuses CASE: where df says what `said` holds, it ends other than 0
# and collects nothing.
refuses() {
  rm -f asked
  status=0
  PATH=${here}/bin:${PATH} "${BASH}" -o errexit -o nounset -o pipefail "${script}" "${here}/conf" >out 2>&1 || status=$?
  [[ ${status} != 0 ]] || fail "ends 0 $1" out
  [[ ! -e asked ]] || fail "collects $1" asked
  grep -qF "can't be read" out || fail "doesn't say the free space can't be read $1" out
}
printf 'keep=1000\nstop=1500\n' >conf
printf '     Avail\n' >said
refuses "where df gives no free space"
printf '     Avail\n400\n' >said
echo 1 >ends
refuses "where df fails"
rm ends
echo "a room's store collects once under its floor"
