#!/usr/bin/env bash
# Lay the records folder for the public branch: the rig's scripts with the names a public
# repository does not carry reworded, the sealed runs' scripts, and the tables. No session
# text goes: the answers, summaries, payloads and session logs stay in the scratch folder.
#
#   records.sh <folder to write>
set -o errexit -o nounset -o pipefail
out=$1
rig=$(dirname "$(readlink -f "$0")")
home=$(dirname "${rig}")
mkdir -p "${out}/rig" "${out}/sealed" "${out}/tables"
for f in pick.py own.mjs side.py score.py relay.py sealed.sh inner.sh sealed_run.py full.sh \
  sealed_table.py rule.py records.sh; do
  sed -E \
    -e 's#/nix/store/[a-z0-9]{32}-[a-z]+-[a-z]+-pi-0\.1\.0#/nix/store/HASH-work-pi#g' \
    -e 's#work-#work-#g' \
    -e 's#work-tools-integration#work-tools-integration#g' \
    -e 's#WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools#WORK_TOOLS_TOKEN_FILE=/run/work-tools/work-tools#g' \
    -e 's#work tools token#work tools token#g' \
    -e 's#PI_ROOM_BAR=[a-z]+#PI_ROOM_BAR=NAME#g' \
    "${rig}/${f}" >"${out}/rig/${f}"
done
cp "${home}"/sealed/scripts/*.json "${out}/sealed/"
cp "${home}"/tables/*.md "${out}/tables/"
