#!/usr/bin/env bash
# Whether a swap of the harness restarts the pi hosts, as the `restarts`
# command of its guard (../../pi-packages/src/guard.rs): 0 where the
# version built changes the hosts' own code, 1 where it doesn't, and 2
# where it can't tell, which its asker reads as that it does.
#
# A running host restarts itself once its install names other host code
# (harness/host/service/what-starts.ts, `hostCodeOf`): every module its
# program reaches through relative imports, by path and bytes, and the
# two files that decide its packages. This asks the same of the two
# versions, with the walk the version installed keeps
# (scripts/host-reach.ts) over both, as a host running that version
# makes it. On 16 December a swap judged by the files under host/ alone
# restarted both hosts, by a module of lib/ their program imports.
#
#   restarts-hosts.sh NODE
#
# NODE runs the walk. The swap is read from PI_PACKAGES_FROM and
# PI_PACKAGES_TO, the two versions' folders.
set -euo pipefail
shopt -s inherit_errexit

# Only same() answers 1: any other ending but 0, such as a command
# failing under errexit or a node that can't run, is made 2.
# The scratch folder is made under the trap, since its making can fail.
scratch=
going=
ended=0
trap 'ended=$?
  [[ -z ${scratch} ]] || rm -rf "${scratch}"
  if [[ ${ended} != 0 && -z ${going} ]]; then exit 2; fi' EXIT
scratch=$(mktemp -d)
same() {
  going=1
  exit 1
}
untold() {
  echo "$1" >&2
  exit 2
}

node=$1
from=${PI_PACKAGES_FROM:?"the version installed isn't named"}
to=${PI_PACKAGES_TO:?"the version built isn't named"}
walk=${from}/scripts/host-reach.ts
[[ -f ${walk} ]] || untold "the version installed keeps no ${walk} to say what a host loads"

# What a host started from a tree loads: each file by its path and a
# hash of its bytes, one that isn't there said as missing.
code_of() {
  local tree=$1 file hash
  "${node}" --no-warnings --experimental-strip-types "${walk}" "${tree}" > "${scratch}/reached"
  [[ -s ${scratch}/reached ]] || untold "the walk found nothing a host loads in ${tree}"
  {
    cat "${scratch}/reached"
    printf 'package.json\0pnpm-lock.yaml\0'
  } > "${scratch}/files"
  while IFS= read -r -d '' file; do
    if [[ -f ${tree}/${file} ]]; then
      hash=$(sha256sum < "${tree}/${file}")
      printf '%s %s\n' "${hash%% *}" "${file}"
    else
      printf 'missing %s\n' "${file}"
    fi
  done < "${scratch}/files"
}

code_of "${from}" > "${scratch}/from"
code_of "${to}" > "${scratch}/to"
if cmp -s "${scratch}/from" "${scratch}/to"; then
  same
fi
differs=$(diff "${scratch}/from" "${scratch}/to" | grep -c '^[<>]' || true)
first=$(diff "${scratch}/from" "${scratch}/to" | sed -n 's/^[<>] [^ ]* //p' | head -n 1 || true)
echo "the hosts' own code differs in ${differs} lines, ${first} among them" >&2
exit 0
