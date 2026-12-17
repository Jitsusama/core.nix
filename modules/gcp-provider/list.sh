# shellcheck shell=bash # package.nix reads it into provider.sh, before its dispatch.
# gcp-provider's list, which says every machine rented here, whoever
# asked for it and whichever machine made it:
#
#   gcp-provider list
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
# of any machine holding the provider. A read that fails, runs out of
# time, comes with a warning or an error beside it, as one short of a
# zone does, or doesn't read as a list of machines with a name, a
# status, a zone and disks says no machine at all and fails, saying
# why: a list cut short would read as machines gone. A project renting
# nothing says no line and ends 0, so only how it ended tells that from
# a read that failed.

# What provider.sh, which holds this, sets above it, each asked for
# here, so shellcheck takes any other name left unset for a mistake.
: "${project:?provider.sh sets it}" "${prefix:?provider.sh sets it}" \
  "${shapes[0]:?provider.sh sets it}" "${gib:?provider.sh sets it}"

list_machines() {
  local said answer ended=0 why="" line as=() table lines
  (($# == 0)) || fail "list takes no words: it says every machine rented here"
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
    --format='json(name,status,zone,machineType,scheduling.provisioningModel,labels,creationTimestamp,lastStartTimestamp,lastStopTimestamp,lastSuspendedTimestamp,disks[].diskSizeGb)' \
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
  lines=$(jq -c --argjson shapes "${table}" --argjson gib "${gib}" --arg prefix "${prefix}" '
    sort_by(.name, .zone)[]
    | if (.name | type) != "string" then error("one of them has no name") else . end
    | if (.status | type) != "string" then error("\(.name) has no status") else . end
    | if (.zone | type) != "string" then error("\(.name) has no zone") else . end
    | if (.disks | type) == "array" then .
      elif .disks == null and .status == "TERMINATED" then .disks = []
      else error("\(.name) has no disks") end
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
  [[ -z "${lines}" ]] || printf '%s\n' "${lines}"
}
