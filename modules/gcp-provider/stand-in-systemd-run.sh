# shellcheck shell=bash
# systemd-run as the provider's checks have provider.sh ask it, beside
# stand-in-ssh.sh: it writes its words down, a line each, in the file
# $STAND_IN_SCOPES names, when that names one. Where $STAND_IN_NO_SCOPE
# is set it makes no scope and fails, as one with no user manager to ask
# does; otherwise it runs the words after its `--`, as the scope it
# stands in for would.
set -u
if [[ -n "${STAND_IN_SCOPES:-}" ]]; then
  (
    IFS=$'\t'
    printf '%s\n' "$*"
  ) >>"${STAND_IN_SCOPES}"
fi
[[ -z "${STAND_IN_NO_SCOPE:-}" ]] || exit 1
while (($# > 0)) && [[ "$1" != -- ]]; do
  shift
done
(($# > 0)) || exit 1
shift
exec "$@"
