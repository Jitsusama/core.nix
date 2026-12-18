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
# Where the hosts hold their own restart until nobody is at the machine
# (home.nix), such a swap restarts nothing its person meets, which is
# what its asker asks: each conversation follows the install and runs
# on in a host of the version before until its person leaves. So it
# answers 1 there too, saying so, unless the version built says its
# conversations can't run in that host: a version names its host
# generation, a whole number, in host/generation, and a change that
# breaks them in the host before it raises the number. Two versions
# that name different numbers, or one that names none, as every version
# from before the file does, answer 0, as a swap that changed host code
# always did.
#
#   restarts-hosts.sh NODE [hosts-wait]
#
# NODE runs the walk, and `hosts-wait` says the hosts hold their own
# restart for their person. The swap is read from PI_PACKAGES_FROM and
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
waits=${2:-}
[[ -z ${waits} || ${waits} == hosts-wait ]] || untold "say hosts-wait or nothing, not ${waits}"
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
differ="the hosts' own code differs in ${differs} lines, ${first} among them"

# The host generation a version names, or nothing where it names none
# that reads as a number.
generation() {
  local named=
  [[ ! -f $1/host/generation ]] || named=$(< "$1/host/generation")
  [[ ${named} =~ ^[0-9]+$ ]] || named=
  printf '%s' "${named}"
}

if [[ -n ${waits} ]]; then
  before=$(generation "${from}")
  built=$(generation "${to}")
  if [[ -n ${before} && ${before} == "${built}" ]]; then
    echo "${differ}; each host restarts once nobody is at the machine" >&2
    same
  fi
  echo "${differ}, and its conversations need a host of generation ${built:-unnamed}, not ${before:-unnamed}" >&2
  exit 0
fi
echo "${differ}" >&2
exit 0
