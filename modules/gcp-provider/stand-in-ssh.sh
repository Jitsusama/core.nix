# shellcheck shell=bash
# ssh as the provider's checks have provider.sh ask it, beside
# stand-in-gcloud.sh, writing down its words where gcloud's stand-in
# does, a line each: `ssh-check` for an `-O check`, `ssh-exit` for an
# `-O exit`, `ssh-master` for a master it is asked to start,
# `ssh-reach` for a word asked through a master with no way to dial
# but it, and `ssh` for a call.
#
# A master is a file at its ControlPath saying `master`, which a check
# finds or not, as it finds a socket a master answers at, or `deaf`, a
# master whose path is dead: a check finds it, as one never leaves this
# machine, but a word asked through it never comes back. Anything else
# there is a socket left by a master ended. An exit ends a master,
# taking its file. A master asked to start
# over one does as OpenSSH does, which says the socket already exists,
# turns sharing off and carries on: it dials, binds nothing, and lives
# on as a connection no call can share, its tunnel's id written to the
# file $STAND_IN_UNSHARED names. A master takes
# $STAND_IN_MASTER_DIALS seconds to dial, once that is set, or dials
# for as long as the file $STAND_IN_MASTER_HELD names is there, a
# minute at most, so a case holds a dial open by no clock, and its
# tunnel starts as the dial begins, as ssh's ProxyCommand does, not
# once it has ended. Once $STAND_IN_MASTER_SILENT is set, its dial
# brings no greeting: it fails as ssh does, binding nothing, its
# tunnel opened all the same. A master started, or a call with
# ControlMaster=auto finding none, as ssh's own dials one as it goes,
# leaves a tunnel, as the gcloud under a master is: a process that lives
# on with nothing of the caller's open, its id written to the file
# $STAND_IN_TUNNELS names, when it names one. Started, a master goes on
# as ssh's -f does, back to whoever started it.
#
# A call answers $FAR_ANSWERS on its output, as a run's command there
# would, and says $FAR_SAYS on its error output, as a VM's end of a link
# could, then $FAR_SAYS_LAST with no line's end, as one cut off mid-line
# leaves it, and, once $FAR_LINGERS names a fifo, leaves a child holding
# that output, and nothing else of its own, until a line is written
# there, as the tunnel's helper may hold it past ssh's end. Once
# $STAND_IN_CALL_HOLDS is set it then waits that many seconds, as a call
# under way does.
set -u
: "${ASKED:?the check names where gcloud and ssh write down their words}"

kind=ssh path="" auto=no last=""
for word in "$@"; do
  case "${last} ${word}" in
  "-O check") kind=ssh-check ;;
  "-O exit") kind=ssh-exit ;;
  *" ProxyCommand=false") kind=ssh-reach ;;
  *" ControlMaster=yes") kind=ssh-master ;;
  *" ControlMaster=auto") auto=yes ;;
  *" ControlPath="*) path=${word#ControlPath=} ;;
  *) ;;
  esac
  last=${word}
done
(
  IFS=$'\t'
  printf '%s\t%s\n' "${kind}" "$*"
) >>"${ASKED}"

# A tunnel, as a master leaves one, its id written to the file $1 where
# that names one.
tunnel() {
  [[ -n "$1" ]] || return 0
  # Ten minutes outlast every case, each of which ends its tunnels.
  sleep 600 >/dev/null 2>&1 &
  printf '%s\n' "$!" >>"$1"
}

case ${kind} in
ssh-check)
  said=""
  [[ -z "${path}" ]] || read -r said 2>/dev/null <"${path}" || true
  [[ "${said}" = master || "${said}" = deaf ]] || exit 255
  ;;
ssh-exit)
  said=""
  [[ -z "${path}" ]] || read -r said 2>/dev/null <"${path}" || true
  [[ "${said}" = master || "${said}" = deaf ]] || exit 255
  rm -f "${path}"
  ;;
ssh-reach)
  said=""
  [[ -z "${path}" ]] || read -r said 2>/dev/null <"${path}" || true
  # A word through a dead path waits on an answer that never comes; a
  # minute is past any bound the provider sets on it.
  [[ "${said}" != deaf ]] || exec sleep 60
  [[ "${said}" = master ]] || exit 255
  # The place's answer: a refusal, as mycelium's to a join of no
  # session, comes back as well as a run does.
  exit 1
  ;;
ssh-master)
  [[ -n "${path}" ]] || exit 255
  if [[ -e "${path}" ]]; then
    tunnel "${STAND_IN_UNSHARED:-}"
    exit 0
  fi
  tunnel "${STAND_IN_TUNNELS:-}"
  [[ -z "${STAND_IN_MASTER_SILENT:-}" ]] || exit 255
  [[ -z "${STAND_IN_MASTER_DIALS:-}" ]] || sleep "${STAND_IN_MASTER_DIALS}"
  if [[ -n "${STAND_IN_MASTER_HELD:-}" ]]; then
    for _ in $(seq 600); do
      [[ -e "${STAND_IN_MASTER_HELD}" ]] || break
      sleep 0.1
    done
  fi
  printf 'master\n' >"${path}"
  ;;
*)
  if [[ "${auto}" = yes && -n "${path}" && ! -e "${path}" ]]; then
    tunnel "${STAND_IN_TUNNELS:-}"
    printf 'master\n' >"${path}"
  fi
  [[ -z "${FAR_ANSWERS:-}" ]] || printf '%s\n' "${FAR_ANSWERS}"
  [[ -z "${FAR_SAYS:-}" ]] || printf '%s\n' "${FAR_SAYS}" >&2
  [[ -z "${FAR_SAYS_LAST:-}" ]] || printf '%s' "${FAR_SAYS_LAST}" >&2
  if [[ -n "${FAR_LINGERS:-}" ]]; then
    exec >/dev/null
    read -r _ <"${FAR_LINGERS}" &
  fi
  [[ -z "${STAND_IN_CALL_HOLDS:-}" ]] || sleep "${STAND_IN_CALL_HOLDS}"
  ;;
esac
