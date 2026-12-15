# shellcheck shell=bash
# Reads the refresh's unit as home-manager wrote it and fails unless it
# gives repos the declared teams as the one line it was asked to, so a
# change asking one of them is counted as one asking the login.
# modules/repos/checks.nix says why.
# usage: repos-is-told-the-declared-teams.sh <unit> <the Environment= line wanted>
set -euo pipefail

unit=$1
wanted=$2
if ! grep -qxF "$wanted" "$unit"; then
  echo "repos-refresh.service doesn't give the declared teams as one word:" >&2
  grep -F REPOS_RECEPTOR_TEAMS "$unit" >&2 || echo "it gives no teams at all" >&2
  exit 1
fi
