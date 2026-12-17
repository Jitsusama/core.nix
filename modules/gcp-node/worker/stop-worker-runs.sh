# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # ours is a test, and begun, started
# and left only read /proc: none has a failure to stop at.
# Ends, as worker, what a run's sudo began (run-as-worker.sh): $1 is that
# sudo's pid, and $2, where the launcher held the run in a scope of its
# own, that scope's folder of the kernel's control groups, whose every
# process of this account it tells too, however it left its parent, its
# session or its group (KP0L6A 33a35675). The passes below hold a run
# where no scope does. sudo is root's, and with use_pty it starts the
# command in a session of its own, so the node's stop, sent to the
# group the launcher leads, reaches neither (HBZALA b50583fe). This finds every
# process of its own account below that sudo by parent, and every other
# of its account in a session one of those began, so what such a run
# leaves behind that its parent no longer holds is found too. A session
# is begun only by setsid and otherwise its parent's, so each of those
# is in the sudo's or one the run began; the sudo's, which without a
# terminal use_pty makes none of, is its caller's and so maybe other
# runs' too, and is taken whole only when the sudo leads it, which
# neither sudo nor the test's stand-ins do, so no case
# holds that. In a session so shared, where the sudo's caller, the
# launcher, leads the sudo's group, as each does as mycelium starts it,
# it finds every other of its account in that group that the launcher
# didn't begin: with no terminal sudo forks the command into the sudo's
# own group (sudo 1.9.17p2's exec_nopty calls no setpgid), so what a
# run leaves there whose parent is gone is found, and another run, in a
# group of its own, isn't (1OGSE7 a0877ea5 and 3b0bdae0, HBZALA
# 18c840a9). Outside a scope, what a run detaches into a session or a
# group of its own, its parent gone before the stop, is found by no
# pass: a strict or fenced run's ends with bwrap's pid namespace, the
# fence's end (HBZALA 18c840a9, run), and an unfenced one's outlives
# the stop. It tells each the terminate signal once,
# as it is found, looking again until the sudo, all it found and all
# in the scope are gone, so a command sudo had yet to start at the
# stop is found once it starts; and kills what's left once
# `grace` seconds have passed (8 unnamed), within mycelium's ten for a
# stopped run (mycelium's src/run.rs GRACE) and a hold's end
# (src/hold/end.rs). Each process found is kept by its pid and its start
# time, so one whose sudo and parent are gone, and so is found no more,
# is still killed, and a pid the kernel gave again is never signalled;
# the sudo is held to its start time too, so a pid given again to
# another is never walked for what it began. Each stat is read whole and
# parsed past its name's last bracket, since a run may name itself with
# a line's end (1OGSE7 5cb6cb01, HBZALA a5d32cd4). It says at its end
# how many it told and how many it sent the kill signal to.
# Run as worker, it can end nothing but worker's, which the node's
# account runs anything as already, at the unfenced level.
set -o errexit
set -o nounset
set -o pipefail

[[ ($# == 1 || $# == 2) && "${1}" =~ ^[1-9][0-9]*$ ]] || {
  echo "stop-worker-runs: it takes the pid of the sudo that began a run, and its scope's folder where it has one" >&2
  exit 64
}
began=$1
scope=${2-}
[[ -z "${scope}" || "${scope}" =~ ^(/[A-Za-z0-9@_.-]+)*/mycelium-run-[0-9a-f]{32}\.scope$ &&
  "${scope}/" != */../* && "${scope}/" != */./* ]] || {
  echo "stop-worker-runs: a scope is a run's own, mycelium-run-<id>.scope, not ${scope}" >&2
  exit 64
}
grace=${grace:-8}
[[ "${grace}" =~ ^[1-9][0-9]*$ ]] || {
  echo "stop-worker-runs: grace is a count of seconds, not ${grace}" >&2
  exit 64
}

# Whether the process in `folder` is this account's by its real or
# saved id, either of which a signal of this account's is let through by.
ours() {
  local line uid saved
  while IFS= read -r line; do
    [[ "${line}" == Uid:* ]] || continue
    read -r _ uid _ saved _ <<<"${line}"
    [[ "${uid}" == "${UID}" || "${saved}" == "${UID}" ]]
    return
  done <"$1/status" 2>/dev/null
  return 1
}

# Each process of this account that the sudo began, one a line.
begun() {
  local -A parent=() group=() session=() below=() sessions=() aside=()
  local folder pid stat ppid pgrp sid shared more=1
  local -a inScope
  for folder in /proc/[0-9]*; do
    pid=${folder#/proc/}
    stat=''
    { IFS= read -r -d '' stat <"${folder}/stat" || [[ -n "${stat}" ]]; } 2>/dev/null || continue
    # Its name, in brackets, may hold spaces; the fields after it don't.
    read -r _ ppid pgrp sid _ <<<"${stat##*) }"
    parent[${pid}]=${ppid}
    group[${pid}]=${pgrp}
    session[${pid}]=${sid}
  done
  below[${began}]=1
  while ((more)); do
    more=0
    for pid in "${!parent[@]}"; do
      [[ -z "${below[${pid}]-}" && -n "${below[${parent[${pid}]}]-}" ]] || continue
      below[${pid}]=1
      more=1
    done
  done
  unset 'below[${began}]'
  shared=${session[${began}]-}
  [[ "${shared}" != "${began}" ]] || shared=''
  # A group is taken only when the launcher leads the sudo's.
  [[ "${group[${began}]-}" == "${parent[${began}]-}" ]] || shared=''
  # In a shared session, what the sudo's caller began, this among it.
  if [[ -n "${shared}" ]]; then
    aside[${parent[${began}]}]=1
    more=1
    while ((more)); do
      more=0
      for pid in "${!parent[@]}"; do
        [[ -z "${aside[${pid}]-}" && -n "${aside[${parent[${pid}]}]-}" ]] || continue
        aside[${pid}]=1
        more=1
      done
    done
  fi
  for pid in "${!below[@]}"; do
    ours "/proc/${pid}" || continue
    [[ "${session[${pid}]}" == "${shared}" ]] || sessions[${session[${pid}]}]=1
  done
  for pid in "${!session[@]}"; do
    [[ "${pid}" != "$$" && "${pid}" != "${began}" ]] || continue
    [[ -n "${below[${pid}]-}" || -n "${sessions[${session[${pid}]}]-}" ]] ||
      [[ -n "${shared}" && "${session[${pid}]}" == "${shared}" &&
        "${group[${pid}]}" == "${group[${began}]}" && -z "${aside[${pid}]-}" ]] ||
      continue
    ! ours "/proc/${pid}" || echo "${pid}"
  done
  mapfile -t inScope < <(scoped)
  for pid in "${inScope[@]}"; do
    [[ "${pid}" != "$$" && "${pid}" != "${began}" && -z "${below[${pid}]-}" ]] || continue
    ! ours "/proc/${pid}" || echo "${pid}"
  done
}

# Each process in the run's scope, or none where it has none.
scoped() {
  [[ -z "${scope}" ]] || cat -- "${scope}/cgroup.procs" 2>/dev/null || true
}

# When process $1 started, in clock ticks since boot, or nothing once it
# is gone or a zombie.
started() {
  local stat='' rest
  { IFS= read -r -d '' stat <"/proc/$1/stat" || [[ -n "${stat}" ]]; } 2>/dev/null || return 0
  rest=${stat##*) }
  [[ "${rest}" != Z* ]] || return 0
  # The fields after its name begin at the third; its start is the 22nd.
  read -r _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ _ start _ <<<"${rest}"
  echo "${start}"
}

# When the sudo started, or nothing once it is gone.
beganAt=$(started "${began}")
# Whether the sudo is still the one the stop was given.
sudoLives() {
  [[ -n "${beganAt}" && "$(started "${began}")" == "${beganAt}" ]]
}
# Every process found, by pid, and when it started.
declare -A found=()
# Tells each process begun and not found before the terminate signal,
# one gone already passing quietly.
look() {
  local pid start
  local -a now
  sudoLives || [[ -n "$(scoped)" ]] || return 0
  mapfile -t now < <(begun)
  for pid in "${now[@]}"; do
    [[ -z "${found[${pid}]-}" ]] || continue
    start=$(started "${pid}")
    [[ -n "${start}" ]] || continue
    found[${pid}]=${start}
    kill -s TERM "${pid}" 2>/dev/null || true
  done
}
# Each process found that is still the one found, and this account's.
left() {
  local pid
  for pid in "${!found[@]}"; do
    [[ "$(started "${pid}")" == "${found[${pid}]}" ]] || continue
    ! ours "/proc/${pid}" || echo "${pid}"
  done
}

# Says, for the launcher's log, how many it told and how it ended.
said() {
  echo "stop-worker-runs: told ${#found[@]} of sudo ${began}'s to end; $1" >&2
}

# Microseconds, so a machine slow to list its processes is given no
# longer than its grace.
killedAt=$((${EPOCHREALTIME/./} + grace * 1000000))
while :; do
  look
  mapfile -t remaining < <(left)
  ((${#remaining[@]} > 0)) || sudoLives || {
    said "all are gone"
    exit 0
  }
  ((${EPOCHREALTIME/./} < killedAt)) || break
  sleep 0.1
done
look
mapfile -t remaining < <(left)
for pid in "${remaining[@]}"; do
  kill -s KILL "${pid}" 2>/dev/null || true
done
said "sent the kill signal to ${#remaining[@]} left at the grace's end"
