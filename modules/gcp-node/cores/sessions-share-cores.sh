# shellcheck shell=bash
# Run by root at boot, before mycelium's user manager starts (nixos.nix):
# the ceiling on the cores one session, or one run held apart from its
# session, may take, as a share of the room's own cores. One image
# serves every machine size, and systemd's CPUQuota counts in one core's
# hundreds, so the ceiling is worked out here from the cores the room
# booted with, never written as a number in the image. A seat's runaway
# test, 96 threads eight times, took a room's load to 278 and starved
# its neighbours' gates (PUR3W9 eca18876, on ...569075 at 07:18Z on
# 7 December); under this ceiling one seat takes at most its share and
# leaves the rest to every other.
#
# Its words: the folder the user manager reads drop-ins from at run
# time (/run/systemd/user), the share in percent of the room's cores,
# and, for a test, the room's cores in place of nproc's. Each drop-in is
# written whole and moved into place, so the manager never reads half of
# one. It ends 1, saying why, where the cores can't be read or the share
# is outside 1 to 100, and writes nothing then: a session is held to its
# memory caps either way, and goes uncapped on cores rather than held to
# a ceiling worked from nothing.
set -euo pipefail
LC_ALL=C

folder=${1:?the folder the user manager reads drop-ins from}
share=${2:?the share of the room cores, in percent}
if (($# >= 3)); then
  cores=$3
else
  cores=$(nproc --all)
fi

say() { printf 'sessions-share-cores: %s\n' "$*" >&2; }

if [[ ! ${share} =~ ^[1-9][0-9]{0,2}$ ]] || ((share > 100)); then
  say "the share '${share//[^0-9A-Za-z]/?}' is outside 1 to 100, so no ceiling is set"
  exit 1
fi
if [[ ! ${cores} =~ ^[1-9][0-9]{0,4}$ ]]; then
  say "the room's cores read as '${cores//[^0-9A-Za-z]/?}', so no ceiling is set"
  exit 1
fi
# In one core's hundreds: half of 96 cores is 4800%, 48 cores' worth.
quota=$((cores * share))
for scope in mycelium-pi- mycelium-run-; do
  mkdir -p "${folder}/${scope}.scope.d"
  printf '[Scope]\nCPUQuota=%d%%\n' "${quota}" >"${folder}/${scope}.scope.d/.cores.conf"
  mv -f "${folder}/${scope}.scope.d/.cores.conf" "${folder}/${scope}.scope.d/50-cores.conf"
done
say "each session and each run may take ${quota}% of a core's time, ${share}% of ${cores} cores"
