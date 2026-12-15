# shellcheck shell=bash
# Reads the refresh's unit as home-manager wrote it for a machine that
# turns on saying how each review was asked, and for one that leaves it
# off, and fails unless only the first tells repos to say it.
# modules/repos/checks.nix says why.
# usage: repos-says-how-a-review-was-asked-only-when-turned-on.sh <unit on> <unit off>
set -euo pipefail

on=$1
off=$2
wanted=Environment=REPOS_RECEPTOR_SAYS_ASKED=1
if ! grep -qxF "$wanted" "$on"; then
  echo "repos-refresh.service doesn't say how a review was asked where it's turned on:" >&2
  grep -F REPOS_RECEPTOR_SAYS_ASKED "$on" >&2 || echo "it names no such setting" >&2
  exit 1
fi
if grep -qF REPOS_RECEPTOR_SAYS_ASKED "$off"; then
  echo "repos-refresh.service says how a review was asked where it's left off:" >&2
  grep -F REPOS_RECEPTOR_SAYS_ASKED "$off" >&2
  exit 1
fi
