# shellcheck shell=bash # writeShellApplication gives it bash.
# The node's own account of how its realm stands, `mycelium health`'s one
# JSON line, kept where any seat may read it, so a seat, a room's cell or
# the person reads a room's links and what went over each without the
# node's account (KP0L6A f1bb47e4). mycelium runs it each minute
# (nixos.nix's mycelium-health), of the realm root kept of the metadata.
# It names machines and counts and nothing secret. Written whole beside
# the file and renamed in, so a reader never takes half a line; a read
# that fails or says nothing but blanks leaves the last one as it was and
# fails the run, saying why in one line that holds what the node said, so
# its journal says it; what the node says beside a line it gives is said
# in one line too (1OGSE7 f0bfdb9e).
set -euo pipefail
# Asked what it does, it says so and does nothing.
case ${1-} in
-h | --help)
  cat <<'EOF'
mycelium-health  keeps a node's health line

USAGE
  mycelium-health

  Run by the mycelium account's manager each minute. It
  asks the node of the realm the folder its unit names
  holds how its links stand and keeps the one line whole
  in /run/room-bar/health.json, for any account to read.

EXIT
  1 no realm is kept, or the node gave no line, and the
  last line kept stays as it was
EOF
  exit 0
  ;;
*) ;;
esac
health=${HEALTH_FILE:-/run/room-bar/health.json}
realm=$(<"${said:?}/realm")
[[ ${realm} =~ ^[a-z0-9][a-z0-9-]*$ ]] || {
  printf 'mycelium-health: no realm is named in the metadata\n' >&2
  exit 1
}
# health answers within 10 s whenever the node can be read; 15 s lets a
# slow one finish and still ends a hang well inside the minute, and one
# that holds past its end is killed 5 s on. That kill takes timeout
# too, which bash would report on a line of its own, so the group says
# nothing but what mycelium says, which is kept to be said on one line.
kept=$(mktemp "${health%/*}/.health.XXXXXX")
trap 'rm -f -- "${kept}"' EXIT
answered=yes
why=$({ timeout -k 5 15 "${mycelium:?}" --realm "${realm}" health --steer /var/lib/mycelium-steer >"${kept}" 2>&3 3>&-; } 3>&1 2>/dev/null) || answered=
why=${why//[$'\n\r\t']/ }
said=${why:+ (the node said: ${why})}
[[ -n ${answered} ]] || {
  printf 'mycelium-health: the node could not be read, so %s is left as it was%s\n' "${health}" "${said}" >&2
  exit 1
}
answer=$(<"${kept}")
[[ ${answer} == *[^[:space:]]* ]] || {
  printf 'mycelium-health: the node said nothing, so %s is left as it was%s\n' "${health}" "${said}" >&2
  exit 1
}
[[ -z ${why} ]] || printf 'mycelium-health: the node said: %s\n' "${why}" >&2
chmod 0644 "${kept}"
mv -f -- "${kept}" "${health}"
trap - EXIT
