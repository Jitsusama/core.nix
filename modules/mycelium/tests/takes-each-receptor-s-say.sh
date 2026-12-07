#!/usr/bin/env bash
# The test of takes-each-receptor-s-say.sh, against a stand-in mycelium
# that keeps a receptor's saying in the two files the script reads. One
# that keeps who put a change up whole passes, for a login and for an
# address. One that keeps none, an address's host alone, its name
# alone, the author with a letter more at either end, or with another
# letter where a `.` stands, fails naming the item, and says where else
# to look only where an item by an address failed. A table of no line
# fails, since it asked nothing. The stand-in can't show whether the
# locked mycelium parts a say where the script does: the rows in
# checks.nix passing on the lock show that.
#
#   tests/takes-each-receptor-s-say.sh TAKES-EACH-RECEPTOR-S-SAY
set -euo pipefail

script=$1
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
# Each thing found wrong, so one run says them all.
wrong=()

# The stand-in takes `receptors say SOURCE --state STATE --item ITEM`
# among its words, and keeps of who put the change up what KEEPS says.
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
kept=${XDG_STATE_HOME}/mycelium/receptors
mkdir -p "${kept}"
printf '{"state":"%s","counts":{"hour":1,"today":2,"addressed":0}}\n' "${state}" \
  >"${kept}/${source}.json"
author=${item#*@}
case ${KEEPS} in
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
# named, and keeps what it said and how it ended.
runs() {
  ended=0
  said=$(KEEPS=$1 "${BASH}" "${script}" "${work}/mycelium" "${work}/$2" 2>&1) || ended=$?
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

: >"${work}/empty"
runs whole empty
[[ ${ended} != 0 ]] || wrong+=("a table that asks nothing passed")

if [[ ${#wrong[@]} -gt 0 ]]; then
  printf 'FAIL: %s\n' "${wrong[@]}" >&2
  exit 1
fi
