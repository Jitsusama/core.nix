#!/usr/bin/env bash
# The test of takes-each-receptor-s-say.sh, against a stand-in mycelium
# that keeps a receptor's saying in the two files the script reads. One
# that keeps who put a change up whole passes, for a login and for an
# address. One that keeps none, an address's host alone, its name
# alone, the author with a letter more at either end, or with another
# letter where a `.` stands, fails naming the item, and says where else
# to look only where an item by an address failed: a login's failure
# beside an address kept whole says none. One that refuses an address's
# item outright, as a mycelium from before addresses would, fails
# naming the saying and how it ended, and says where else to look. One
# that keeps another state than was said fails naming the saying. A
# table of no line fails, saying it asked nothing. The stand-in can't
# show whether the locked mycelium parts a say where the script does:
# the rows in checks.nix passing on the lock show that.
#
#   tests/takes-each-receptor-s-say.sh TAKES-EACH-RECEPTOR-S-SAY
set -euo pipefail

script=$1
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
# Each thing found wrong, so one run says them all.
wrong=()

# The stand-in takes `receptors say SOURCE --state STATE --item ITEM`
# among its words, and keeps of who put the change up what KEEPS says:
# `refuses` ends 64 on an address's item and keeps a login whole,
# `no-login` keeps an address whole and no login, and `restates` keeps
# each author whole under another state than was said.
printf '#!%s\n' "${BASH}" >"${work}/mycelium"
cat >>"${work}/mycelium" <<'EOF_STAND_IN'
set -euo pipefail
source='' state='' item=''
while [ $# -gt 0 ]; do
  case $1 in
    say) source=$2 ;;
    --state) state=$2 ;;
    --item) item=$2 ;;
    *) ;;
  esac
  shift
done
author=${item#*@}
keeps=${KEEPS}
case ${KEEPS}:${author} in
  refuses:*@*)
    echo "an item's author is a login" >&2
    exit 64
    ;;
  refuses:* | no-login:*@*) keeps=whole ;;
  no-login:*) keeps=none ;;
  restates:*)
    keeps=whole
    state=quiet
    ;;
  *) ;;
esac
kept=${XDG_STATE_HOME}/mycelium/receptors
mkdir -p "${kept}"
printf '{"state":"%s","counts":{"hour":1,"today":2,"addressed":0}}\n' "${state}" \
  >"${kept}/${source}.json"
case ${keeps} in
  whole) by=${author} ;;
  none) by='' ;;
  host) by=${author##*@} ;;
  name) by=${author%%@*} ;;
  longer) by=${author}x ;;
  later) by=x${author} ;;
  dotless) by=${author//./x} ;;
  *) exit 64 ;;
esac
if [ -n "${by}" ]; then
  printf '[{"change":"%s","by":"%s"}]\n' "${item%%@*}" "${by}" >"${kept}/${source}.items.json"
else
  printf '[{"change":"%s"}]\n' "${item%%@*}" >"${kept}/${source}.items.json"
fi
EOF_STAND_IN
chmod +x "${work}/mycelium"

# A line of a table: the source, the state, then the words, by tabs.
line() {
  printf '%s\t%s\treceptors\tsay\t%s\t--state\t%s\t--item\t%s\n' "$1" "$2" "$1" "$2" "$3"
}
login='someone/thing#1@Some-one7'
address='someone/thing#1@Grey.Heron@harbour.example'
line github reading "${login}" >"${work}/logins"
{
  line github reading "${login}"
  line reviews reading "${address}"
} >"${work}/both"
elsewhere='how this script reads who wrote it'

# Runs the script on the table named, the stand-in keeping what is
# named, and keeps what it said and how it ended. The script's own
# work goes under this test's, which is removed as it ends.
runs() {
  ended=0
  said=$(KEEPS=$1 TMPDIR=${work} "${BASH}" "${script}" "${work}/mycelium" "${work}/$2" 2>&1) ||
    ended=$?
}

runs whole both
[[ ${ended} == 0 ]] || wrong+=("a mycelium that keeps each author whole failed: ${said}")

for keeps in none host name longer later dotless; do
  runs "${keeps}" both
  [[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps ${keeps} of who put a change up passed")
  [[ ${said} == *"took ${address} and didn't keep who wrote it"* ]] ||
    wrong+=("kept as ${keeps}, the address's item isn't named: ${said}")
  [[ ${said} == *"${elsewhere}"* ]] ||
    wrong+=("kept as ${keeps}, an address's failure doesn't say where else to look")
done

# A login holds no `@`, so only what drops or adds to it misreads one.
for keeps in none longer later; do
  runs "${keeps}" logins
  [[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps ${keeps} of a login passed")
  [[ ${said} == *"took ${login} and didn't keep who wrote it"* ]] ||
    wrong+=("kept as ${keeps}, the login's item isn't named: ${said}")
  [[ ${said} != *"${elsewhere}"* ]] || wrong+=("a login's failure was told as an address's")
done

# The address's line passes here, so only the line that failed counts.
runs no-login both
[[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps no login beside an address passed")
[[ ${said} == *"took ${login} and didn't keep who wrote it"* ]] ||
  wrong+=("beside an address kept whole, the login's item isn't named: ${said}")
[[ ${said} != *"took ${address} and"* ]] ||
  wrong+=("an address kept whole was told as not kept: ${said}")
[[ ${said} != *"${elsewhere}"* ]] ||
  wrong+=("a login's failure beside an address kept whole was told as the address's")

# A mycelium from before addresses refuses one, and keeps nothing.
runs refuses both
[[ ${ended} != 0 ]] || wrong+=("a mycelium that refuses an address's item passed")
[[ ${said} == *"ended 64 on a receptor's saying:"*"--item ${address}"* ]] ||
  wrong+=("a refused saying isn't named with how it ended: ${said}")
[[ ${said} == *"an item's author is a login"* ]] ||
  wrong+=("what a refusing mycelium said isn't passed on: ${said}")
[[ ${said} == *"${elsewhere}"* ]] ||
  wrong+=("a refused address's failure doesn't say where else to look")
[[ ${said} != *"--item ${login}"* ]] ||
  wrong+=("a login's saying that was taken was told as failed: ${said}")

runs restates logins
[[ ${ended} != 0 ]] || wrong+=("a mycelium that keeps another state than was said passed")
[[ ${said} == *"took a receptor's saying and kept another:"*"--item ${login}"* ]] ||
  wrong+=("a saying kept under another state isn't named: ${said}")
[[ ${said} == *'"state":"quiet"'* ]] ||
  wrong+=("what was kept in place of the state said isn't shown: ${said}")

: >"${work}/empty"
runs whole empty
[[ ${ended} != 0 ]] || wrong+=("a table that asks nothing passed")
[[ ${said} == *"no receptor's saying was given"* ]] ||
  wrong+=("a table that asks nothing failed for another reason: ${said}")

if [[ ${#wrong[@]} -gt 0 ]]; then
  printf 'FAIL: %s\n' "${wrong[@]}" >&2
  exit 1
fi
