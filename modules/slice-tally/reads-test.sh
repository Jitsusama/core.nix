#!/usr/bin/env bash
# Runs slice-tally-read.sh ($1) with said.jq ($2) over control groups made here and an
# nft that stands in for the firewall's: it lists a table holding counts of a slice, of
# a scope in it and of a group that has ended, and keeps what it is told to take out.
# A group's number is its folder's inode, so the listing is made from the folders'.
set -euo pipefail
read=$1 said=$2
work=$(mktemp -d)
trap 'rm -rf "${work}"' EXIT
slice=user.slice/user-1000.slice/user@1000.service/agents.slice
scope=${slice}/mycelium-pi-1a2b3c4d.scope
mkdir -p "${work}/groups/${scope}/deeper" "${work}/run" "${work}/bin"
: >"${work}/groups/cgroup.controllers"
slice_id=$(stat --format %i "${work}/groups/${slice}")
scope_id=$(stat --format %i "${work}/groups/${scope}")
# No folder made here has this number: an inode of the store's is never so high.
ended_id=18446744073709551615
# A group whose name holds a newline, and after it a line that names the ended group's
# number as a path of the group's own choosing.
mkdir "${work}/groups/${slice}/"$'named\n'"${ended_id} stolen"

# A set of that name, as nft lists one, with an element for each three words after the
# name: a group's number, the seconds left of the set's thousand and its bytes. A set
# given none is listed with no elements at all, as nft lists an empty one. Each ends in
# a comma: the listing's last thing is its chain.
set_of() {
  local name=$1 element elements=""
  shift
  while (($# > 0)); do
    printf -v element '{"elem": {"val": "%s", "expires": %s, "counter": {"bytes": %s}}}' \
      "$1" "$2" "$3"
    elements+=${elements:+, }${element}
    shift 3
  done
  printf '  {"set": {"family": "inet", "table": "slice-tally", "name": "%s", ' "${name}"
  printf '"timeout": 1000%s}},\n' "${elements:+, \"elem\": [${elements}]}"
}
# The listing, given what its sent4 and sent5 hold; the rest is the same each time.
listing() {
  echo '{"nftables": ['
  echo '  {"metainfo": {"json_schema_version": 1}},'
  echo '  {"table": {"family": "inet", "name": "slice-tally", "handle": 7}},'
  set_of sent4 "${slice_id}" "$1" "$2"
  set_of sent5 "${scope_id}" "$3" "$4" "${ended_id}" 100 1000
  set_of received4 "${slice_id}" 940 70000
  set_of received5 "${scope_id}" 950 60000
  set_of sent_here4
  set_of sent_here5 "${scope_id}" 970 300
  set_of received_here4 "${ended_id}" 100 9
  set_of received_here5
  echo '  {"chain": {"family": "inet", "table": "slice-tally", "name": "leaving"}}'
  echo ']}'
}
listing 900 5000 960 4000 >"${work}/listed.json"

cat >"${work}/bin/nft" <<EOF
#!/bin/sh
case "\$*" in
"--json list table inet slice-tally") cat "${work}/listed.json" && test ! -e "${work}/down" ;;
"--file -") cat >"${work}/taken-out" ;;
*) echo "nft was asked \$*" >&2; exit 64 ;;
esac
EOF
chmod +x "${work}/bin/nft"
# One read, as the unit runs it.
reads=(
  env "PATH=${work}/bin:${PATH}" "RUNTIME_DIRECTORY=${work}/run"
  "SLICE_TALLY_GROUPS=${work}/groups" "SLICE_TALLY_SAID=${said}" bash "${read}"
)

before=${EPOCHSECONDS}
"${reads[@]}"
after=${EPOCHSECONDS}

fail() {
  echo "$1" >&2
  echo "counters.json holds:" >&2
  cat "${work}/run/counters.json" >&2
  exit 1
}
# What the file says of each group, its since as seconds from the second in $1.
found_from() {
  jq --compact-output --sort-keys --argjson from "$1" '.groups | map_values(.since -= $from)' \
    "${work}/run/counters.json"
}
# What it should say: each group by its path with its number, and what $1 and $2 say
# of the slice's and the scope's since and sent.
wanted_with() {
  jq --null-input --compact-output --sort-keys --arg slice "${slice}" --arg scope "${scope}" \
    --arg slice_id "${slice_id}" --arg scope_id "${scope_id}" \
    --argjson of_slice "$1" --argjson of_scope "$2" '{
      ($slice): ({id: $slice_id, received: 70000, received_here: 0, sent_here: 0} + $of_slice),
      ($scope): ({id: $scope_id, received: 60000, received_here: 0, sent_here: 300} + $of_scope)
    }'
}
first=$(jq .at "${work}/run/counters.json")
((first >= before && first <= after)) || fail "the read says it was made at ${first}, not now"
# Each group by its path, counting since its oldest element was made, with nought for a
# kind it has no element of; the ended group nowhere, and nothing under the path the
# group with a newline in its name chose.
wanted=$(wanted_with '{"since": -100, "sent": 5000}' '{"since": -50, "sent": 4000}')
found=$(found_from "${first}")
[[ ${found} == "${wanted}" ]] || fail "the read says ${found}, not ${wanted}"
# The ended group's two elements are taken out, and no standing group's.
wanted="delete element inet slice-tally sent5 { ${ended_id} }
delete element inet slice-tally received_here4 { ${ended_id} }"
found=$(<"${work}/taken-out")
[[ ${found} == "${wanted}" ]] || fail "nft was told to take out: ${found}"

# A machine that slept: the slice's oldest element has aged no further, as the kernel
# counts it, and by the clock alone its counts would begin later than they did. No
# count of it fell, so its since stands as the last read said it. The scope's count
# fell, as under a table made afresh, so its since is its new oldest element's.
listing 990 5000 999 10 >"${work}/listed.json"
"${reads[@]}"
second=$(jq .at "${work}/run/counters.json")
wanted=$(wanted_with '{"since": -100, "sent": 5000}' \
  "{\"since\": $((second - first - 50)), \"sent\": 10}")
found=$(found_from "${first}")
[[ ${found} == "${wanted}" ]] || fail "once the machine slept and a count fell it says ${found}"

# A group begun again under a path the last file holds has another number, and counts
# since its own oldest element, whatever the group before it there had counted.
jq --compact-output --arg slice "${slice}" '.groups[$slice].id = "1"' \
  "${work}/run/counters.json" >"${work}/run/again.json"
mv "${work}/run/again.json" "${work}/run/counters.json"
"${reads[@]}"
third=$(jq .at "${work}/run/counters.json")
found=$(jq --arg slice "${slice}" '.groups[$slice].since - .at' "${work}/run/counters.json")
[[ ${found} == -60 ]] || fail "a group begun again at ${third} counts since ${found} s from then"

# With no control groups shown, a read fails and takes nothing out.
rm "${work}/groups/cgroup.controllers" "${work}/taken-out"
if "${reads[@]}" 2>/dev/null; then
  fail "a read with no control groups shown passed"
fi
[[ ! -e ${work}/taken-out ]] || fail "a read with no control groups shown took elements out"

# With the firewall down, a listing that is no JSON, an element named by anything but a
# number or one that holds no counter, a read fails, takes nothing out and leaves the
# file as the last read wrote it.
: >"${work}/groups/cgroup.controllers"
kept=$(<"${work}/run/counters.json")
one='{"nftables": [{"set": {"table": "slice-tally", "name": "sent4", "timeout": 1000, "elem": ['
for broken in down listing name counter; do
  case ${broken} in
  down) : >"${work}/down" ;;
  listing) rm "${work}/down" && echo '{"nftables": [' >"${work}/listed.json" ;;
  name)
    echo "${one}{\"elem\": {\"val\": \"a.slice } ; flush ruleset ; \", \"expires\": 9," \
      '"counter": {"bytes": 1}}}]}}]}' >"${work}/listed.json"
    ;;
  counter) echo "${one}{\"elem\": {\"val\": \"${slice_id}\", \"expires\": 9}}]}}]}" \
    >"${work}/listed.json" ;;
  *) ;;
  esac
  if "${reads[@]}" 2>/dev/null; then
    fail "a read passed with the firewall's ${broken} broken"
  fi
  [[ ! -e ${work}/taken-out ]] || fail "a read with a broken ${broken} took elements out"
  found=$(<"${work}/run/counters.json")
  [[ ${found} == "${kept}" ]] || fail "a read with a broken ${broken} wrote the file"
done
