# shellcheck shell=bash # package.nix reads it into provider.sh, before its dispatch.
# gcp-provider's list, which says every machine rented here, whoever
# asked for it and whichever machine made it:
#
#   gcp-provider list
#   gcp-provider list --mark WORD                 (MYCELIUM_ASKER said)
#
# A machine made here keeps its place's folder on the machine that made
# it, so no one machine's folders say what is rented: rooms make rooms,
# and a stopped VM still rents its disks. So list asks Compute Engine,
# in one read asked to end at twenty seconds and killed five on, for
# every VM named as this provider names them, and says each as one line
# of JSON, by name:
#
#   {"place": ..., "machine": ..., "zone": ..., "room": true,
#    "shape": ..., "cores": 96, "memory": 412316860416,
#    "state": "running", "status": "RUNNING", "since": ...,
#    "stopped_since": null, "asker": ..., "disks_gib": 1200,
#    "stopped_system": ...}
#
# - `place` and `machine` are the VM's name, as a make answers them, and
#   `zone` the zone it stands in: a make that left one name standing in
#   two zones lists as two lines, told apart by it.
# - `room` is whether it's labelled an agents' room. The person's own
#   room isn't, and says false.
# - `shape` is a shape here read back from what stands, its machine
#   type, its label and its provisioning, and not from what was asked:
#   a labelled room's is its type's room, a spot VM's its type's spot
#   shape, which an agent's make of the standard shape also stands as,
#   and any other's the shape keep answers for it (keep.sh's shape_of);
#   where its type has no such shape, the last its type has here, or
#   null of a type that has none. `cores`, and `memory` in bytes as
#   offers say it, are its type's in provider.sh's shapes, or null of a
#   type that has no shape here.
# - `state` is `running` of a VM that runs; `stopped` of one stopped or
#   suspended, which rents its disks and no cores; `stopping` of one on
#   its way there, a spot VM being taken back among them; and `making`
#   of any other, one being made, started or repaired, or in a status
#   not known here, which is counted as renting its cores. `status` is
#   Compute Engine's own word for it.
# - `since` is when it last started, or of one never started when it was
#   made, and `stopped_since` when a stopped one last stopped, or a
#   suspended one was suspended, else null: each as Compute Engine says
#   it, with its offset.
# - `asker` is the asker's fold in its name, or null of a name that has
#   none.
# - `disks_gib` is the size of all its disks together: 0 of a stopped
#   VM with every disk taken off it, which Compute Engine says by
#   leaving its disks out. Any other VM saying none is not read as one.
# - `stopped_system` is the store hash of the system the VM ran when it
#   was last stopped here, as the stop labelled it, or null where no stop
#   read one. A start that brings it up on another says so.
#
# It says no cost: what a machine costs is its offer's to say. It
# changes nothing and reads no place's folder, so any asker may ask it
# of any machine holding the provider.
#
# Asked `--mark WORD`, it says only the places that bear the mark, a
# VM whose label `mycelium-mark` reads WORD, by the same one read and
# each as above, so whoever starts machines by a mark reads which are
# stopped and counts those that aren't. A mark says who labelled a VM,
# never who made it, and whoever may label one in the project may lay
# it. So each VM that bears it is held to a place made here for the
# asker said: its name is a place's, and its folder stands here
# unreleased, keeps the id and the zone Compute Engine lists and the
# asker that asks. One that isn't is passed over, said as no place
# and counted by nobody who counts the answer, and named with why on
# the error output, a line each, which whoever asked is to show: a
# start by the mark would be refused it, and one stray label is to
# stop no start of the places that hold. The list ends 0 all the
# same. WORD is 1 to 32 of a to z, 0 to 9 and -, which any label's
# value takes.
#
# A read that fails, runs out of
# time, comes with a warning or an error beside it, as one short of a
# zone does, or doesn't read as a list of machines with a name, a
# status, a zone and disks says no machine at all and fails, saying
# why: a list cut short would read as machines gone. A project renting
# nothing says no line and ends 0, so only how it ended tells that from
# a read that failed.

# What provider.sh, which holds this, sets above it, each asked for
# here, so shellcheck takes any other name left unset for a mistake.
: "${project:?provider.sh sets it}" "${prefix:?provider.sh sets it}" \
  "${shapes[0]:?provider.sh sets it}" "${gib:?provider.sh sets it}" \
  "${places:?provider.sh sets it}" "${released:?provider.sh sets it}"

# Sets ${unmade} to why the VM $1 in zone $2, which Compute Engine
# lists as instance $3, is no place made here for the asker $4, and to
# nothing where it is one: which of its checks it failed, so whoever
# reads the line acts without opening the folder. Its name is held to
# a place's before any folder is read by it, since a name is whatever
# Compute Engine lists; and every file is read by the shell itself, a
# process each being seconds of a list a start waits on.
marked_here() {
  local name=$1 zone=$2 id=$3 asker=$4 dir=${places}/$1 kept stands made_for
  unmade="has a name that is no place's"
  [[ "${name}" =~ ^${prefix}[a-z0-9]+-[0-9]+$ ]] || return 0
  unmade="is a place released here"
  [[ ! -e "${released}/${name}" ]] || return 0
  { kept=$(<"${dir}/id"); } 2>/dev/null || kept=
  { stands=$(<"${dir}/zone"); } 2>/dev/null || stands=
  unmade="is no place made here"
  [[ -n "${kept}" && -n "${id}" ]] || return 0
  unmade="is another instance than the place made here under its name"
  [[ "${id}" = "${kept}" ]] || return 0
  unmade="stands in another zone than the place made here under its name"
  [[ "${zone}" = "${stands}" ]] || return 0
  { made_for=$(<"${dir}/asker"); } 2>/dev/null || made_for=
  unmade="was made for another asker than ${asker}"
  [[ "${made_for}" != "${asker}" ]] || unmade=
}

list_machines() {
  local said answer ended=0 why="" line as=() table lines mark="" asker="" name zone id bearing
  local unmade="" over=""
  if (($# > 0)); then
    [[ $# = 2 && "$1" = --mark ]] ||
      fail "list takes no word but --mark and the mark: it says every machine rented here, or the places that bear a mark"
    mark=$2
    [[ "${mark}" =~ ^[a-z0-9-]{1,32}$ ]] || fail "a mark is 1 to 32 of a to z, 0 to 9 and -"
    asker=$(asker_said)
  fi
  [[ -z "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT:-}" ]] ||
    as=("--impersonate-service-account=${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT}")
  said=$(mktemp)
  # timeout runs the program, not provider.sh's function of its name,
  # which ends a call with no kill after: so the account is named here
  # as that function names it, and a gcloud that doesn't end when asked
  # is killed five seconds on, as make's own list is. It is asked to
  # say its warnings whatever its caller's configuration says of them,
  # since a warning is all that tells a list short of a zone.
  answer=$(timeout -k 5 20 gcloud "${as[@]}" compute instances list --project="${project}" \
    --verbosity=warning \
    --filter="name~^${prefix}" \
    --format='json(name,id,status,zone,machineType,scheduling.provisioningModel,labels,creationTimestamp,lastStartTimestamp,lastStopTimestamp,lastSuspendedTimestamp,disks[].diskSizeGb)' \
    2>"${said}") || ended=$?
  # What gcloud warns of beside a list that ended 0: a zone that didn't
  # answer leaves its machines out of a list that still reads whole. A
  # warning is any line that names its level as one, wherever in the
  # line: gcloud opens a line with it, with its time before it under
  # core/console_log_format=detailed, or says it inside a structured
  # one, as its caller's configuration has it. A line that only looks
  # like one fails a list that was whole, never the other way. Read
  # with the shell's own words, so no program missing from a
  # caller's path reads as no warning, and said with every line beside
  # it, where gcloud says which request failed.
  while IFS= read -r line || [[ -n "${line}" ]]; do
    [[ "${line}" != *'service account impersonation'* ]] || continue
    case "${line}" in
    *WARNING* | *ERROR*) why=warned ;;
    *) ;;
    esac
  done <"${said}"
  [[ -z "${why}" ]] || why=$(tr '\n' ' ' <"${said}")
  if ((ended != 0)); then
    why=$(tr '\n' ' ' <"${said}")
    rm -f "${said}"
    case "${ended}" in
    124) fail "Compute Engine's list of the machines rented here ran past 20 seconds, so none is said: ${why}" ;;
    137) fail "Compute Engine's list of the machines rented here was killed, as one past 20 seconds that doesn't end is, so none is said: ${why}" ;;
    *) fail "Compute Engine's list of the machines rented here failed, so none is said: ${why}" ;;
    esac
  fi
  [[ -z "${why}" ]] || {
    rm -f "${said}"
    fail "Compute Engine's list of the machines rented here came with a warning, so it may be short and none is said: ${why}"
  }
  # Nothing said at all isn't a list of none, which gcloud says as [].
  jq -e 'type == "array"' <<<"${answer}" >/dev/null 2>&1 || {
    rm -f "${said}"
    fail "what Compute Engine said of the machines rented here didn't read as a list of them, so none is said"
  }
  table=$(printf '%s\n' "${shapes[@]}" | jq -Rn '
    [inputs | split(" ")
     | {shape: .[0], type: .[1], cores: (.[2] | tonumber), memory: (.[3] | tonumber)}]')
  lines=$(jq -c --argjson shapes "${table}" --argjson gib "${gib}" --arg prefix "${prefix}" \
    --arg mark "${mark}" '
    sort_by(.name, .zone)[]
    | if (.name | type) != "string" then error("one of them has no name") else . end
    | if (.status | type) != "string" then error("\(.name) has no status") else . end
    | if (.zone | type) != "string" then error("\(.name) has no zone") else . end
    | if (.disks | type) == "array" then .
      elif .disks == null and .status == "TERMINATED" then .disks = []
      else error("\(.name) has no disks") end
    | select($mark == "" or (.labels // {})["mycelium-mark"] == $mark)
    | ((.machineType // "") | split("/") | last // "") as $type
    | (.labels["mycelium-machine"] // "") as $kept
    | [$shapes[] | select(.type == $type)] as $of
    | ((if $kept == "room" then [$of[] | select(.shape | endswith("-room"))]
        elif .scheduling.provisioningModel == "SPOT"
        then [$of[] | select(.shape | endswith("-spot"))]
        else [$of[] | select(.shape | endswith("-room") | not)] end
        | last) // ($of | last) | .shape) as $shape
    | $of[0] as $sized
    | (if .status == "RUNNING" then "running"
       elif .status == "TERMINATED" or .status == "SUSPENDED" then "stopped"
       elif .status | IN("STOPPING", "SUSPENDING", "PENDING_STOP", "DEPROVISIONING")
       then "stopping"
       else "making" end) as $state
    | {place: .name, machine: .name, zone: (.zone | split("/") | last),
       room: ($kept == "room"), shape: $shape,
       cores: $sized.cores, memory: (if $sized then $sized.memory * $gib else null end),
       state: $state, status: .status,
       since: (.lastStartTimestamp // .creationTimestamp),
       stopped_since: (if .status == "SUSPENDED" then .lastSuspendedTimestamp
                       elif $state == "stopped" then .lastStopTimestamp else null end),
       asker: ((.name | capture("^" + $prefix + "(?<asker>[a-z0-9]+)-[0-9]+$").asker) // null),
       disks_gib: ([.disks[].diskSizeGb | tonumber] | add // 0),
       stopped_system: (.labels["mycelium-stopped-system"] // null)}' <<<"${answer}" 2>"${said}") || {
    why=$(tr '\n' ' ' <"${said}")
    rm -f "${said}"
    fail "Compute Engine listed a machine rented here that didn't read as one, so none is said: ${why}"
  }
  rm -f "${said}"
  # Each VM that bears the mark asked is held to a place made here for
  # the asker before any is said: the list read whole above, each has a
  # name and a zone. One that isn't is named with why, and its line
  # taken out of those said, by its name and zone.
  if [[ -n "${mark}" ]]; then
    bearing=$(jq -r --arg mark "${mark}" '.[] | select((.labels // {})["mycelium-mark"] == $mark)
      | [.name, (.zone | split("/") | last), (.id // "" | tostring)] | @tsv' <<<"${answer}")
    while IFS=$'\t' read -r name zone id; do
      [[ -n "${name}" ]] || continue
      marked_here "${name}" "${zone}" "${id}" "${asker}"
      [[ -n "${unmade}" ]] || continue
      printf 'gcp-provider: %s bears the mark %s and %s, so it is passed over\n' \
        "${name}" "${mark}" "${unmade}" >&2
      over+="${name} ${zone}"$'\n'
    done <<<"${bearing}"
    [[ -z "${over}" || -z "${lines}" ]] ||
      lines=$(jq -c --arg over "${over}" '
        select("\(.place) \(.zone)" as $at | $over | split("\n") | index($at) | not)' <<<"${lines}")
  fi
  [[ -z "${lines}" ]] || printf '%s\n' "${lines}"
}
