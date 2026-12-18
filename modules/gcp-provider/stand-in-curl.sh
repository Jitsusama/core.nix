# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each ask of the cloud's stand-in is asked for its answer: a refusal is read, not a fault to stop at.
# curl as the check a-start-reaches-the-cloud-by-its-api has provider.sh
# ask it (api.sh's api_asks): Compute Engine's API, answered from the
# one folder of VMs stand-in-gcloud.sh keeps, by asking that stand-in,
# named in $STAND_IN_GCLOUD, as the cloud itself, so every fault a check
# plants there is the API's too. What the stand-in cloud writes down of
# such an ask goes to ${ASKED}.cloud, not $ASKED, where only what the
# provider itself ran is written: each URL asked here, as `curl`, its
# method and the URL, split by tabs. How many URLs each call of it
# asked is written to ${ASKED}.calls, a line a call, and the seconds
# each ask was given for its answer, the last `--max-time` said as
# curl goes by, to ${ASKED}.within, after its method and its path.
#
# It takes only the words the provider asks curl with, and refuses an
# ask that leaves one of them out: no curlrc, its config on its input,
# nothing said but errors, no globbing, HTTPS alone, a bound on the
# connect and on each answer, its URLs asked at once, each with a file
# of its own for its body, in a folder beside the places, which URL it was and its status written
# after each on a line of its own that ends ` answered`, and for a
# POST the JSON content type and a body, in its words or, with
# `--data-binary @/dev/fd/3`, on that descriptor. As Compute Engine's API does, it says an
# error's body on many lines though asked for one, and every body so
# while $API_PRETTY is set. Any other word is refused, as is a header
# in its words, where a token would be read by any process: the token
# comes in the config on its input, one line, and any but
# stand-in-api-token.sh's is answered 401.
#
# - `GET instances/NAME` says the VM's id, status, boot disk, the
#   seconds a run of it lasts (600 or $RUNS_FOR, none where that is set
#   empty), its labels and their fingerprint, asked for those fields
#   alone; 404 of a VM the cloud doesn't find and 503 where it can't be
#   asked. `GET instances/NAME/getGuestAttributes`, asked for the key
#   room/boot alone, says the word the stand-in cloud says of the VM's
#   boot, or 404 where it says none. `GET disks/NAME` says the disk's id and when it was last
#   attached and detached, or 404; asked for `sourceImageId,id`, as a
#   make asks of the boot disk it made, it says those, and asked for
#   `sourceSnapshotId,sourceDiskId`, as of a data disk, the snapshot
#   it was filled of or, of one cloned here, the id of the disk it is
#   a clone of, or $CLONED_ID. `GET disks` says the disks a zone keeps
#   filled for clones, each a file of JSON in a folder beside the
#   cloud, `filled/ZONE`, asked by the filter for their names and for
#   their name, id, status, snapshot, size, kind, users and last
#   attach alone; of the zone
#   $FILLED_UNANSWERED_IN names it answers 503. `POST disks` with a
#   `sourceDisk` and the provider's labels clones a disk filled in
#   the zone, as a file in
#   `clones` holding its zone and that disk's id, refusing with 400
#   while $CLONE_REFUSED is set and ending its operation with an error
#   while $CLONE_FAILS is, the clone made all the same, with the
#   cloud's error for a clone asked too soon after another while
#   $CLONE_RATED is, no clone made, and never while $CLONE_RUNS is,
#   the clone made; while $CLONE_UNSAID is set the clone is made and
#   the ask answered nothing, as one whose answer was lost; with a
#   `sourceSnapshot` it keeps a filled disk in the zone, ready, or
#   being made still while $FILL_RUNS is set. `DELETE disks/NAME`
#   deletes a clone or a filled disk, or answers 404; while
#   $CLONE_DELETE_LATER is set it refuses a clone's first delete as
#   of a disk not ready, and takes the next, and it refuses each
#   until the clone is $CLONE_DELETE_AFTER seconds old. `GET images/NAME` and
#   `GET snapshots/NAME`, each asked of the project and of no zone, say
#   the id and the size of its disk, or 404 of one the stand-in cloud
#   refuses. `GET instances` says the name,
#   status and id of each VM in the zone, asked for those alone, of at
#   most 500 and by the filter for the names machines here open with;
#   while $LIST_IN_PART is set it says a next page's token too, as of a
#   zone holding more than one answer does, while $LIST_EMPTY is set
#   it lists none, as a filter read otherwise would, of the zone
#   $LIST_UNANSWERED_IN names it answers 503, and of the zone
#   $LIST_BODILESS_IN names 200 with no body. A list asked while make's
#   lock is held, which every make and start then waits on, leaves the
#   file `list-asked-under-the-lock` beside the cloud. While $MOVED_AS_LISTED
#   names two folders, the first is moved to the second as a list is
#   asked, as a place another asker made just then lands. A list asked by a
#   process holding a place's `starting` mark open, as one asked
#   behind a start's wait would with the mark not closed to it, leaves
#   the file `list-held-a-mark` beside the cloud.
# - `POST instances/NAME/start` and `.../stop` ask the stand-in cloud
#   for it, a stop dropping local disks only where its query says so,
#   and answer with an operation that runs, whose `wait` says it done,
#   with the cloud's refusal as its error where it refused; a start
#   whose answer is lost ($START_ANSWER_LOST) starts the VM and answers
#   nothing, ending 28 as a curl cut off does.
# - `POST instances` creates a VM of its body, which it reads back
#   into the words gcloud's create takes and asks the stand-in cloud
#   with, so each fault a check plants in a create is the API's too:
#   a body gcloud wouldn't send, a field more or less, is answered
#   400 and makes nothing. It answers with an insert that names the
#   VM's id, or none while $INSERT_UNTARGETED is set, and that never
#   ends while $INSERT_RUNS is; or with one that ends with the
#   cloud's refusal as its error, the code a zone out of stock says
#   where that is why; in a zone $TAKEN names the VM is made and the
#   ask answered nothing. The metadata asked is kept beside the
#   cloud, in `NAME.metadata`.
# - `POST instances/NAME/setLabels` lays the labels its body holds that
#   the VM lacks or holds with another value, where the body names
#   each the VM has and their fingerprint as last read; else 412, or
#   400 of a body that would drop one.
# - `POST operations/NAME/wait` says the operation done, or, the first
#   time while $OP_RUNS_ONCE names a file that isn't there, running
#   still, making the file.
# - An ask whose method and path match $API_SILENT is never heard and
#   answered nothing, ending 28 and saying so on its error output as
#   curl does; one matching $API_UNAVAILABLE is answered 503, and one
#   matching $API_REFUSES 400, or the status $API_REFUSES_AS says,
#   neither heard; one matching $API_SLOW is answered two seconds
#   late. While $API_IN names a zone, only an ask of that zone
#   matches any of the four.
#
#   bash stand-in-curl.sh --disable --config - WORD... URL...
set -euo pipefail

stand_in=${STAND_IN_GCLOUD:?}
token=stand-in-token-of-the-agents-account
beside=${CLOUD:?}-beside

refuse() {
  printf 'stand-in curl: %s\n' "$1" >&2
  exit 2
}

[[ "${1:-} ${2:-} ${3:-}" = "--disable --config -" ]] ||
  refuse "asked $*, not with no curlrc and its config on its input"
shift 3
method=GET data='' with_data='' wrote='' urls=() outs=() into='' given=' ' within=''
while (($#)); do
  case $1 in
  --output)
    into=${2:-}
    [[ "${into}" = */places/.asked.*/* ]] ||
      refuse "asked to write an answer in ${into:-nothing}, not in a folder of its own beside the places"
    shift 2
    ;;
  --silent | --show-error | --globoff | --parallel)
    given+="$1 "
    shift
    ;;
  --proto)
    [[ "${2:-}" = '=https' ]] || refuse "asked over ${2:-nothing}, not HTTPS alone"
    given+="$1 "
    shift 2
    ;;
  --connect-timeout | --max-time)
    [[ "${2:-}" =~ ^[1-9][0-9]*$ ]] || refuse "asked with $1 ${2:-}, which bounds nothing"
    given+="$1 "
    # The last one said is the one curl goes by.
    [[ "$1" != --max-time ]] || within=$2
    shift 2
    ;;
  --write-out)
    wrote=${2:-}
    shift 2
    ;;
  --request)
    method=${2:-}
    shift 2
    ;;
  --header)
    [[ "${2:-}" = 'Content-Type: application/json' ]] || refuse "asked with the header ${2:-} in its words"
    shift 2
    ;;
  --data)
    data=${2:-}
    with_data=yes
    shift 2
    ;;
  --data-binary)
    # A body too large for a word, read whole from the descriptor
    # the provider holds it on, opened by its path as curl opens a
    # file named after an `@`: a pipe, so never a file another
    # process could write.
    [[ "${2:-}" = @/dev/fd/3 && -p /dev/fd/3 ]] ||
      refuse "asked with the body ${2:-nothing}, not on a descriptor of its own that is a pipe"
    data=$(cat /dev/fd/3)
    with_data=yes
    shift 2
    ;;
  https://*)
    [[ -n "${into}" ]] || refuse "asked of $1 with no file of its own for its answer"
    urls+=("$1")
    outs+=("${into}")
    into=
    shift
    ;;
  *) refuse "asked with $1, which it never is" ;;
  esac
done
[[ "${wrote}" = '%{urlnum} %{http_code} answered\n' ]] || refuse "asked to write ${wrote:-nothing} after each answer"
for word in --silent --show-error --globoff --parallel --proto --connect-timeout --max-time; do
  [[ "${given}" = *" ${word} "* ]] || refuse "asked without ${word}, which every ask of the provider's has"
done
((${#urls[@]})) || refuse "asked of no URL"
printf '%s\n' "${#urls[@]}" >>"${ASKED:?}.calls"
config=$(cat)

# Says an answer as curl writes one: its body, on many lines while
# $API_PRETTY is set, in the file of the URL being asked, and then
# which URL that was and its status on a line of its own. An ask that
# got no answer writes no file. The lines are written once every URL
# is answered, the last asked first: asked at once, answers end in any
# order, so only the number each line opens with says whose it is.
nth=0
answered=()
answer() {
  local body=$2
  [[ -z "${API_PRETTY:-}" || -z "${body}" ]] || body=$(jq . <<<"${body}")
  [[ "$1" = 000 ]] || printf '%s\n' "${body}" >"${outs[nth]}"
  answered=("${nth} $1 answered" "${answered[@]}")
}

# An error's body, of the status $1, saying $2, on many lines.
error() {
  jq -n --argjson code "$1" --arg message "$2" '{error: {code: $code, message: $message}}'
}

# Asks the stand-in cloud as gcloud's stand-in is asked, what it writes
# down going to ${ASKED}.cloud.
cloud() {
  ASKED=${ASKED:?}.cloud bash "${stand_in}" \
    "--impersonate-service-account=${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT:-}" compute "$@"
}

# The labels of the VM $1 as JSON, from the lines its create and each
# labelling left, and their fingerprint.
labels_of() {
  if [[ -f "${beside}/$1.labels" ]]; then
    tr ',' '\n' <"${beside}/$1.labels" |
      jq -Rn '[inputs | select(test("=")) | capture("^(?<key>[^=]+)=(?<value>.*)$")] | from_entries'
  else
    printf '{}\n'
  fi
}
fingerprint_of() {
  labels_of "$1" | jq -c . | cksum | cut -d ' ' -f 1
}

# Keeps an operation of the kind $1 as done, with the error $2 where
# there is one, of the code $3 where one is said, and the id $4 of
# what it made where it made something, and answers with it as
# running still.
operation() {
  local name at
  mkdir -p "${beside}/operations"
  name=operation-$1-$(($(find "${beside}/operations" -type f | wc -l) + 1))
  at=$(date +%Y-%m-%dT%H:%M:%S.%3N%:z)
  jq -cn --arg name "${name}" --arg at "${at}" --arg error "${2:-}" \
    --arg code "${3:-STAND_IN_REFUSAL}" --arg target "${4:-}" \
    '{name: $name, status: "DONE", insertTime: $at}
    + (if $target == "" then {} else {targetId: $target} end)
    + (if $error == "" then {} else {error: {errors: [{code: $code, message: $error}]}} end)' \
    >"${beside}/operations/${name}"
  answer 200 "$(jq -c '.status = "RUNNING" | del(.error)' "${beside}/operations/${name}")"
}

silent=
for nth in "${!urls[@]}"; do
  url=${urls[nth]}
  printf 'curl\t%s\t%s\n' "${method}" "${url}" >>"${ASKED:?}"
  rest=${url#https://compute.googleapis.com/compute/v1/projects/}
  [[ "${rest}" != "${url}" ]] || refuse "asked of ${url}, which is no project's of Compute Engine's API"
  project=${rest%%/*}
  rest=${rest#*/}
  # An image and a snapshot are no zone's: asked as global/KIND/NAME,
  # each is read on as `KIND NAME` with no zone.
  if [[ "${rest}" = global/images/* || "${rest}" = global/snapshots/* ]]; then
    zone=
    rest=${rest#global/}
    rest=${rest/\// }
  else
    [[ "${rest}" = zones/*/* ]] || refuse "asked of ${url}, which is in no zone"
    rest=${rest#zones/}
    zone=${rest%%/*}
    rest=${rest#*/}
  fi
  query=
  if [[ "${rest}" = *\?* ]]; then
    query=${rest#*\?}
    rest=${rest%%\?*}
  fi
  [[ "&${query}&" = *"&prettyPrint=false&"* ]] || refuse "asked of ${url} for a body on more than one line"
  printf '%s %s %s\n' "${method}" "${rest}" "${within}" >>"${ASKED:?}.within"
  if [[ "${config}" != "header = \"Authorization: Bearer ${token}\"" ]]; then
    answer 401 "$(error 401 "Request had invalid authentication credentials.")"
    continue
  fi
  faulty="${method} ${rest}"
  [[ -z "${API_IN:-}" || "${zone}" = "${API_IN}" ]] || faulty=
  if [[ -n "${API_SLOW:-}" && "${faulty}" =~ ${API_SLOW} ]]; then
    sleep 2 # a slow cloud's two seconds, which a case finds gone from what its make has left
  fi
  if [[ -n "${API_SILENT:-}" && "${faulty}" =~ ${API_SILENT} ]]; then
    answer 000 ''
    printf 'curl: (28) Operation timed out\n' >&2
    silent=yes
    continue
  fi
  if [[ -n "${API_UNAVAILABLE:-}" && "${faulty}" =~ ${API_UNAVAILABLE} ]]; then
    answer 503 "$(error 503 "The service is currently unavailable.")"
    continue
  fi
  if [[ -n "${API_REFUSES:-}" && "${faulty}" =~ ${API_REFUSES} ]]; then
    answer "${API_REFUSES_AS:-400}" "$(error "${API_REFUSES_AS:-400}" "stand-in refusal")"
    continue
  fi
  said=$(mktemp)
  case "${method} ${rest}" in
  "GET instances/"*/getGuestAttributes)
    name=${rest#instances/}
    name=${name%/getGuestAttributes}
    [[ "&${query}&" = *"&variableKey=room%2Fboot&"* ]] ||
      refuse "asked of a VM's guest attributes for ${query}, not the boot's word"
    if word=$(cloud instances get-guest-attributes "${name}" "--project=${project}" "--zone=${zone}" \
      --query-path=room/boot '--format=value(value)' 2>"${said}") && [[ -n "${word}" ]]; then
      answer 200 "$(jq -cn --arg word "${word}" '{variableKey: "room/boot", variableValue: $word}')"
    else
      answer 404 "$(error 404 "The resource 'room/boot' of instance '${name}' was not found")"
    fi
    ;;
  "GET instances/"*/*) refuse "asked to GET ${rest}, which it never is" ;;
  "GET instances")
    for asked in maxResults=500 'filter=name%20eq%20made-gcp-machine-.*' 'fields=items(name,status,id),nextPageToken'; do
      [[ "&${query}&" = *"&${asked}&"* ]] ||
        refuse "asked for the VMs of a zone by ${query}, not as the provider lists them"
    done
    for held in "/proc/$$/fd/"*; do
      [[ "$(readlink "${held}" 2>/dev/null)" != */starting ]] || : >"${beside}/list-held-a-mark"
    done
    making=${outs[nth]%/.asked.*}/.making
    [[ ! -e "${making}" ]] || flock -n "${making}" true 2>/dev/null || : >"${beside}/list-asked-under-the-lock"
    if [[ -n "${MOVED_AS_LISTED:-}" && -d "${MOVED_AS_LISTED%% *}" ]]; then
      mv "${MOVED_AS_LISTED%% *}" "${MOVED_AS_LISTED#* }"
    fi
    if [[ "${zone}" = "${LIST_BODILESS_IN:-}" ]]; then
      answer 200 ''
      rm -f "${said}"
      continue
    fi
    items=()
    unlisted=
    [[ "${zone}" != "${LIST_UNANSWERED_IN:-}" ]] || unlisted=yes
    for made in "${CLOUD}"/made-gcp-machine-*; do
      [[ -f "${made}" ]] || continue
      grep -qxF -- "${zone}" "${made}" || continue
      [[ -z "${LIST_EMPTY:-}" ]] || continue
      if body=$(cloud instances describe "${made##*/}" "--project=${project}" "--zone=${zone}" --format=json 2>/dev/null); then
        items+=("$(jq -c --arg name "${made##*/}" '{name: $name, status, id}' <<<"${body}")")
      else
        unlisted=yes
      fi
    done
    if [[ -n "${unlisted}" ]]; then
      answer 503 "$(error 503 "The service is currently unavailable.")"
    else
      answer 200 "$(printf '%s\n' "${items[@]}" | jq -cs --arg next "${LIST_IN_PART:+a-next-page}" \
        '(if length > 0 then {items: .} else {} end) + (if $next == "" then {} else {nextPageToken: $next} end)')"
    fi
    ;;
  "GET instances/"*)
    name=${rest#instances/}
    [[ "&${query}&" = *"&fields=id,status,disks(source),scheduling/maxRunDuration,labels,labelFingerprint&"* ]] ||
      refuse "asked of a VM for ${query}, not the fields the provider reads"
    if body=$(cloud instances describe "${name}" "--project=${project}" "--zone=${zone}" --format=json 2>"${said}"); then
      answer 200 "$(jq -c --arg runs "${RUNS_FOR-600}" --argjson labels "$(labels_of "${name}")" \
        --arg fingerprint "$(fingerprint_of "${name}")" \
        '{id, status, disks: [.disks[] | {source}], labels: $labels, labelFingerprint: $fingerprint}
        + (if $runs == "" then {} else {scheduling: {maxRunDuration: {seconds: $runs}}} end)' <<<"${body}")"
    elif grep -q 'was not found' "${said}"; then
      answer 404 "$(error 404 "The resource 'projects/${project}/zones/${zone}/instances/${name}' was not found")"
    else
      answer 503 "$(error 503 "The service is currently unavailable.")"
    fi
    ;;
  "GET disks")
    for asked in maxResults=500 'filter=name%20eq%20made-gcp-machine-data-filled-.*' \
      'fields=items(name,id,status,sourceSnapshotId,sizeGb,type,users,lastAttachTimestamp),nextPageToken'; do
      [[ "&${query}&" = *"&${asked}&"* ]] ||
        refuse "asked for the disks of a zone by ${query}, not as the provider lists the filled ones"
    done
    if [[ "${zone}" = "${FILLED_UNANSWERED_IN:-}" ]]; then
      answer 503 "$(error 503 "The service is currently unavailable.")"
    else
      items=()
      for made in "${beside}/filled/${zone}"/*; do
        [[ ! -f "${made}" ]] || items+=("$(jq -c . "${made}")")
      done
      answer 200 "$(printf '%s\n' "${items[@]}" | jq -cs 'if length > 0 then {items: .} else {} end')"
    fi
    ;;
  "POST disks")
    named=$(jq -r '.name // ""' <<<"${data}" 2>/dev/null) || named=
    [[ "${named}" = made-gcp-machine-* ]] || refuse "asked to make a disk named ${named:-nothing}"
    if jq -e 'has("sourceDisk")' <<<"${data}" >/dev/null 2>&1; then
      from=$(jq -r '.sourceDisk' <<<"${data}")
      [[ "${from}" = "projects/${project}/zones/${zone}/disks/"* ]] ||
        refuse "asked to clone ${from}, which is no disk of the zone asked"
      jq -e --arg type "projects/${project}/zones/${zone}/diskTypes/pd-balanced" \
        '.type == $type and (.sizeGb | test("^[1-9][0-9]*$")) and .labels == {owner: "somebody", cell: "gcp-provider"}' \
        <<<"${data}" >/dev/null 2>&1 ||
        refuse "asked to clone a disk as ${data}, with no size, not of the data disk's type or without the provider's labels"
      if [[ -n "${CLONE_REFUSED:-}" ]]; then
        answer 400 "$(error 400 "stand-in refusal of a clone")"
      elif [[ ! -f "${beside}/filled/${zone}/${from##*/}" ]]; then
        answer 404 "$(error 404 "The resource '${from}' was not found")"
      elif [[ -n "${CLONE_RATED:-}" ]]; then
        operation clone "Operation rate exceeded for resource '${from}'. Too frequent operations from the source resource." \
          RESOURCE_OPERATION_RATE_EXCEEDED
      else
        mkdir -p "${beside}/clones"
        printf '%s\n%s\n' "${zone}" "$(jq -r .id "${beside}/filled/${zone}/${from##*/}")" >"${beside}/clones/${named}"
        if [[ -n "${CLONE_UNSAID:-}" ]]; then
          answer 000 ''
          printf 'curl: (28) Operation timed out\n' >&2
          silent=yes
        else
          operation clone "${CLONE_FAILS:+stand-in failure of a clone}"
        fi
        # One that never ends is kept as running still, so each wait
        # on it says so.
        if [[ -n "${CLONE_RUNS:-}" ]]; then
          for kept in "${beside}/operations"/operation-clone-*; do
            jq -c '.status = "RUNNING"' "${kept}" >"${beside}/runs"
            mv "${beside}/runs" "${kept}"
          done
        fi
      fi
    elif jq -e 'has("sourceSnapshot")' <<<"${data}" >/dev/null 2>&1; then
      mkdir -p "${beside}/filled/${zone}"
      jq -c --arg id "$(printf 'filled %s %s' "${named}" "${zone}" | cksum | cut -d ' ' -f 1)" \
        --arg status "${FILL_RUNS:+CREATING}" --arg of "${named##*-}" \
        '{name, id: $id, status: (if $status == "" then "READY" else $status end), sourceSnapshotId: $of, sizeGb,
          type, asked: .}' <<<"${data}" >"${beside}/filled/${zone}/${named}"
      operation fill
    else
      refuse "asked to make a disk of nothing: ${data}"
    fi
    ;;
  "DELETE disks/"*)
    name=${rest#disks/}
    if [[ "$(sed -n 1p "${beside}/clones/${name}" 2>/dev/null)" = "${zone}" ]]; then
      aged=$(($(date +%s) - $(stat -c %Y "${beside}/clones/${name}")))
      if [[ -n "${CLONE_DELETE_LATER:-}" && ! -e "${beside}/delete-refused" ]] ||
        ((aged < ${CLONE_DELETE_AFTER:-0})); then
        : >"${beside}/delete-refused"
        answer 400 "$(error 400 "The resource 'projects/${project}/zones/${zone}/disks/${name}' is not ready")"
      else
        rm -f "${beside}/clones/${name}"
        operation delete
      fi
    elif [[ -f "${beside}/filled/${zone}/${name}" ]]; then
      rm -f "${beside}/filled/${zone}/${name}"
      operation delete
    else
      answer 404 "$(error 404 "The resource 'projects/${project}/zones/${zone}/disks/${name}' was not found")"
    fi
    ;;
  "GET images "* | "GET snapshots "*)
    kind=${rest%% *}
    name=${rest#* }
    [[ "&${query}&" = *"&fields=id,diskSizeGb&"* ]] ||
      refuse "asked of ${kind} for ${query}, not the fields the provider reads"
    if body=$(cloud "${kind}" describe "${name}" "--project=${project}" '--format=value(id,diskSizeGb)' 2>/dev/null); then
      answer 200 "$(jq -Rc 'split("\t") | {id: .[0], diskSizeGb: .[1]}' <<<"${body}")"
    else
      answer 404 "$(error 404 "The resource 'projects/${project}/global/${kind}/${name}' was not found")"
    fi
    ;;
  "GET disks/"*)
    name=${rest#disks/}
    # A make reads the disks of the VM it made: the boot disk's image
    # and id, and the data disk's snapshot.
    if [[ "&${query}&" = *"&fields=sourceImageId,id&"* ]]; then
      if body=$(cloud disks describe "${name}" "--project=${project}" "--zone=${zone}" '--format=value(sourceImageId,id)' 2>/dev/null); then
        answer 200 "$(jq -Rc 'split("\t") | {id: .[1], sourceImageId: .[0]}' <<<"${body}")"
      else
        answer 404 "$(error 404 "The resource 'projects/${project}/zones/${zone}/disks/${name}' was not found")"
      fi
      rm -f "${said}"
      continue
    fi
    if [[ "&${query}&" = *"&fields=sourceSnapshotId,sourceDiskId&"* ]]; then
      if [[ "$(sed -n 1p "${beside}/clones/${name}" 2>/dev/null)" = "${zone}" ]]; then
        answer 200 "$(jq -nc --arg id "${CLONED_ID-$(sed -n 2p "${beside}/clones/${name}")}" '{sourceDiskId: $id}')"
      elif body=$(cloud disks describe "${name}" "--project=${project}" "--zone=${zone}" '--format=value(sourceSnapshotId)' 2>/dev/null); then
        answer 200 "$(jq -Rc '{sourceSnapshotId: .}' <<<"${body}")"
      else
        answer 404 "$(error 404 "The resource 'projects/${project}/zones/${zone}/disks/${name}' was not found")"
      fi
      rm -f "${said}"
      continue
    fi
    [[ "&${query}&" = *"&fields=id,lastAttachTimestamp,lastDetachTimestamp&"* ]] ||
      refuse "asked of a disk for ${query}, not the fields the provider reads"
    if body=$(cloud disks describe "${name}" "--project=${project}" "--zone=${zone}" --format=json 2>/dev/null); then
      answer 200 "$(jq -c '{id} + with_entries(select(.key == "lastAttachTimestamp" or .key == "lastDetachTimestamp"))' <<<"${body}")"
    else
      answer 404 "$(error 404 "The resource 'projects/${project}/zones/${zone}/disks/${name}' was not found")"
    fi
    ;;
  "POST instances")
    # A create is held to the body gcloud sends for one, each field
    # and no other, and read back into the words gcloud would have
    # been given, by which the stand-in cloud makes the VM as it
    # makes gcloud's: its metadata, which that cloud reads nothing
    # of, is kept beside the VM. A body gcloud wouldn't send is
    # refused as the cloud refuses one it can't read, and no VM made:
    # the provider then asks gcloud, which a case sees.
    unsent=
    listed=$(jq -r --arg of "https://compute.googleapis.com/compute/v1/projects/${project}" --arg zone "${zone}" '
      def under($open): if startswith($open) then .[($open | length):] else error("not under " + $open) end;
      def is($wanted): if . == $wanted then . else error("not as gcloud sends it") end;
      ($of + "/zones/" + $zone) as $at
      | {autoDelete: true, mode: "READ_WRITE", type: "PERSISTENT"} as $disk
      | (keys - ["advancedMachineFeatures", "canIpForward", "deletionProtection", "disks", "labels",
          "machineType", "metadata", "name", "networkInterfaces", "scheduling", "serviceAccounts",
          "shieldedInstanceConfig", "tags"] | is([])) as $known
      | ([.canIpForward, .deletionProtection, .advancedMachineFeatures, .shieldedInstanceConfig]
        | is([false, false, {enableNestedVirtualization: true},
          {enableVtpm: true, enableIntegrityMonitoring: true, enableSecureBoot: false}])) as $fixed
      | (.networkInterfaces | map(keys) | is([["subnetwork"]])) as $net
      | (.metadata.items | map(.key) | is(sort)) as $sorted
      | .disks[0] as $boot
      | ($boot | del(.initializeParams) | is($disk + {boot: true})) as $booted
      | ($boot.initializeParams | keys | is(["diskSizeGb", "diskType", "sourceImage"])) as $from
      | .scheduling as $run
      | (if $run.provisioningModel == "SPOT"
        then ($run | del(.maxRunDuration) | is({provisioningModel: "SPOT", onHostMaintenance: "TERMINATE",
            automaticRestart: false, preemptible: true, instanceTerminationAction: "DELETE"})) as $spot
          | ["--provisioning-model=SPOT", "--instance-termination-action=DELETE",
            "--max-run-duration=" + ($run.maxRunDuration | keys | is(["seconds"]) | $run.maxRunDuration.seconds)
              + "s", "--maintenance-policy=TERMINATE", "--no-restart-on-failure"]
        else ($run | is({provisioningModel: "STANDARD", onHostMaintenance: "MIGRATE",
            automaticRestart: true})) as $standard
          | ["--provisioning-model=STANDARD", "--maintenance-policy=MIGRATE", "--restart-on-failure"]
        end) as $scheduled
      | [.name, "--machine-type=" + (.machineType | under($at + "/machineTypes/"))] + $scheduled
      + ["--no-address",
        "--subnet=" + (.networkInterfaces[0].subnetwork
          | under($of + "/regions/" + ($zone | sub("-[a-z]$"; "")) + "/subnetworks/")),
        "--tags=" + (.tags.items | join(",")), "--shielded-vtpm", "--shielded-integrity-monitoring",
        "--no-shielded-secure-boot", "--enable-nested-virtualization",
        "--image=" + ($boot.initializeParams.sourceImage | under($of + "/global/images/")),
        "--image-project=" + ($of | sub(".*/"; "")),
        "--boot-disk-size=" + $boot.initializeParams.diskSizeGb + "GB",
        "--boot-disk-type=" + ($boot.initializeParams.diskType | under($at + "/diskTypes/"))]
      + (.disks[1:] | map(
        if has("source")
        then (del(.source, .deviceName) | is($disk + {boot: false})) as $held
          | "--disk=name=" + (.source | under($at + "/disks/")) + ",device-name=" + .deviceName
            + ",auto-delete=yes"
        else (del(.initializeParams, .deviceName) | is($disk + {boot: false})) as $filled
          | .initializeParams as $made
          | ($made | keys - ["diskName", "diskSizeGb", "diskType", "sourceSnapshot"] | is([])) as $said
          | "--create-disk=name=" + $made.diskName + ",device-name=" + .deviceName + ",size="
            + $made.diskSizeGb + "GB,type=" + ($made.diskType | under($at + "/diskTypes/")) + ",auto-delete=yes"
            + (if $made | has("sourceSnapshot")
              then ",source-snapshot=" + ($made.sourceSnapshot | under($of + "/global/snapshots/"))
              else "" end)
        end))
      + (if has("serviceAccounts")
        then (.serviceAccounts | map(keys) | is([["email", "scopes"]])) as $account
          | ["--service-account=" + .serviceAccounts[0].email,
            "--scopes=" + (.serviceAccounts[0].scopes | join(","))]
        else ["--no-service-account", "--no-scopes"] end)
      + ["--labels=" + (.labels | to_entries | map(.key + "=" + .value) | join(","))]
      | .[]' <<<"${data}" 2>&1) || unsent=$(tr '\n' ' ' <<<"${listed:-unsaid}")
    mapfile -t words <<<"${listed}"
    name=${words[0]}
    mkdir -p "${beside}"
    made=0
    target=
    [[ -n "${unsent}" ]] || {
      jq -c '.metadata.items' <<<"${data}" >"${beside}/${name}.metadata"
      target=$(cloud instances create "${name}" "--project=${project}" "--zone=${zone}" "${words[@]:1}" \
        --quiet '--format=value(id)' 2>"${said}") || made=$?
    }
    if [[ -n "${unsent}" ]]; then
      answer 400 "$(error 400 "a body gcloud wouldn't send (${unsent% })")"
    elif [[ " ${TAKEN:-} " = *" ${zone} "* ]]; then
      # Made, and the answer lost, as a create cut off is.
      answer 000 ''
      printf 'curl: (28) Operation timed out\n' >&2
      silent=yes
    elif [[ "${made}" = 0 || "${made}" = 124 ]]; then
      # One the stand-in cloud is slow to make says no id at its
      # create, and is made all the same.
      [[ -n "${target}" ]] ||
        target=$(cloud instances describe "${name}" "--project=${project}" "--zone=${zone}" '--format=value(id)')
      [[ -z "${INSERT_UNTARGETED:-}" ]] || target=
      operation insert '' '' "${target}"
      # One that never ends is kept as running still, so each wait
      # on it says so.
      if [[ -n "${INSERT_RUNS:-}" ]]; then
        for kept in "${beside}/operations"/operation-insert-*; do
          jq -c '.status = "RUNNING"' "${kept}" >"${beside}/runs"
          mv "${beside}/runs" "${kept}"
        done
      fi
    else
      # The cloud takes a create it then can't make, and ends its
      # insert with the error, its code first, as of a zone out of
      # stock.
      why=$(tr '\n' ' ' <"${said}")
      why=${why#ERROR: (gcloud.compute.instances.create) }
      code=STAND_IN_REFUSAL
      [[ "${why}" != *ZONE_RESOURCE_POOL_EXHAUSTED* ]] || code=ZONE_RESOURCE_POOL_EXHAUSTED
      operation insert "${why% }" "${code}"
    fi
    ;;
  "POST instances/"*/start | "POST instances/"*/stop)
    verb=${rest##*/}
    name=${rest#instances/}
    name=${name%/*}
    [[ -n "${with_data}" && -z "${data}" ]] || refuse "asked to ${verb} a VM with the body ${data:-left out}, not an empty one"
    words=()
    [[ "${verb}" != stop || "&${query}&" != *"&discardLocalSsd=true&"* ]] || words=(--discard-local-ssd=true)
    if cloud instances "${verb}" "${name}" "--project=${project}" "--zone=${zone}" "${words[@]}" >/dev/null 2>"${said}"; then
      operation "${verb}"
    elif [[ "${verb}" = start && -n "${START_ANSWER_LOST:-}" ]]; then
      answer 000 ''
      printf 'curl: (28) Operation timed out\n' >&2
      silent=yes
    else
      operation "${verb}" "$(tr '\n' ' ' <"${said}")"
    fi
    ;;
  "POST instances/"*/setLabels)
    name=${rest#instances/}
    name=${name%/*}
    has=$(labels_of "${name}")
    if ! jq -e --arg fingerprint "$(fingerprint_of "${name}")" '.labelFingerprint == $fingerprint' <<<"${data}" >/dev/null 2>&1; then
      answer 412 "$(error 412 "Labels fingerprint either invalid or resource labels have changed")"
    elif ! jq -e --argjson has "${has}" '.labels as $new | $has | keys | all(.[]; . as $key | $new | has($key))' <<<"${data}" >/dev/null 2>&1; then
      answer 400 "$(error 400 "the body would drop a label the VM has")"
    else
      mkdir -p "${beside}"
      jq -r --argjson has "${has}" '[.labels | to_entries[] | select($has[.key] != .value) | "\(.key)=\(.value)"] | join(",")' \
        <<<"${data}" >>"${beside}/${name}.labels"
      operation setLabels
    fi
    ;;
  "POST operations/"*/wait)
    name=${rest#operations/}
    name=${name%/*}
    if [[ ! -f "${beside}/operations/${name}" ]]; then
      answer 404 "$(error 404 "The resource 'projects/${project}/zones/${zone}/operations/${name}' was not found")"
    elif [[ -n "${OP_RUNS_ONCE:-}" && ! -e "${OP_RUNS_ONCE}" ]]; then
      : >"${OP_RUNS_ONCE}"
      answer 200 "$(jq -c '.status = "RUNNING" | del(.error)' "${beside}/operations/${name}")"
    else
      answer 200 "$(jq -c . "${beside}/operations/${name}")"
    fi
    ;;
  *) refuse "asked to ${method} ${rest}, which it never is" ;;
  esac
  rm -f "${said}"
done
((${#answered[@]} == 0)) || printf '%s\n' "${answered[@]}"
[[ -z "${silent}" ]] || exit 28
