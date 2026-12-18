# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-list-says-every-rented-machine: gcp-provider's list
# (list.sh), through stand-in-gcloud.sh.
#
# - It asks Compute Engine once, within twenty seconds and killed five
#   on, of the provider's project, naming the account by a word of the
#   call and asking for its warnings, and changes nothing there or here.
# - It says one line of JSON for each VM named as the provider names
#   them, by name: none of none, and those another machine made as its
#   own, since it reads no place's folder.
# - An agent's spot machine, an agents' room and the person's kept
#   machine each say their zone, the shape that stands, the person's as
#   its keep answered it, their type's cores and memory in bytes, who
#   asked for them and the size of their disks.
# - A stopped or suspended one is `stopped` and says since when; one
#   that runs is `running` and says no stop, though it stopped before;
#   one on its way down is `stopping`, and any other status `making`,
#   one whose name a way down's holds among them.
#   `since` is its last start, or of one never started its making.
#   Each says the store hash its last stop labelled it with, or null.
# - A type with no shape here says no shape, cores or memory, a type
#   with no shape of the kind that stands its type's last, a name with
#   no asker's fold no asker, and a name in two zones a line for each,
#   rather than failing the rest.
# - A read refused, cut off, warned of as short of a zone in plain or
#   structured lines or ones that open with their time, said then with
#   every line gcloud gave, saying
#   nothing, saying no list or listing a machine with no name, status,
#   zone or disks says no machine at all and ends 1. Only a stopped
#   machine may say no disks: every one may be taken off it, and it
#   then rents none.
# - Asked `--mark WORD` for an asker, it says only the places that
#   bear the mark, each as list says it, running or stopped, by the
#   same one read, and changes nothing. A machine that bears the mark
#   and is no place made here for that asker, one another machine
#   made, another instance under a place's name or a place made for
#   another asker, is passed over and named on its error output with
#   why, which of those it is, and the places that hold are said all
#   the same, ending 0. A
#   name that is no place's is passed over before any folder is read
#   by it. No asker said, or a mark no place could bear, asks the
#   cloud nothing.
# - It takes no other word.
#
#   bash a-list-says-every-rented-machine.sh PROVIDER
set -euo pipefail

provider=$1
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-list-says-every-rented-machine: %s\n--- it said:\n' "$1" >&2
  cat "${work}/listed" "${work}/said" >&2 || true
  printf -- '--- gcloud was asked:\n' >&2
  cat "${ASKED}" >&2
  exit 1
}

# Asks for the list with the words given, keeping what it said, and says
# how it ended.
list() {
  local ended=0
  "${provider}" list "$@" >"${work}/listed" 2>"${work}/said" || ended=$?
  printf '%s\n' "${ended}"
}

# How many times gcloud was asked to list every VM here as list asks.
reads() {
  grep -c '^rented within	' "${ASKED}" || true
}

# Whether the line listed of the place $1 is what the jq test $2 says.
says() {
  jq -e --arg place "$1" "select(.place == \$place) | $2" "${work}/listed" >/dev/null
}

# Lists what Compute Engine would say as the words $1, ending as $2.
list_of() {
  printf '%s\n' "$1" >"${work}/rented"
  RENTED_SAID=${work}/rented RENTED_ENDS=${2:-0} list
}

# None rented: no line, one read within twenty seconds.
[[ "$(list)" = 0 ]] || fail "a list of no machine failed"
[[ ! -s "${work}/listed" ]] || fail "it listed a machine where none is rented"
[[ "$(reads)" = 1 ]] || fail "it read Compute Engine other than once"
grep -qx 'rented within	timeout -k 5 20' "${ASKED}" ||
  fail "its one read wasn't held to twenty seconds and killed five on"
grep -qx 'rented as	word	of	made-up-project	saying	warning' "${ASKED}" ||
  fail "its one read didn't name the account by a word, the provider's project and its warnings"

# An agent's spot machine, since stopped; an agents' room; and the
# person's, kept, which its keep stops and starts again.
spot=$(MYCELIUM_ASKER=Some-Agent_7 "${provider}" make c3-standard-8-spot --lasting 600 | jq -r .place) ||
  fail "it made nothing for an agent"
room=$(MYCELIUM_ASKER=Roomer "${provider}" make c3-standard-22-room --lasting 600 | jq -r .place) ||
  fail "it made no room"
kept=$(MYCELIUM_ASKER=person "${provider}" make c3-standard-8-spot --lasting 600 | jq -r .place) ||
  fail "it made nothing for the person"
MYCELIUM_ASKER=Some-Agent_7 "${provider}" stop "${spot}" >/dev/null || fail "the agent's machine wasn't stopped"
kept_as=$(MYCELIUM_ASKER=person "${provider}" keep "${kept}" --lasting 0 | jq -r .shape) ||
  fail "the person's machine wasn't kept"
# Its last start and its last stop are set apart from its making and
# from each other, so no two of them fall in one second by chance.
touch -d "@$((${kept##*-} + 40))" "${CLOUD}-beside/${kept}.last-stop"
touch -d "@$((${kept##*-} + 77))" "${CLOUD}-beside/${kept}.started"
before=$(grep -Evc '^rented (within|as)	' "${ASKED}" || true)
changed=$(find "${state}" "${CLOUD}" "${CLOUD}-beside" -printf '%p %T@\n' | sort)

[[ "$(list)" = 0 ]] || fail "a list of three machines failed"
[[ "$(reads)" = 2 ]] || fail "a list read Compute Engine other than once"
[[ "$(grep -Evc '^rented (within|as)	' "${ASKED}" || true)" = "$((before + 1))" ]] ||
  fail "a list asked Compute Engine for more than its one read"
[[ "$(find "${state}" "${CLOUD}" "${CLOUD}-beside" -printf '%p %T@\n' | sort)" = "${changed}" ]] ||
  fail "a list changed something here or in the cloud"
[[ "$(wc -l <"${work}/listed")" = 3 ]] || fail "it listed other than three lines for three machines"
[[ "$(jq -r .place "${work}/listed")" = "$(printf '%s\n' "${spot}" "${room}" "${kept}" | sort)" ]] ||
  fail "it didn't list the three by name"
jq -es 'all(.[]; keys == ["asker", "cores", "disks_gib", "machine", "memory", "place", "room", "shape",
  "since", "state", "status", "stopped_since", "stopped_system", "zone"] and .machine == .place)' "${work}/listed" >/dev/null ||
  fail "a line holds other than its fourteen parts"
for made in "${spot}" "${room}" "${kept}"; do
  says "${made}" ".zone == \"$(head -n 1 "${CLOUD}/${made}")\"" ||
    fail "${made} didn't say the zone it stands in"
done
# The second $1 as Compute Engine says a time.
said_at() {
  date -u -d "@$1" +%Y-%m-%dT%H:%M:%S.000-00:00
}
# The GiB of the disks the VM $1 was made with, as its make asked the
# cloud for them: its boot disk and its data disk.
disks_of() {
  local size sum=0
  while read -r size; do
    sum=$((sum + size))
  done <"${CLOUD}-beside/$1.disks"
  printf '%s\n' "${sum}"
}
[[ "$(wc -l <"${CLOUD}-beside/${spot}.disks")" = 2 && "$(disks_of "${spot}")" -gt 0 ]] ||
  fail "a make asked the cloud for other than a boot disk and a data disk"
says "${spot}" '.room == false and .shape == "c3-standard-8-spot" and .cores == 8
  and .memory == 34359738368 and .state == "stopped" and .status == "TERMINATED"
  and .asker == "someagent7" and (.stopped_since | type) == "string"' ||
  fail "the agent's stopped spot machine wasn't said as one"
says "${spot}" ".since == \"$(said_at "${spot##*-}")\"" ||
  fail "a machine never started again didn't say its making as its start"
stopped_at=$(stat -c %Y "${CLOUD}-beside/${spot}.last-stop")
says "${spot}" ".stopped_since == \"$(said_at "${stopped_at}")\"" ||
  fail "a stopped machine didn't say when Compute Engine says it stopped"
for made in "${spot}" "${room}" "${kept}"; do
  says "${made}" ".disks_gib == $(disks_of "${made}")" ||
    fail "${made} didn't say the size of the disks it was made with"
done
says "${room}" '.room == true and .shape == "c3-standard-22-room" and .cores == 22
  and .memory == 94489280512 and .state == "running" and .status == "RUNNING"
  and .stopped_since == null and .asker == "roomer"' ||
  fail "the agents' room wasn't said as one"
says "${kept}" ".room == false and .shape == \"${kept_as}\" and .cores == 8
  and .state == \"running\" and .stopped_since == null and .asker == \"person\"" ||
  fail "the person's kept machine, which stopped before it ran, wasn't said as keep answers it"
says "${kept}" ".since == \"$(said_at "$((${kept##*-} + 77))")\"" ||
  fail "a machine started again didn't say its last start"

# Another machine's provider, holding none of their folders, lists them
# as this one does.
cp "${work}/listed" "${work}/here"
mkdir -p "${work}/elsewhere/kept-apart/gcp-provider"
[[ "$(XDG_STATE_HOME=${work}/elsewhere list)" = 0 ]] || fail "a machine that made none of them couldn't list them"
cmp -s "${work}/here" "${work}/listed" || fail "a machine that made none of them listed them otherwise"

# What Compute Engine may say that the stand-in's cloud doesn't.
at='"creationTimestamp": "2026-12-01T12:46:31.453-08:00"'
in_z='"zone": "https://compute/zones/z"'
one_disk='"disks": [{"diskSizeGb": "100"}]'
[[ "$(list_of "[
  {\"name\": \"made-gcp-machine-c-3\", \"status\": \"STAGING\", ${at}, ${in_z}, ${one_disk},
   \"machineType\": \"https://compute/zones/z/machineTypes/c3-standard-22\",
   \"scheduling\": {\"provisioningModel\": \"SPOT\"}},
  {\"name\": \"made-gcp-machine-a-1\", \"status\": \"PENDING_STOP\", ${at}, ${in_z}, ${one_disk},
   \"machineType\": \"https://compute/zones/z/machineTypes/c3-standard-8\",
   \"scheduling\": {\"provisioningModel\": \"SPOT\"}},
  {\"name\": \"made-gcp-machine-a-1\", \"status\": \"RUNNING\", ${at},
   \"zone\": \"https://compute/zones/y\",
   \"lastStartTimestamp\": \"2026-12-04T11:53:43.264-08:00\",
   \"lastStopTimestamp\": \"2026-12-04T01:43:00.681-08:00\",
   \"machineType\": \"https://compute/zones/y/machineTypes/n2-standard-96\",
   \"labels\": {\"mycelium-machine\": \"room\", \"mycelium-stopped-system\": \"0123456789abcdfghijklmnpqrsvwxyz\"}, \"scheduling\": {\"provisioningModel\": \"STANDARD\"},
   \"disks\": [{\"diskSizeGb\": \"200\"}, {\"diskSizeGb\": \"1000\"}]},
  {\"name\": \"made-gcp-machine-b-2\", \"status\": \"SUSPENDED\", ${at}, ${in_z}, ${one_disk},
   \"lastStopTimestamp\": \"2026-12-02T01:43:00.681-08:00\",
   \"lastSuspendedTimestamp\": \"2026-12-04T01:43:00.681-08:00\",
   \"machineType\": \"https://compute/zones/z/machineTypes/c3-standard-22\",
   \"labels\": {\"mycelium-machine\": \"joel\"}, \"scheduling\": {\"provisioningModel\": \"STANDARD\"}},
  {\"name\": \"made-gcp-machine-d-4\", \"status\": \"RUNNING\", ${at}, ${in_z}, \"disks\": [],
   \"machineType\": \"https://compute/zones/z/machineTypes/n2-standard-96\",
   \"labels\": {\"mycelium-machine\": \"joel\"}, \"scheduling\": {\"provisioningModel\": \"STANDARD\"}},
  {\"name\": \"made-gcp-machine-e-5\", \"status\": \"PROVISIONING\", ${at}, ${in_z}, ${one_disk},
   \"machineType\": \"https://compute/zones/z/machineTypes/c3-standard-8\",
   \"scheduling\": {\"provisioningModel\": \"SPOT\"}},
  {\"name\": \"made-gcp-machine-f-6\", \"status\": \"PENDING\", ${at}, ${in_z}, ${one_disk},
   \"machineType\": \"https://compute/zones/z/machineTypes/c3-standard-8\",
   \"scheduling\": {\"provisioningModel\": \"SPOT\"}},
  {\"name\": \"made-gcp-machine-node-standin\", \"status\": \"STOPPING\", ${at}, ${in_z}, ${one_disk},
   \"machineType\": \"https://compute/zones/z/machineTypes/e2-medium\"}
]")" = 0 ]] || fail "a list of what Compute Engine may say failed"
[[ "$(jq -r '"\(.place)/\(.zone)"' "${work}/listed" | paste -sd' ')" = \
  'made-gcp-machine-a-1/y made-gcp-machine-a-1/z made-gcp-machine-b-2/z made-gcp-machine-c-3/z made-gcp-machine-d-4/z made-gcp-machine-e-5/z made-gcp-machine-f-6/z made-gcp-machine-node-standin/z' ]] ||
  fail "it listed machines Compute Engine said out of order other than by name and zone"
# Whether the line listed of the place $1 in the zone $2 is what the jq
# test $3 says.
says_in() {
  jq -e --arg place "$1" --arg zone "$2" \
    "select(.place == \$place and .zone == \$zone) | $3" "${work}/listed" >/dev/null
}
says_in made-gcp-machine-a-1 y '.shape == "n2-standard-96-room" and .cores == 96 and .memory == 412316860416
  and .room == true and .state == "running" and .stopped_since == null
  and .since == "2026-12-04T11:53:43.264-08:00" and .disks_gib == 1200 and .asker == "a"
  and .stopped_system == "0123456789abcdfghijklmnpqrsvwxyz"' ||
  fail "a 96-core room that runs, stopped once before, wasn't said as running since its last start, on the system its stop labelled"
says_in made-gcp-machine-a-1 z '.shape == "c3-standard-8-spot" and .state == "stopping"
  and .status == "PENDING_STOP" and .stopped_since == null and .disks_gib == 100' ||
  fail "a spot machine of the same name in another zone, being taken back, wasn't said as stopping there"
says made-gcp-machine-b-2 '.shape == "c3-standard-22" and .room == false and .state == "stopped"
  and .status == "SUSPENDED" and .stopped_since == "2026-12-04T01:43:00.681-08:00"
  and .since == "2026-12-01T12:46:31.453-08:00" and .disks_gib == 100 and .stopped_system == null' ||
  fail "the person's suspended machine, stopped once before, wasn't said as stopped since it was suspended"
for made in made-gcp-machine-e-5 made-gcp-machine-f-6; do
  says "${made}" '.state == "making" and .stopped_since == null' ||
    fail "${made}, whose status a way down's name holds, wasn't said as making"
done
says made-gcp-machine-c-3 '.shape == "c3-standard-22-spot" and .state == "making" and .status == "STAGING"
  and .stopped_since == null' || fail "a spot machine being started wasn't said as making"
says made-gcp-machine-d-4 '.shape == "n2-standard-96-room" and .room == false and .cores == 96
  and .disks_gib == 0' ||
  fail "the person's own room, labelled no agents' room and holding no disk, wasn't said as its type's shape"
says made-gcp-machine-node-standin '.shape == null and .cores == null and .memory == null
  and .asker == null and .state == "stopping" and .status == "STOPPING" and .room == false' ||
  fail "a machine of no shape here, named for no asker, wasn't said with those unsaid"

# A read that can't be trusted whole says no machine.
unsaid() {
  [[ "$1" = 1 ]] || fail "$2 didn't end 1"
  [[ ! -s "${work}/listed" ]] || fail "$2 still listed a machine"
  grep -q 'none is said' "${work}/said" || fail "$2 didn't say that none is said"
  [[ -z "${3:-}" ]] || grep -q "$3" "${work}/said" || fail "$2 didn't say why: $3"
}
whole="{\"name\": \"made-gcp-machine-a-1\", \"status\": \"RUNNING\", ${at}, ${in_z}, ${one_disk}}"
unsaid "$(LIST_REFUSED=1 list)" "a read Compute Engine refused" 'failed, so none is said: .*auth tokens'
unsaid "$(LIST_CUT_OFF=1 list)" "a read cut off once it had answered" 'ran past 20 seconds'
unsaid "$(RENTED_WARNED=1 list)" "a read warned of as short of a zone" 'may be short.*did not succeed.*Internal error'
unsaid "$(RENTED_WARNED=structured list)" "a read warned of in structured lines" 'may be short.*did not succeed'
unsaid "$(RENTED_WARNED=detailed list)" "a read warned of in lines that open with their time" 'may be short.*did not succeed'
[[ "$(list_of "[${whole}]")" = 0 && "$(wc -l <"${work}/listed")" = 1 ]] ||
  fail "a list of one whole machine wasn't said"
unsaid "$(list_of '')" "a read that said nothing"
unsaid "$(list_of '{"error": "no list"}')" "a read that said no list"
unsaid "$(list_of "[${whole}, {\"status\": \"RUNNING\", ${at}, ${in_z}, ${one_disk}}]")" \
  "a list holding a machine with no name" 'one of them has no name'
unsaid "$(list_of "[${whole}, {\"name\": \"made-gcp-machine-b-2\", ${at}, ${in_z}, ${one_disk}}]")" \
  "a list holding a machine with no status" 'made-gcp-machine-b-2 has no status'
unsaid "$(list_of "[${whole}, {\"name\": \"made-gcp-machine-b-2\", \"status\": \"RUNNING\", ${at}, ${one_disk}}]")" \
  "a list holding a machine with no zone" 'made-gcp-machine-b-2 has no zone'
unsaid "$(list_of "[${whole}, {\"name\": \"made-gcp-machine-b-2\", \"status\": \"RUNNING\", ${at}, ${in_z}}]")" \
  "a list holding a machine whose disks went unsaid" 'made-gcp-machine-b-2 has no disks'
# A stopped machine may stand with every disk taken off it, which Compute
# Engine says by leaving its disks out: it rents none, and hides no other.
bare="{\"name\": \"made-gcp-machine-b-2\", \"status\": \"TERMINATED\", ${at}, ${in_z}}"
[[ "$(list_of "[${whole}, ${bare}]")" = 0 && "$(wc -l <"${work}/listed")" = 2 ]] ||
  fail "a stopped machine with every disk taken off hid the machines rented"
says made-gcp-machine-b-2 '.state == "stopped" and .disks_gib == 0' ||
  fail "a stopped machine with every disk taken off wasn't said as renting no disk"
unsaid "$(list_of "[${whole}]" 124)" "a read that ran out of time with a list said" 'ran past 20 seconds'
unsaid "$(list_of "[${whole}]" 137)" "a read killed with a list said" 'was killed'

# The places that bear a mark, for the asker they were made for. None
# bears one yet: no line, by one read.
asked=$(reads)
[[ "$(MYCELIUM_ASKER=Some-Agent_7 list --mark stock)" = 0 ]] ||
  fail "a list of the places that bear a mark none bears failed"
[[ ! -s "${work}/listed" ]] || fail "it said a place where none bears the mark"
[[ "$(reads)" = "$((asked + 1))" ]] || fail "a list by a mark read Compute Engine other than once"
# The agent's stopped machine is given the mark, as a hand lays it.
printf 'mycelium-mark=stock\n' >>"${CLOUD}-beside/${spot}.labels"
changed=$(find "${state}" "${CLOUD}" "${CLOUD}-beside" -printf '%p %T@\n' | sort)
[[ "$(MYCELIUM_ASKER=Some-Agent_7 list --mark stock)" = 0 ]] ||
  fail "a list of the one place that bears the mark failed"
[[ "$(find "${state}" "${CLOUD}" "${CLOUD}-beside" -printf '%p %T@\n' | sort)" = "${changed}" ]] ||
  fail "a list by a mark changed something here or in the cloud"
[[ "$(jq -r .place "${work}/listed")" = "${spot}" ]] ||
  fail "it said other than the one place that bears the mark"
cmp -s <(jq -c --arg place "${spot}" 'select(.place == $place)' "${work}/here") "${work}/listed" ||
  fail "it said the place that bears the mark otherwise than list says it"
says "${spot}" '.state == "stopped"' || fail "the stopped place that bears the mark wasn't said as stopped"
[[ "$(MYCELIUM_ASKER=Some-Agent_7 list --mark other)" = 0 && ! -s "${work}/listed" ]] ||
  fail "it said a place for a mark the place doesn't bear"
[[ "$(list)" = 0 && "$(wc -l <"${work}/listed")" = 3 ]] ||
  fail "a mark on one machine changed the list of every machine"

# A machine that bears the mark and is no place made here for the
# asker is passed over, named with why on the error output, and stops
# no list: one stray label would otherwise stop every start by the
# mark. The places that hold are said as list says them, and the one
# passed over is none of them, so whoever counts or starts by the
# answer neither counts nor takes it.
passed() {
  [[ "$1" = 0 ]] || fail "$2 didn't end 0"
  grep -q "$3" "${work}/said" || fail "$2 didn't name the one passed over and why: $3"
  [[ "$(jq -r .place "${work}/listed" | tr '\n' ' ')" = "$4" ]] ||
    fail "$2 said other than the places that hold: $4"
}
passed "$(MYCELIUM_ASKER=Roomer list --mark stock)" \
  "a mark asked for another asker than its place was made for" \
  "${spot} bears the mark stock and was made for another asker than Roomer, so it is passed over" ''
printf 'mycelium-mark=stock\n' >>"${CLOUD}-beside/${room}.labels"
passed "$(MYCELIUM_ASKER=Some-Agent_7 list --mark stock)" \
  "a mark borne by a place made for another asker too" \
  "${room} bears the mark stock and was made for another asker than Some-Agent_7, so it is passed over" \
  "${spot} "
cmp -s <(jq -c --arg place "${spot}" 'select(.place == $place)' "${work}/here") "${work}/listed" ||
  fail "beside one passed over, it said the place that holds otherwise than list says it"
sed -i '$d' "${CLOUD}-beside/${room}.labels"
passed "$(XDG_STATE_HOME=${work}/elsewhere MYCELIUM_ASKER=Some-Agent_7 list --mark stock)" \
  "a mark borne by a place another machine made" \
  "${spot} bears the mark stock and is no place made here, so it is passed over" ''
passed "$(INSTANCE_ID=77 MYCELIUM_ASKER=Some-Agent_7 list --mark stock)" \
  "a mark borne by another instance under a place's name" \
  "${spot} bears the mark stock and is another instance than the place made here under its name, so it is passed over" ''

# A name is whatever Compute Engine lists, and a place's folder is
# read by it. So one that is no place's is passed over before any
# folder is read: a folder under that name whose id no read ends on
# holds the list for no time at all.
odd="made-gcp-machine-odd"
mkdir -p "${state}/places/${odd}"
mkfifo "${state}/places/${odd}/id"
printf '[{"name": "%s", "id": "5", "status": "TERMINATED", %s, %s, %s, "labels": {"mycelium-mark": "stock"}}]\n' \
  "${odd}" "${at}" "${in_z}" "${one_disk}" >"${work}/rented"
ended=0
RENTED_SAID=${work}/rented MYCELIUM_ASKER=Some-Agent_7 timeout -k 5 60 "${provider}" list --mark stock \
  >"${work}/listed" 2>"${work}/said" || ended=$?
passed "${ended}" "a mark borne by a name that is no place's, over a folder no read of ends" \
  "${odd} bears the mark stock and has a name that is no place's, so it is passed over" ''
rm -r "${state}/places/${odd}"

# A list that can't be had, or was asked wrongly, says no place at all.
unmarked() {
  [[ "$1" = 1 ]] || fail "$2 didn't end 1"
  [[ ! -s "${work}/listed" ]] || fail "$2 still said a place"
  grep -q "$3" "${work}/said" || fail "$2 didn't say why: $3"
}
unmarked "$(LIST_REFUSED=1 MYCELIUM_ASKER=Some-Agent_7 list --mark stock)" \
  "a list by a mark that Compute Engine refused" 'failed, so none is said'

# No asker said, a mark no place could bear, no mark and a word more
# each ask the cloud nothing.
asked=$(reads)
unmarked "$(
  unset MYCELIUM_ASKER
  list --mark stock
)" "a list by a mark for no asker" "an asker that isn't said"
for word in Stock sto_ck '' aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa; do
  unmarked "$(MYCELIUM_ASKER=Some-Agent_7 list --mark "${word}")" \
    "a list by the mark '${word}', which no place could bear" \
    'a mark is 1 to 32 of a to z, 0 to 9 and -'
done
unmarked "$(MYCELIUM_ASKER=Some-Agent_7 list --mark)" "a list by a mark that names none" \
  'list takes no word but --mark and the mark'
unmarked "$(MYCELIUM_ASKER=Some-Agent_7 list --mark stock more)" "a list by a mark and a word more" \
  'list takes no word but --mark and the mark'
[[ "$(reads)" = "${asked}" ]] || fail "a list by a mark that was refused still read Compute Engine"

# The place that bears the mark, started for its asker, is said as
# running: the mark says which places, never how they stand.
MYCELIUM_ASKER=Some-Agent_7 "${provider}" start "${spot}" >/dev/null 2>&1 ||
  fail "the place that bears the mark wasn't started for its asker"
[[ "$(MYCELIUM_ASKER=Some-Agent_7 list --mark stock)" = 0 ]] ||
  fail "a list of a started place that bears the mark failed"
says "${spot}" '.state == "running" and .stopped_since == null' ||
  fail "the started place that bears the mark wasn't said as running"

# It takes no other word, and asks nothing when given one.
asked=$(reads)
[[ "$(list "${room}")" = 1 ]] || fail "a list given a word didn't end 1"
[[ "$(reads)" = "${asked}" ]] || fail "a list given a word still read Compute Engine"

rm -rf "${work}"
