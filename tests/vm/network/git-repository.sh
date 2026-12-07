# shellcheck shell=bash
# Makes the repository shaper-cap.nix's server serves, at the folder it's
# given: one commit holding 40 MB of random bytes, which no pack
# compresses, so a clone brings about 40 MB down whatever git makes of it.
set -euo pipefail

folder="$1"
if [[ -e "${folder}/HEAD" ]]; then
  exit 0
fi
work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT
git init --quiet "${work}"
head -c 40000000 /dev/urandom >"${work}/pack-sized"
git -C "${work}" add pack-sized
git -C "${work}" -c user.name=server -c user.email=server@example.org \
  commit --quiet --message "Holds 40 MB no pack compresses"
git clone --quiet --bare "${work}" "${folder}"
