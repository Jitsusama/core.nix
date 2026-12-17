# shellcheck shell=bash
# Run by systemd around the Nix daemon's start (nixos.nix), in the .control
# group systemd keeps beside a delegated unit's processes: hands the cpu,
# io, memory and pids controllers on to the control group each build runs
# in, so the kernel shares the daemon's cores by build, not by thread.
# With use-cgroups, Nix 2.35 moves the daemon into a nix-daemon group
# under its unit's and makes a nix-build-uid-N group beside it for each
# build (its daemon's and its Linux builder's sources), but writes no
# cgroup.subtree_control, so systemd's delegation alone leaves every build
# with no cpu.weight of its own: a seat's build of 96-thread tests, eight
# at once, then starved its neighbours' gates (PUR3W9 eca18876).
#
# Its words: what to do, and for a test the unit's group in place of the
# one around this program's own and the tenths of a second hand-on waits
# in place of 300.
#   take-back  before the daemon starts: takes the controllers back from
#              the unit's group, since the kernel lets no process start in
#              a group that hands controllers on, and systemd starts the
#              daemon in its unit's group. A restart leaves running builds
#              where they are (KillMode=process), still in their groups.
#   hand-on    after it starts: waits for the daemon to move aside into
#              its nix-daemon group, leaving its unit's group empty, then
#              hands the controllers on and says what the group hands on.
# take-back ends 1, saying why, where it can't, since the daemon would
# then fail to start anyway. hand-on ends 0 even where it can't, saying
# why, so a room still builds, unshared, rather than not at all.
set -euo pipefail
LC_ALL=C

what=${1:?take-back or hand-on}
if (($# >= 2)); then
  group=$2
else
  # 0::/system.slice/nix-daemon.service/.control, from cgroup v2.
  own=$(</proc/self/cgroup)
  own=${own#0::}
  group=/sys/fs/cgroup${own%/.control}
fi
waits=${3:-300}
controllers=(cpu io memory pids)

say() { printf 'builds-share-cores: %s\n' "$*" >&2; }
# Each write is one controller, appended, as the kernel takes each write
# whole wherever it's put.

case ${what} in
take-back)
  handed=$(<"${group}/cgroup.subtree_control")
  for controller in "${controllers[@]}"; do
    [[ " ${handed} " == *" ${controller} "* ]] || continue
    if ! printf -- '-%s\n' "${controller}" >>"${group}/cgroup.subtree_control"; then
      say "${group} wouldn't take back ${controller}, so the daemon can't start in it"
      exit 1
    fi
  done
  ;;
hand-on)
  # The daemon moves aside as it starts, before it serves a connection;
  # 30 s is far past that, and a daemon that never moves (use-cgroups
  # off) is said rather than waited on. The kernel's files say a size of
  # 0 whatever they hold, so whether the group holds a process is read
  # from what its cgroup.procs says; one that can't be read holds one.
  procs=unread
  for ((tries = 0; tries < waits; tries++)); do
    procs=$(<"${group}/cgroup.procs") || procs=unread
    [[ -n ${procs} ]] || break
    sleep 0.1
  done
  if [[ -n ${procs} ]]; then
    say "the daemon never moved out of ${group}, so builds share its cores by thread"
    exit 0
  fi
  refused=()
  for controller in "${controllers[@]}"; do
    printf '+%s\n' "${controller}" >>"${group}/cgroup.subtree_control" ||
      refused+=("${controller}")
  done
  handed=$(<"${group}/cgroup.subtree_control")
  if ((${#refused[@]} > 0)); then
    say "${group} wouldn't hand on ${refused[*]}; it hands on '${handed}'"
  else
    say "each build has a share of its own: ${group} hands on '${handed}'"
  fi
  ;;
*)
  say "'${what//[^0-9A-Za-z-]/?}' is neither take-back nor hand-on"
  exit 1
  ;;
esac
