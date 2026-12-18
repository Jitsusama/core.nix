# shellcheck shell=bash
# gcloud as the check a-made-machine-is-spot-and-holds-no-account has
# provider.sh ask it. Each VM made is a file in $CLOUD named for it,
# holding its zone, a line each for VMs of one name in several zones;
# `instances create` makes one, unless its zone is named in $OUT_OF, which
# it answers as out of spot stock, as Compute Engine does, or in $REFUSED,
# which it refuses as over quota, or in $TAKEN, where it makes the VM and
# then fails, as a create cut off by a timeout does, or in $SLOW, where it
# makes the VM and ends 124, as one whose wait ran out while Compute
# Engine still made it does, and but for a VM its zone holds already,
# which it refuses as existing; its insert, listed by `operations list`
# for the zone, is said done by `operations describe`, its status and a
# tab as gcloud says one with no error, unless its zone is named in
# $LATE_RUNNING, where the first describe of it says it runs yet and
# the next that it is done, or in $LATE_NEVER, where every describe of
# it says it runs yet, or in $LATE_REFUSED, where every describe is refused and the
# VM stays, the provider's to delete, or in $LATE_REFUSED_ONCE, where
# the first describe is refused and the next says it done, or in
# $LATE_ERRED, where it says the
# insert ended done with an error, as Compute Engine does when the
# quota runs out after the VM is listed, and the VM is gone. An
# operation stand-in-curl.sh keeps, as of a create asked of the API, is
# said by `operations describe` of its name as that file says it, its
# status and its first error's code. There is
# no `operations wait`, as gcloud has none. While $WAITS_SAID is set it
# adds to $ASKED what each ask of a make was asked within, the words of
# the `timeout` that runs it, and the second it was asked in: a create
# as `create within`, a describe of a VM's id as `id within`, a list of
# operations as `operations within`, each describe of an insert as
# `insert within`, a describe of a disk as `disk within` and a list of
# the VMs of one name as `named list within`. `instances list
# --filter=name=NAME` says the zones of those by that name, or is
# refused as over quota while $LIST_REFUSED is set, or the first time
# it is asked while $LIST_REFUSED_ONCE is, and
# `instances list --filter=name~^made-gcp-machine-`, as make's count asks
# it, the name, status and id of every VM here, a line a zone, after the
# notice a describe says first, refusing as a describe does while
# $LIST_REFUSED is set and any format but `value(name,status,id)`, and
# ending 124 once it has said them while $LIST_CUT_OFF is set, as a list
# that `timeout` cut off part-way does. Asked that list as list.sh asks
# it, as JSON of each VM's name, id, status, machine type, provisioning,
# labels, times and disks, it says those of every VM here, a VM a zone:
# the labels its create and each add-labels gave it, the time in its
# name as when it was made, when it last started once it has been, when
# it last stopped, which a start leaves said as Compute Engine does, and
# the sizes of the two disks its create asked for; or, while
# $RENTED_SAID names a file, that file's words and nothing else, ending
# as $RENTED_ENDS says, for a check that says what Compute Engine might;
# and first, while $RENTED_WARNED is set, the warning of a zone that
# didn't answer, on its error output, as the one line of JSON gcloud
# writes with structured logs on where it is `structured`, and with
# its time first, as its detailed console format says a line, where it
# is `detailed`. It adds
# `rented within` to $ASKED as `list within` is added, and `rented as`,
# with whether the account was named by a word of the call or by the
# variable alone, the project asked of and the verbosity asked for. Of
# the other list it adds to $ASKED
# what it was asked within, the words of the `timeout` that runs it, as
# `list within`, and `list under the lock` when make's lock, .making
# among the places under $XDG_STATE_HOME, was held as it was asked. While
# the file $LIST_HELD names stands it answers nothing, saying it was
# asked in a file beside it, ending .asked, so a check does something
# of its own between a count's asking and its answer.
# While the file $DELETE_HELD names stands, `instances delete` answers
# nothing in the same way, so a check kills a make while its delete is
# asked, as a node's kill does.
# `instances delete` deletes the one in its zone, `instances stop` stops it there,
# keeping it, as a mark beside $CLOUD, in ${CLOUD}-beside, and refuses one
# in no zone or any once $STOP_REFUSED is set, `instances start` takes
# that mark away, refusing one in no zone or any once $START_REFUSED is
# set, and adds `start of a place marked` to $ASKED when the place's
# folder, under $XDG_STATE_HOME, holds `starting` as it's asked, `start
# of a place its start holds` when that mark is locked then, and `start
# of a place written down` when the last line of `stops` there says
# the place's start was asked; once $START_ANSWER_LOST is `undescribed`
# it also refuses every describe of the VM after, until the mark it
# leaves beside $CLOUD, NAME.undescribed, is taken away; once
# $START_ANSWER_LOST is set it starts the VM and fails all the same, as
# a start whose answer never came back does, and once
# $START_CROSSES_A_SECOND is set it answers only in a later second than
# it was asked in, adding that second to $ASKED as `start answered`.
# `instances describe`
# and `get-guest-attributes` answer for one that's there. Each describe
# first says on its error output that it acts as the agents' account,
# as gcloud does on every call that acts as another, and then, of a VM
# that isn't there, that it wasn't found, both in the words gcloud said
# on 1 December 2026; or, while $DESCRIBE_REFUSED is set, or the first
# time one is asked while $DESCRIBE_REFUSED_ONCE is, that the
# account's token can't be had; or, while $ZONE_UNKNOWN is set, that its
# zone wasn't found, in the words for a VM not found, which are nearer
# a VM's than the `Unknown zone` gcloud says of one today; or, asked for
# `value(status,id,metadata.items.filter(key:room-burst).extract(value).flatten())`,
# its status, id and `room-burst` word, the status $VM_STATUS, else
# TERMINATED once stopped, else RUNNING, and the word $VM_BURST, else
# none, a tab between each as gcloud writes them; or, asked for
# `value(status,scheduling.maxRunDuration.seconds)`, as a start asks,
# its status and the seconds a run of it lasts, 600 or $RUNS_FOR, which
# set empty is a VM keeping none. It refuses a format the provider never asks, so a format
# changed there fails here. Asked for a status, it adds to $ASKED what
# it was asked within, the words of the `timeout` that runs it, as
# `describe within`, and `describe with input` when it was left an input
# other than /dev/null, which is its caller's own; and while
# $DESCRIBE_TIMED_OUT is set it ends 124 having said only its notice, as
# a describe that `timeout` cut off does. get-guest-attributes answers,
# asked for hostkeys/ssh-ed25519, with a host key, or with $HOST_KEY once
# that's set, as a cell on the VM could write it; asked for room/boot,
# with the word of the VM's last boot, an id of its count of boots, one
# at its make and one more at each start, kept while it is stopped as
# the cloud may keep it: the boot before's for the first $BOOT_LATE
# reads after a start, as a boot not yet said, and none at all, failing
# as gcloud does of an attribute not there, while $BOOT_UNSAID is set;
# while $BOOT_HANGS is set, a read after a start hangs for 30 s; each
# such read adds `boot read as` to $ASKED, and how it named its account.
# Each VM's id is its name's and zone's checksum, as create
# says it, unless $INSTANCE_ID says another, as of a VM made again under
# the name, or $REMADE_AFTER_KEY is set and its host key was read already;
# its boot disk is the disk of its name, or $DISK_SOURCE, or the disk
# ${CLOUD}-beside/NAME.boot names, as a swap attached it, under the
# device name persistent-disk-0 or $BOOT_DEVICE, a zonal disk in its
# zone or, while $BOOT_REGIONAL is set, a regional disk of that name;
# asked for JSON, a describe says its id, status and that boot disk,
# and asked for `value(id,disks[0].source)` its id and that disk's
# whole address. Asked for JSON or
# for `value(id,lastAttachTimestamp,lastDetachTimestamp)`, `disks
# describe` says of a disk a check planted as ${CLOUD}-beside/disks/NAME
# that file's JSON, in its zone alone, and of a VM's own boot disk its
# id, zone, image, the VM it's attached to, unless another disk is
# attached as boot, and when it was last attached, $ATTACHED_AT or
# never, and detached, $DETACHED_AT or never. `images
# describe` says the image's id, of made-gcp-machine-node-standin or
# the image $OWN_IMAGE names in its place,
# 4485624313914713517 or $IMAGE_ID, failing when that's set empty, or of
# made-gcp-machine-node-older, 2718281828459045235 or $OLDER_ID, then
# the size of its disk in GiB, 9 as the image of 1 December was, or
# $IMAGE_GIB, and refuses a format but `value(id,diskSizeGb)`, and
# `disks describe`, of a VM there in its zone, the boot disk's image, the
# same or $BOOTED_ID, its id, its name's and zone's checksum or $DISK_ID,
# and when it was last detached, $DETACHED_AT or never. Asked for
# `value(status,disks[].source.basename())`, as a read asks, a describe
# says the VM's status and its disks, a semicolon between them as gcloud
# writes a list: its boot disk, one named NAME-WORD for each word of
# $MORE_DISKS, $ALIEN_DISK as it is, and each copy attached to it, or
# no disk at all while $DISKS_UNSAID is set. Asked for
# `value(disks[].diskSizeGb)`, as a held release asks, it says the
# sizes of a VM's disks in GiB, $DISK_GIBS or 100;200. `operations list`
# of an instance's preemption says the time a check wrote in
# ${CLOUD}-beside/NAME.preempted, or nothing. A VM $REMADE names
# answers with the id 1, as one made again under that name alone.
# `disks create --source-disk` makes a copy, a file in
# ${CLOUD}-beside/copies holding its zone, source and labels: only of a
# disk a VM there holds, in that disk's zone, under a name not yet
# taken, and not one $COPY_REFUSED names. `instances attach-disk`
# attaches a copy there to a VM in its zone, as a mark in
# ${CLOUD}-beside/attached holding the VM, the device name and the mode,
# refusing one attached already or that $ATTACH_REFUSED names;
# `instances detach-disk` takes the mark away, refusing a disk not
# attached to that VM; `disks delete` deletes a copy, or a disk a check
# planted, refusing one attached, one $DELETE_REFUSED names and any
# disk that is neither; asked for `value[separator="|"](id,users.basename())`,
# as a release asks of the boot disks a place booted, `disks describe`
# says of a planted disk its id and the VMs it's attached to, of a VM's
# own boot disk its id and that VM, unless another disk is attached as
# boot, and of any other name that no disk was found; a VM deleted is
# taken from each planted disk's users, as a disk attached to be kept
# outlives it; and
# asked for `value[separator="|"](labels.reads,users.basename())`, as
# an unread asks, `disks describe` says of a copy the place its `reads`
# label names and the VM it's attached to, a bar between them; of a
# VM's own boot disk no label and that VM; of any other name that no
# disk was found, in the words gcloud said on 2 December 2026; and
# nothing while $COPY_UNDESCRIBED is set, refusing as a describe does.
# Asked so with a file for its input, it reads the file to its end, as
# a gcloud that read its input would take the lines a loop was reading.
# A VM asked of its status and how long it runs makes the empty file
# $DESCRIBED_MAKES names, as something written while a start asks.
# `disks list --filter=name=NAME` says the zone of a copy of that name,
# refusing while $DISKS_LIST_REFUSED is set. A VM deleted lets go of
# the copies attached to it. Of a VM's data disk, `disks describe` says
# the snapshot it was made of, the one described or $FILLED_ID, and
# asked for `value(sourceDiskId)`, of one stand-in-curl.sh cloned, the
# id of the disk it is a clone of, or $CLONED_ID; a create asked to
# attach a disk takes one cloned in its zone alone, one asked to fill
# a disk under a name a clone holds in its zone is refused, as the
# cloud makes no second disk of a name, and a VM deleted takes its
# clone with it.
# `snapshots describe`, asked in a project for the id and size alone,
# says of any data- name the id 7716453201188226150 or $SNAPSHOT_ID,
# failing when that's set empty, and a disk of $SNAPSHOT_GIB or 200 GB,
# so only provider.sh's own reading refuses a name. A create copies
# the end its place keeps to $ENDS_SEEN, once that's set, as the end
# kept while Compute Engine makes the VM, and what its place wrote
# down as asked of the cloud to $ASKED_SEEN. For keep (keep.sh), each VM
# keeps beside $CLOUD, in ${CLOUD}-beside, its machine type, whether it's
# stopped and its provisioning, SPOT unless made STANDARD or until
# `set-scheduling`, which only a
# stopped VM takes, and to STANDARD only with --no-preemptible, as Compute
# Engine refuses a spot VM still marked preemptible; `stop` and `start` stop and start it, `start`
# answering as out of stock while $START_OUT_OF is set, and `add-metadata`
# and `add-labels` take anything. A VM started again says the host key
# $KEY_ONCE_STARTED once that's set. Every call is added to the
# file $ASKED names, one a line, its words split by tabs. It refuses any call made with gcloud's file
# logging on, since such logs once grew to 7 GiB that nobody read,
# and any call not acting as the agents' account, since the project's
# calls are never to be the person's.
#
# Long because every ask the provider makes of gcloud is answered from
# the one folder of VMs made and the one set of faults a check plants,
# which a make, a list and a delete each read, so they change together.
#
#   bash stand-in-gcloud.sh ARGUMENT...
set -euo pipefail

# The provider names the account it acts as first on every call, as
# --impersonate-service-account=NAME, since sudo's env_reset on a room
# drops the variable; that word must name the account the variable does,
# and is taken off before the call is read.
named_as=variable
if [[ "${1:-}" = --impersonate-service-account=* ]]; then
  named_as=word
  [[ "${1#--impersonate-service-account=}" = "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT:-}" ]] || {
    printf 'stand-in gcloud: asked as %s, not as its variable says\n' "${1#--impersonate-service-account=}" >&2
    exit 2
  }
  shift
fi

(
  IFS=$'\t'
  printf '%s\n' "$*"
) >>"${ASKED:?}"
[[ "${CLOUDSDK_CORE_DISABLE_FILE_LOGGING:-}" = 1 ]] || {
  printf 'stand-in gcloud: asked with file logging on\n' >&2
  exit 2
}
[[ "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT:-}" = maker@made-up-project.iam.gserviceaccount.com ]] || {
  printf 'stand-in gcloud: asked as %s, not the agents'"'"' account\n' "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT:-its caller}" >&2
  exit 2
}
# Where each call says its access token is, or `none`, a line a call,
# for a check that names a file to keep them in.
[[ -z "${ASKED_FROM:-}" ]] || printf '%s\n' "${CLOUDSDK_AUTH_ACCESS_TOKEN_FILE:-none}" >>"${ASKED_FROM}"

# The value of the flag --$1 among the rest of the words, or nothing.
flag() {
  local name=$1 word
  shift
  for word in "$@"; do
    [[ "${word}" != "--${name}="* ]] || printf '%s\n' "${word#--"${name}"=}"
  done
}

# The id of the VM $1 in zone $2, as Compute Engine would give it.
instance_id() {
  printf '%s %s' "$1" "$2" | cksum | cut -d ' ' -f 1
}

# The name of the disk the VM $1 boots: the one a swap attached, its
# own, or $DISK_SOURCE.
boot_of() {
  if [[ -f "${CLOUD:?}-beside/$1.boot" ]]; then
    cat "${CLOUD}-beside/$1.boot"
  else
    printf '%s\n' "${DISK_SOURCE:-$1}"
  fi
}

# What list.sh asks of every VM here, the one format but
# `value(name,status,id)` that list is answered in.
rented='json(name,id,status,zone,machineType,scheduling.provisioningModel,labels,creationTimestamp,lastStartTimestamp,lastStopTimestamp,lastSuspendedTimestamp,disks[].diskSizeGb)'

# The second $1 as Compute Engine says a time, with its offset.
stamp() {
  date -u -d "@$1" +%Y-%m-%dT%H:%M:%S.000-00:00
}

# The status of the VM $1: $VM_STATUS, else TERMINATED once stopped, else
# RUNNING.
status_of() {
  if [[ -n "${VM_STATUS:-}" ]]; then
    printf '%s\n' "${VM_STATUS}"
  elif [[ -e "${CLOUD:?}-beside/$1.stopped" ]]; then
    printf 'TERMINATED\n'
  else
    printf 'RUNNING\n'
  fi
}

# The first word kept in the file $1, its words split by tabs: a copy's
# zone, or the VM a copy is attached to. Nothing, of no such file.
first_of() {
  local first=
  [[ ! -f "$1" ]] || IFS=$'\t' read -r first _ <"$1" || true
  printf '%s\n' "${first}"
}

# What gcloud says first, on its error output, of every call that acts
# as another account.
notice() {
  printf 'WARNING: This command is using service account impersonation. All API calls will be executed as [%s].\n' \
    "${CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT}" >&2
}

# Adds to $ASKED, while $WAITS_SAID is set, what this call was asked
# within as `$1 within`, the words of the `timeout` that runs it, and
# the second it was asked in, tabs between.
wait_said() {
  [[ -n "${WAITS_SAID:-}" ]] || return 0
  local words at
  words=$(tr '\0' ' ' <"/proc/${PPID}/cmdline")
  at=$(date +%s)
  printf '%s within\t%s\t%s\n' "$1" "${words%% gcloud *}" "${at}" >>"${ASKED}"
}

image=4485624313914713517
case "${1:-} ${2:-} ${3:-}" in
"compute images describe")
  case ${4:-} in
  made-gcp-machine-node-standin | "${OWN_IMAGE:-made-gcp-machine-node-standin}")
    described=${IMAGE_ID-${image}}
    ;;
  made-gcp-machine-node-older) described=${OLDER_ID-2718281828459045235} ;;
  *)
    printf 'stand-in gcloud: asked of the image %s, which is none here\n' "${4:-}" >&2
    exit 2
    ;;
  esac
  [[ -n "${described}" ]] || {
    printf 'ERROR: (gcloud.compute.images.describe) stand-in refusal\n' >&2
    exit 1
  }
  format=$(flag format "${@:5}")
  [[ "${format}" = 'value(id,diskSizeGb)' ]] || {
    printf 'stand-in gcloud: asked images describe %s, which it never is\n' "$*" >&2
    exit 2
  }
  printf '%s\t%s\n' "${described}" "${IMAGE_GIB-9}"
  exit 0
  ;;
"compute snapshots describe")
  name=${4:-}
  shift 4 || true
  project=$(flag project "$@")
  format=$(flag format "$@")
  [[ -n "${project}" && "${format}" = 'value(id,diskSizeGb)' ]] || {
    printf 'stand-in gcloud: asked snapshots describe %s %s, which it never is\n' "${name}" "$*" >&2
    exit 2
  }
  [[ "${name}" = data-* && -n "${SNAPSHOT_ID-7716453201188226150}" ]] || {
    printf 'ERROR: (gcloud.compute.snapshots.describe) %s was not found\n' "${name}" >&2
    exit 1
  }
  printf '%s\t%s\n' "${SNAPSHOT_ID-7716453201188226150}" "${SNAPSHOT_GIB:-200}"
  exit 0
  ;;
"compute disks describe")
  name=${4:-}
  shift 4
  zone=$(flag zone "$@")
  format=$(flag format "$@")
  wait_said disk
  if [[ "${format}" = 'value[separator="|"](labels.reads,users.basename())' ]]; then
    [[ ! -f /dev/stdin ]] || cat >/dev/null
    if [[ -n "${COPY_UNDESCRIBED:-}" ]]; then
      printf 'ERROR: (gcloud.compute.disks.describe) There was a problem refreshing your current auth tokens\n' >&2
      exit 1
    fi
    copy=${CLOUD:?}-beside/copies/${name}
    copy_zone=$(first_of "${copy}")
    if [[ "${copy_zone}" = "${zone}" ]]; then
      reads=
      labelled=$(cut -f 3 "${copy}")
      for label in ${labelled//,/ }; do
        [[ "${label}" != reads=* ]] || reads=${label#reads=}
      done
      holder=$(first_of "${CLOUD}-beside/attached/${name}")
      printf '%s|%s\n' "${reads}" "${holder}"
      exit 0
    fi
    if [[ -f "${CLOUD}/${name}" ]] && grep -qx "${zone}" "${CLOUD}/${name}"; then
      printf '|%s\n' "${name}"
      exit 0
    fi
    project=$(flag project "$@")
    printf "ERROR: (gcloud.compute.disks.describe) HTTPError 404: The resource 'projects/%s/zones/%s/disks/%s' was not found.\n" \
      "${project}" "${zone}" "${name}" >&2
    exit 1
  elif [[ "${format}" = 'value[separator="|"](id,users.basename())' ]]; then
    planted=${CLOUD:?}-beside/disks/${name}
    if [[ -f "${planted}" ]] && jq -e --arg zone "${zone}" '(.zone | split("/") | last) == $zone' "${planted}" >/dev/null; then
      jq -r '"\(.id)|\((.users // []) | map(split("/") | last) | join(";"))"' "${planted}"
      exit 0
    fi
    if [[ -f "${CLOUD}/${name}" ]] && grep -qx "${zone}" "${CLOUD}/${name}"; then
      holder=${name}
      [[ ! -f "${CLOUD}-beside/${name}.boot" ]] || holder=
      disk=${DISK_ID:-}
      [[ -n "${disk}" ]] || disk=$(printf 'disk %s %s' "${name}" "${zone}" | cksum | cut -d ' ' -f 1)
      printf '%s|%s\n' "${disk}" "${holder}"
      exit 0
    fi
    project=$(flag project "$@")
    printf "ERROR: (gcloud.compute.disks.describe) HTTPError 404: The resource 'projects/%s/zones/%s/disks/%s' was not found.\n" \
      "${project}" "${zone}" "${name}" >&2
    exit 1
  elif [[ "${name}" = *-data ]]; then
    [[ -f "${CLOUD:?}/${name%-data}" ]] || exit 1
    grep -qx "${zone}" "${CLOUD}/${name%-data}" || exit 1
    # A data disk that is a clone says the disk it was cloned of.
    if [[ "${format}" = 'value(sourceDiskId)' ]]; then
      [[ -f "${CLOUD}-beside/clones/${name}" ]] || exit 0
      cloned=$(sed -n 2p "${CLOUD}-beside/clones/${name}")
      printf '%s\n' "${CLONED_ID-${cloned}}"
      exit 0
    fi
    [[ "${format}" = 'value(sourceSnapshotId)' ]] || {
      printf 'stand-in gcloud: asked disks describe %s %s, which it never is\n' "${name}" "$*" >&2
      exit 2
    }
    printf '%s\n' "${FILLED_ID-${SNAPSHOT_ID-7716453201188226150}}"
    exit 0
  fi
  planted=${CLOUD:?}-beside/disks/${name}
  if [[ -f "${planted}" ]]; then
    jq -e --arg zone "${zone}" '(.zone | split("/") | last) == $zone' "${planted}" >/dev/null || exit 1
    case ${format} in
    json) cat "${planted}" ;;
    'value(id,lastAttachTimestamp,lastDetachTimestamp)')
      jq -r '[.id, (.lastAttachTimestamp // ""), (.lastDetachTimestamp // "")] | @tsv' "${planted}"
      ;;
    *)
      printf 'stand-in gcloud: asked disks describe %s, which it never is\n' "$*" >&2
      exit 2
      ;;
    esac
    exit 0
  fi
  [[ -f "${CLOUD:?}/${name}" ]] || exit 1
  grep -qx "${zone}" "${CLOUD}/${name}" || exit 1
  disk=${DISK_ID:-$(printf 'disk %s %s' "${name}" "${zone}" | cksum | cut -d ' ' -f 1)}
  case ${format} in
  json)
    users=[]
    [[ -f "${CLOUD}-beside/${name}.boot" ]] || users="[\"projects/p/zones/${zone}/instances/${name}\"]"
    jq -n --arg id "${disk}" --arg zone "${zone}" --arg image "${BOOTED_ID:-${IMAGE_ID:-${image}}}" \
      --argjson users "${users}" --arg attached "${ATTACHED_AT:-}" --arg detached "${DETACHED_AT:-}" \
      '{id: $id, zone: "projects/p/zones/\($zone)", sourceImageId: $image, users: $users}
      + (if $attached == "" then {} else {lastAttachTimestamp: $attached} end)
      + (if $detached == "" then {} else {lastDetachTimestamp: $detached} end)
      | if .users == [] then del(.users) else . end'
    ;;
  'value(id,lastAttachTimestamp,lastDetachTimestamp)')
    printf '%s\t%s\t%s\n' "${disk}" "${ATTACHED_AT:-}" "${DETACHED_AT:-}"
    ;;
  'value(sourceImageId,id)')
    printf '%s\t%s\n' "${BOOTED_ID:-${IMAGE_ID:-${image}}}" "${disk}"
    ;;
  'value(id,lastDetachTimestamp)') printf '%s\t%s\n' "${disk}" "${DETACHED_AT:-}" ;;
  *)
    printf 'stand-in gcloud: asked disks describe %s, which it never is\n' "$*" >&2
    exit 2
    ;;
  esac
  exit 0
  ;;
"compute disks create")
  name=${4:-}
  shift 4
  zone=$(flag zone "$@")
  source=$(flag source-disk "$@")
  source_zone=$(flag source-disk-zone "$@")
  labelled=$(flag labels "$@")
  held=
  for vm in "${CLOUD:?}"/made-gcp-machine-*; do
    [[ -f "${vm}" ]] || continue
    grep -qx "${zone}" "${vm}" || continue
    [[ "${source}" != "${vm##*/}" ]] || held=yes
    for more in ${MORE_DISKS:-}; do
      [[ "${source}" != "${vm##*/}-${more}" ]] || held=yes
    done
  done
  if [[ -z "${held}" || "${source_zone}" != "${zone}" ]]; then
    printf "ERROR: (gcloud.compute.disks.create) The resource 'disks/%s' was not found in %s\n" "${source}" "${zone}" >&2
    exit 1
  fi
  if [[ -e "${CLOUD}-beside/copies/${name}" || " ${COPY_REFUSED:-} " = *" ${name} "* ]]; then
    printf 'ERROR: (gcloud.compute.disks.create) stand-in refusal of %s\n' "${name}" >&2
    exit 1
  fi
  mkdir -p "${CLOUD}-beside/copies"
  printf '%s\t%s\t%s\n' "${zone}" "${source}" "${labelled}" >"${CLOUD}-beside/copies/${name}"
  exit 0
  ;;
"compute disks delete")
  name=${4:-}
  shift 4
  zone=$(flag zone "$@")
  planted=${CLOUD:?}-beside/disks/${name}
  if [[ -f "${planted}" ]] && jq -e --arg zone "${zone}" '(.zone | split("/") | last) == $zone' "${planted}" >/dev/null; then
    if ! jq -e '(.users // []) == []' "${planted}" >/dev/null || [[ " ${DELETE_REFUSED:-} " = *" ${name} "* ]]; then
      printf 'ERROR: (gcloud.compute.disks.delete) The disk %s is already being used\n' "${name}" >&2
      exit 1
    fi
    rm "${planted}"
    exit 0
  fi
  copy=${CLOUD}-beside/copies/${name}
  copy_zone=$(first_of "${copy}")
  if [[ "${copy_zone}" != "${zone}" ]]; then
    printf "ERROR: (gcloud.compute.disks.delete) The resource 'disks/%s' was not found in %s\n" "${name}" "${zone}" >&2
    exit 1
  fi
  if [[ -e "${CLOUD}-beside/attached/${name}" || " ${DELETE_REFUSED:-} " = *" ${name} "* ]]; then
    printf 'ERROR: (gcloud.compute.disks.delete) The disk %s is already being used\n' "${name}" >&2
    exit 1
  fi
  rm "${copy}"
  exit 0
  ;;
"compute disks list")
  shift 3
  if [[ -n "${DISKS_LIST_REFUSED:-}" ]]; then
    printf 'ERROR: (gcloud.compute.disks.list) There was a problem refreshing your current auth tokens\n' >&2
    exit 1
  fi
  filter=$(flag filter "$@")
  format=$(flag format "$@")
  [[ "${filter}" = name=* && "${format}" = 'value(zone.basename())' ]] || {
    printf 'stand-in gcloud: asked disks list %s, which it never is\n' "$*" >&2
    exit 2
  }
  copy_zone=$(first_of "${CLOUD:?}-beside/copies/${filter#name=}")
  [[ -z "${copy_zone}" ]] || printf '%s\n' "${copy_zone}"
  exit 0
  ;;
"compute operations list")
  shift 3
  wait_said operations
  zone=$(flag zones "$@")
  filter=$(flag filter "$@")
  name=${filter##*/instances/}
  name=${name%$}
  format=$(flag format "$@")
  if [[ "${filter}" = "operationType=compute.instances.preempted AND targetLink~/instances/"* &&
    "${format}" = 'value(insertTime)' ]]; then
    [[ ! -f "${CLOUD:?}-beside/${name}.preempted" ]] || cat "${CLOUD}-beside/${name}.preempted"
    exit 0
  fi
  [[ "${filter}" = "operationType=insert AND targetLink~/instances/"* &&
    "${format}" = 'value(name)' ]] || {
    printf 'stand-in gcloud: asked operations list %s, which it never is\n' "$*" >&2
    exit 2
  }
  [[ ! -f "${CLOUD:?}/${name}" ]] || ! grep -qx "${zone}" "${CLOUD}/${name}" ||
    printf 'operation-insert-%s-%s\n' "${name}" "${zone}"
  exit 0
  ;;
"compute operations describe")
  op=${4:-}
  shift 4
  zone=$(flag zone "$@")
  name=${op#operation-insert-}
  name=${name%-"${zone}"}
  format=$(flag format "$@")
  if [[ "${op}" =~ ^operation-[a-zA-Z]+-[0-9]+$ && -f "${CLOUD:?}-beside/operations/${op}" &&
    "${format}" = 'value(status,error.errors[0].code)' ]]; then
    jq -r '[.status, .error.errors[0].code // ""] | join("\t")' "${CLOUD}-beside/operations/${op}"
    exit 0
  fi
  [[ "${op}" = "operation-insert-${name}-${zone}" && -f "${CLOUD:?}/${name}" &&
    "${format}" = 'value(status,error.errors[0].code)' ]] || {
    printf 'stand-in gcloud: asked operations describe %s %s, which it never is\n' "${op}" "$*" >&2
    exit 2
  }
  wait_said insert
  if [[ " ${LATE_RUNNING:-} " = *" ${zone} "* && ! -e "${CLOUD}-beside/${name}.insert-asked" ]]; then
    : >"${CLOUD}-beside/${name}.insert-asked"
    printf 'RUNNING\t\n'
    exit 0
  fi
  if [[ " ${LATE_REFUSED_ONCE:-} " = *" ${zone} "* && ! -e "${CLOUD}-beside/${name}.insert-refused" ]]; then
    : >"${CLOUD}-beside/${name}.insert-refused"
    printf 'ERROR: (gcloud.compute.operations.describe) Could not fetch resource in %s\n' "${zone}" >&2
    exit 1
  fi
  if [[ " ${LATE_NEVER:-} " = *" ${zone} "* ]]; then
    printf 'RUNNING\t\n'
    exit 0
  fi
  if [[ " ${LATE_REFUSED:-} " = *" ${zone} "* ]]; then
    printf 'ERROR: (gcloud.compute.operations.describe) Could not fetch resource in %s\n' "${zone}" >&2
    exit 1
  fi
  if [[ " ${LATE_ERRED:-} " = *" ${zone} "* ]]; then
    left=$(grep -vx "${zone}" "${CLOUD}/${name}" || true)
    if [[ -n "${left}" ]]; then printf '%s\n' "${left}" >"${CLOUD}/${name}"; else rm "${CLOUD}/${name}"; fi
    printf 'DONE\tQUOTA_EXCEEDED\n'
    exit 0
  fi
  printf 'DONE\t\n'
  exit 0
  ;;
"compute instances "*) ;;
*)
  printf 'stand-in gcloud: asked %s, which it never is\n' "$*" >&2
  exit 2
  ;;
esac
verb=${3:-}
name=${4:-}
# The project a call names, which a list names where the rest name a VM.
of=$(flag project "$@")
shift 4 || true
zone=$(flag zone "$@")
format=$(flag format "$@")
# The format a link asks its VM's status, id and burst word in.
said_of_vm='value(status,id,metadata.items.filter(key:room-burst).extract(value).flatten())'
case ${verb} in
create)
  if [[ " ${OUT_OF:-} " = *" ${zone} "* ]]; then
    printf 'ERROR: (gcloud.compute.instances.create) ZONE_RESOURCE_POOL_EXHAUSTED in %s\n' \
      "${zone}" >&2
    exit 1
  fi
  if [[ " ${REFUSED:-} " = *" ${zone} "* ]]; then
    printf "ERROR: (gcloud.compute.instances.create) Quota 'C3_CPUS' exceeded in %s\n" \
      "${zone}" >&2
    exit 1
  fi
  # A disk a create is asked to attach is one stand-in-curl.sh cloned
  # in the zone, or the create is refused as of a disk not found.
  attached=$(flag disk "$@")
  if [[ -n "${attached}" ]]; then
    attached=${attached#name=}
    attached=${attached%%,*}
    cloned_in=$(sed -n 1p "${CLOUD:?}-beside/clones/${attached}" 2>/dev/null) || cloned_in=
    if [[ "${cloned_in}" != "${zone}" ]]; then
      printf "ERROR: (gcloud.compute.instances.create) The resource 'disks/%s' was not found in %s\n" \
        "${attached}" "${zone}" >&2
      exit 1
    fi
  fi
  # A disk a create is asked to fill is no second of its name: one a
  # clone holds in the zone is refused.
  fills_as=$(flag create-disk "$@" | tr ',' '\n' | sed -n 's/^name=//p')
  cloned_in=$(sed -n 1p "${CLOUD:?}-beside/clones/${fills_as:-none}" 2>/dev/null) || cloned_in=
  if [[ -n "${fills_as}" && "${cloned_in}" = "${zone}" ]]; then
    asked_of=$(flag project "$@")
    printf "ERROR: (gcloud.compute.instances.create) The resource 'projects/%s/zones/%s/disks/%s' already exists\n" \
      "${asked_of}" "${zone}" "${fills_as}" >&2
    exit 1
  fi
  # A VM the zone holds already is no second one's name.
  if grep -qsx -- "${zone}" "${CLOUD:?}/${name}"; then
    asked_of=$(flag project "$@")
    printf "ERROR: (gcloud.compute.instances.create) The resource 'projects/%s/zones/%s/instances/%s' already exists\n" \
      "${asked_of}" "${zone}" "${name}" >&2
    exit 1
  fi
  wait_said create
  printf '%s\n' "${zone}" >>"${CLOUD:?}/${name}"
  mkdir -p "${CLOUD}-beside"
  flag machine-type "$@" >"${CLOUD}-beside/${name}.type"
  flag labels "$@" >"${CLOUD}-beside/${name}.labels"
  {
    flag boot-disk-size "$@"
    flag create-disk "$@" | tr ',' '\n' | sed -n 's/^size=//p'
  } | tr -d GB >"${CLOUD}-beside/${name}.disks"
  [[ " $* " != *" --provisioning-model=STANDARD "* ]] ||
    printf 'STANDARD\n' >"${CLOUD}-beside/${name}.model"
  if [[ -n "${ENDS_SEEN:-}" ]]; then
    cp "${XDG_STATE_HOME:?}/kept-apart/gcp-provider/places/${name}/ends" "${ENDS_SEEN}"
  fi
  if [[ -n "${ASKED_SEEN:-}" ]]; then
    cp "${XDG_STATE_HOME:?}/kept-apart/gcp-provider/places/${name}/asked" "${ASKED_SEEN}"
  fi
  if [[ " ${TAKEN:-} " = *" ${zone} "* ]]; then
    printf 'ERROR: (gcloud.compute.instances.create) timed out waiting in %s\n' "${zone}" >&2
    exit 1
  fi
  [[ " ${SLOW:-} " != *" ${zone} "* ]] || exit 124
  if [[ "${format}" = 'value(id)' ]]; then
    instance_id "${name}" "${zone}"
  fi
  ;;
list)
  filter=$(flag filter "$@")
  [[ "${filter}" = 'name~^made-gcp-machine-' ]] || wait_said 'named list'
  if [[ -n "${LIST_REFUSED_ONCE:-}" && "${filter}" != 'name~^made-gcp-machine-' &&
    ! -e "${CLOUD:?}-beside/list-refused" ]]; then
    mkdir -p "${CLOUD}-beside"
    : >"${CLOUD}-beside/list-refused"
    printf "ERROR: (gcloud.compute.instances.list) Quota exceeded for quota metric 'Read requests'\n" >&2
    exit 1
  fi
  if [[ -n "${LIST_REFUSED:-}" && "${filter}" != 'name~^made-gcp-machine-' ]]; then
    printf "ERROR: (gcloud.compute.instances.list) Quota exceeded for quota metric 'Read requests'\n" >&2
    exit 1
  fi
  if [[ "${filter}" = 'name~^made-gcp-machine-' && "${format}" = "${rented}" ]]; then
    notice
    within=$(tr '\0' ' ' <"/proc/${PPID}/cmdline")
    printf 'rented within\t%s\n' "${within%% gcloud *}" >>"${ASKED}"
    saying=$(flag verbosity "$@")
    printf 'rented as\t%s\tof\t%s\tsaying\t%s\n' "${named_as}" "${of}" \
      "${saying}" >>"${ASKED}"
    if [[ -n "${LIST_REFUSED:-}" ]]; then
      printf 'ERROR: (gcloud.compute.instances.list) There was a problem refreshing your current auth tokens\n' >&2
      exit 1
    fi
    case "${RENTED_WARNED:-}" in
    '') ;;
    structured)
      printf '{"version": "0.0.1", "verbosity": "WARNING", "timestamp": "2026-12-05T11:00:00.000Z", "message": "Some requests did not succeed:\\n - Internal error."}\n' >&2
      ;;
    detailed)
      # As core/console_log_format=detailed says a line: its time first.
      printf '2026-12-05 11:00:00,351 WARNING: Some requests did not succeed:\n - Internal error.\n' >&2
      ;;
    *)
      printf 'WARNING: Some requests did not succeed:\n - Internal error. Please try again or contact Google Support.\n' >&2
      ;;
    esac
    if [[ -n "${RENTED_SAID:-}" ]]; then
      cat "${RENTED_SAID}"
      exit "${RENTED_ENDS:-0}"
    fi
    for made in "${CLOUD:?}"/made-gcp-machine-*; do
      [[ -f "${made}" ]] || continue
      vm=${made##*/}
      beside=${CLOUD}-beside/${vm}
      status=$(status_of "${vm}")
      model=SPOT
      [[ ! -f "${beside}.model" ]] || model=$(<"${beside}.model")
      at=${vm##*-}
      [[ "${at}" =~ ^[0-9]+$ ]] || at=0
      made_at=$(stamp "${at}")
      started=
      if [[ -e "${beside}.started" ]]; then
        started=$(stat -c %Y "${beside}.started")
        started=$(stamp "${started}")
      fi
      stopped=
      if [[ -e "${beside}.last-stop" ]]; then
        stopped=$(stat -c %Y "${beside}.last-stop")
        stopped=$(stamp "${stopped}")
      fi
      labels=$(tr '\n' ',' <"${beside}.labels")
      disks=$(tr '\n' ' ' <"${beside}.disks")
      while read -r zone; do
        listed_id=${INSTANCE_ID:-}
        [[ -n "${listed_id}" ]] || listed_id=$(instance_id "${vm}" "${zone}")
        jq -n --arg name "${vm}" --arg status "${status}" --arg zone "${zone}" \
          --arg type "$(<"${beside}.type")" --arg model "${model}" \
          --arg labels "${labels}" --arg made "${made_at}" \
          --arg started "${started}" --arg stopped "${stopped}" \
          --arg disks "${disks}" \
          --arg id "${listed_id}" \
          '{name: $name, id: $id, status: $status,
            zone: "https://www.googleapis.com/compute/v1/projects/stand-in/zones/\($zone)",
            machineType: "https://www.googleapis.com/compute/v1/projects/stand-in/zones/\($zone)/machineTypes/\($type)",
            scheduling: {provisioningModel: $model},
            labels: ($labels | split(",") | map(select(. != "") | split("=") | {(.[0]): .[1]}) | add // {}),
            creationTimestamp: $made,
            disks: ($disks | split(" ") | map(select(. != "") | {diskSizeGb: .}))}
           + (if $started == "" then {} else {lastStartTimestamp: $started} end)
           + (if $stopped == "" then {} else {lastStopTimestamp: $stopped} end)'
      done <"${made}"
    done | jq -s .
    [[ -z "${LIST_CUT_OFF:-}" ]] || exit 124
    exit 0
  fi
  if [[ "${filter}" = 'name~^made-gcp-machine-' ]]; then
    notice
    within=$(tr '\0' ' ' <"/proc/${PPID}/cmdline")
    printf 'list within\t%s\n' "${within%% gcloud *}" >>"${ASKED}"
    making=${XDG_STATE_HOME:?}/kept-apart/gcp-provider/places/.making
    [[ ! -e "${making}" ]] || flock -n "${making}" true ||
      printf 'list under the lock\n' >>"${ASKED}"
    if [[ -n "${LIST_HELD:-}" ]]; then
      : >"${LIST_HELD}.asked"
      while [[ -e "${LIST_HELD}" ]]; do
        sleep 0.05 # polled, until the check that held the list lets it go
      done
    fi
    if [[ -n "${LIST_REFUSED:-}" ]]; then
      printf 'ERROR: (gcloud.compute.instances.list) There was a problem refreshing your current auth tokens\n' >&2
      exit 1
    fi
    [[ "${format}" = 'value(name,status,id)' ]] || {
      printf 'stand-in gcloud: asked instances list %s, which it never is\n' "$*" >&2
      exit 2
    }
    for made in "${CLOUD:?}"/made-gcp-machine-*; do
      [[ -f "${made}" ]] || continue
      status=$(status_of "${made##*/}")
      while read -r zone; do
        id=$(instance_id "${made##*/}" "${zone}")
        printf '%s\t%s\t%s\n' "${made##*/}" "${status}" "${INSTANCE_ID:-${id}}"
      done <"${made}"
    done
    [[ -z "${LIST_CUT_OFF:-}" ]] || exit 124
    exit 0
  fi
  made=${CLOUD:?}/${filter#name=}
  [[ ! -f "${made}" ]] || cat "${made}"
  ;;
delete)
  if [[ -n "${DELETE_HELD:-}" ]]; then
    : >"${DELETE_HELD}.asked"
    while [[ -e "${DELETE_HELD}" ]]; do
      sleep 0.05 # polled, until the check that held the delete lets it go
    done
  fi
  if [[ ! -f "${CLOUD:?}/${name}" ]] || ! grep -qx "${zone}" "${CLOUD}/${name}"; then
    printf 'ERROR: (gcloud.compute.instances.delete) %s not found in %s\n' "${name}" "${zone}" >&2
    exit 1
  fi
  left=$(grep -vx "${zone}" "${CLOUD}/${name}" || true)
  if [[ -n "${left}" ]]; then
    printf '%s\n' "${left}" >"${CLOUD}/${name}"
  else
    rm "${CLOUD}/${name}"
    rm -f "${CLOUD}-beside/${name}.stopped" "${CLOUD}-beside/clones/${name}-data"
    for mark in "${CLOUD}-beside"/attached/*; do
      holder=$(first_of "${mark}")
      [[ "${holder}" != "${name}" ]] || rm "${mark}"
    done
    for planted in "${CLOUD}-beside"/disks/*; do
      [[ -f "${planted}" ]] || continue
      jq --arg vm "${name}" '.users = ((.users // []) | map(select((split("/") | last) != $vm)))' \
        "${planted}" >"${planted}.new"
      mv "${planted}.new" "${planted}"
    done
    rm -f "${CLOUD}-beside/${name}.boot"
  fi
  ;;
attach-disk)
  disk=$(flag disk "$@")
  device=$(flag device-name "$@")
  mode=$(flag mode "$@")
  copy_zone=$(first_of "${CLOUD:?}-beside/copies/${disk}")
  if [[ ! -f "${CLOUD}/${name}" ]] || ! grep -qx "${zone}" "${CLOUD}/${name}" ||
    [[ "${copy_zone}" != "${zone}" ]]; then
    printf 'ERROR: (gcloud.compute.instances.attach-disk) %s or %s not found in %s\n' "${name}" "${disk}" "${zone}" >&2
    exit 1
  fi
  if [[ -e "${CLOUD}-beside/attached/${disk}" || " ${ATTACH_REFUSED:-} " = *" ${disk} "* ]]; then
    printf 'ERROR: (gcloud.compute.instances.attach-disk) stand-in refusal of %s\n' "${disk}" >&2
    exit 1
  fi
  mkdir -p "${CLOUD}-beside/attached"
  printf '%s\t%s\t%s\n' "${name}" "${device}" "${mode}" >"${CLOUD}-beside/attached/${disk}"
  ;;
detach-disk)
  disk=$(flag disk "$@")
  mark=${CLOUD:?}-beside/attached/${disk}
  holder=$(first_of "${mark}")
  if [[ "${holder}" != "${name}" ]]; then
    printf 'ERROR: (gcloud.compute.instances.detach-disk) %s is not attached to %s\n' "${disk}" "${name}" >&2
    exit 1
  fi
  rm "${mark}"
  ;;
stop)
  if [[ ! -f "${CLOUD:?}/${name}" ]] || ! grep -qx "${zone}" "${CLOUD}/${name}"; then
    printf 'ERROR: (gcloud.compute.instances.stop) %s not found in %s\n' "${name}" "${zone}" >&2
    exit 1
  fi
  if [[ -n "${STOP_REFUSED:-}" ]]; then
    printf 'ERROR: (gcloud.compute.instances.stop) stand-in refusal of %s\n' "${name}" >&2
    exit 1
  fi
  # Compute Engine refuses to stop a shape with local disks unless told
  # to drop them; any VM here may be one, so a stop that doesn't is.
  if [[ " $* " != *" --discard-local-ssd=true "* ]]; then
    printf 'ERROR: (gcloud.compute.instances.stop) %s has local SSDs and --discard-local-ssd is unset\n' "${name}" >&2
    exit 1
  fi
  mkdir -p "${CLOUD}-beside"
  : >"${CLOUD}-beside/${name}.stopped"
  touch "${CLOUD}-beside/${name}.last-stop"
  ;;
start)
  if [[ ! -f "${CLOUD:?}/${name}" ]] || ! grep -qx "${zone}" "${CLOUD}/${name}"; then
    printf 'ERROR: (gcloud.compute.instances.start) %s not found in %s\n' "${name}" "${zone}" >&2
    exit 1
  fi
  if [[ -n "${START_REFUSED:-}" ]]; then
    printf 'ERROR: (gcloud.compute.instances.start) stand-in refusal of %s\n' "${name}" >&2
    exit 1
  fi
  [[ -z "${START_OUT_OF:-}" ]] || {
    printf 'ERROR: (gcloud.compute.instances.start) ZONE_RESOURCE_POOL_EXHAUSTED in %s\n' "${zone}" >&2
    exit 1
  }
  [[ ! -e "${XDG_STATE_HOME:?}/kept-apart/gcp-provider/places/${name}/starting" ]] ||
    printf 'start of a place marked\n' >>"${ASKED}"
  [[ ! -e "${XDG_STATE_HOME}/kept-apart/gcp-provider/places/${name}/starting" ]] ||
    flock -n "${XDG_STATE_HOME}/kept-apart/gcp-provider/places/${name}/starting" true ||
    printf 'start of a place its start holds\n' >>"${ASKED}"
  last=$(tail -n 1 "${XDG_STATE_HOME}/kept-apart/gcp-provider/stops" 2>/dev/null) || last=
  [[ "${last}" != *" ${name} "*" start asked"* ]] ||
    printf 'start of a place written down\n' >>"${ASKED}"
  rm -f "${CLOUD}-beside/${name}.stopped"
  touch "${CLOUD}-beside/${name}.started"
  boots=1
  [[ ! -s "${CLOUD}-beside/${name}.boots" ]] || boots=$(<"${CLOUD}-beside/${name}.boots")
  printf '%s\n' "$((boots + 1))" >"${CLOUD}-beside/${name}.boots"
  : >"${CLOUD}-beside/${name}.boot-reads"
  printf '%s\n' "${BOOT_LATE:-0}" >"${CLOUD}-beside/${name}.boot-late"
  # A boot not late says its word as it starts, read or not.
  [[ "${BOOT_LATE:-0}" != 0 ]] ||
    printf '%s\n' "$((boots + 1))" >"${CLOUD}-beside/${name}.boot-said"
  if [[ -n "${START_CROSSES_A_SECOND:-}" ]]; then
    asked=$(date +%s)
    until answered=$(date +%s) && ((answered > asked)); do
      sleep 0.05
    done
    printf 'start answered\t%s\n' "${answered}" >>"${ASKED}"
  fi
  [[ "${START_ANSWER_LOST:-}" != undescribed ]] || : >"${CLOUD}-beside/${name}.undescribed"
  if [[ -n "${START_ANSWER_LOST:-}" ]]; then
    printf 'ERROR: (gcloud.compute.instances.start) stand-in loss of the answer for %s\n' "${name}" >&2
    exit 1
  fi
  ;;
describe)
  project=$(flag project "$@")
  notice
  if [[ "${format}" = "${said_of_vm}" ]]; then
    within=$(tr '\0' ' ' <"/proc/${PPID}/cmdline")
    printf 'describe within\t%s\n' "${within%% gcloud *}" >>"${ASKED}"
    [[ /proc/self/fd/0 -ef /dev/null ]] || printf 'describe with input\n' >>"${ASKED}"
    [[ -z "${DESCRIBE_TIMED_OUT:-}" ]] || exit 124
  fi
  if [[ -n "${DESCRIBE_REFUSED_ONCE:-}" && ! -e "${CLOUD:?}-beside/describe-refused" ]]; then
    mkdir -p "${CLOUD}-beside"
    : >"${CLOUD}-beside/describe-refused"
    printf 'ERROR: (gcloud.compute.instances.describe) There was a problem refreshing your current auth tokens\n' >&2
    exit 1
  fi
  if [[ -n "${DESCRIBE_REFUSED:-}" || -e "${CLOUD:?}-beside/${name}.undescribed" ]]; then
    printf 'ERROR: (gcloud.compute.instances.describe) There was a problem refreshing your current auth tokens\n' >&2
    exit 1
  fi
  if [[ -n "${ZONE_UNKNOWN:-}" ]]; then
    printf 'ERROR: (gcloud.compute.instances.describe) Could not fetch resource:\n' >&2
    printf " - The resource 'projects/%s/zones/%s' was not found\n" "${project}" "${zone}" >&2
    exit 1
  fi
  if [[ ! -f "${CLOUD:?}/${name}" ]] || ! grep -qx "${zone}" "${CLOUD}/${name}"; then
    printf 'ERROR: (gcloud.compute.instances.describe) Could not fetch resource:\n' >&2
    printf " - The resource 'projects/%s/zones/%s/instances/%s' was not found\n" \
      "${project}" "${zone}" "${name}" >&2
    exit 1
  fi
  if [[ "${format}" = 'value(status,scheduling.provisioningModel,machineType.basename())' ]]; then
    status=RUNNING
    [[ ! -e "${CLOUD}-beside/${name}.stopped" ]] || status=TERMINATED
    model=SPOT
    [[ ! -e "${CLOUD}-beside/${name}.model" ]] || model=$(<"${CLOUD}-beside/${name}.model")
    printf '%s\t%s\t%s\n' "${status}" "${model}" "$(<"${CLOUD}-beside/${name}.type")"
    exit 0
  elif [[ "${format}" = 'value(id)' ]]; then
    wait_said id
    instance_id "${name}" "${zone}"
    exit 0
  fi
  if [[ -n "${INSTANCE_ID:-}" ]]; then
    id=${INSTANCE_ID}
  elif [[ "${REMADE:-}" = "${name}" ]]; then
    id=1
  elif [[ -n "${REMADE_AFTER_KEY:-}" ]] &&
    grep -P "^compute\tinstances\tget-guest-attributes\t${name}\t" "${ASKED}" |
    grep -qF -- --query-path=hostkeys/ssh-ed25519; then
    id=1
  else
    id=$(instance_id "${name}" "${zone}")
  fi
  status=$(status_of "${name}")
  boot=$(boot_of "${name}")
  where=zones/${zone}
  [[ -z "${BOOT_REGIONAL:-}" ]] || where=regions/${zone%-*}
  case ${format} in
  'value(id,disks[0].source)')
    printf '%s\thttps://www.googleapis.com/compute/v1/projects/p/%s/disks/%s\n' "${id}" "${where}" "${boot}"
    ;;
  json)
    jq -n --arg id "${id}" --arg status "${status}" --arg where "${where}" \
      --arg boot "${boot}" --arg device "${BOOT_DEVICE:-persistent-disk-0}" \
      '{id: $id, status: $status, disks: [{boot: true, deviceName: $device,
        source: "https://www.googleapis.com/compute/v1/projects/p/\($where)/disks/\($boot)"}]}'
    ;;
  "${said_of_vm}") printf '%s\t%s\t%s\n' "${status}" "${id}" "${VM_BURST:-}" ;;
  'value(disks[].diskSizeGb)') printf '%s\n' "${DISK_GIBS:-100;200}" ;;
  'value(status,scheduling.maxRunDuration.seconds)')
    [[ -z "${DESCRIBED_MAKES:-}" ]] || : >"${DESCRIBED_MAKES}"
    printf '%s\t%s\n' "${status}" "${RUNS_FOR-600}"
    ;;
  'value(status,disks[].source.basename())')
    disks=${DISK_SOURCE:-${name}}
    for more in ${MORE_DISKS:-}; do
      disks+=";${name}-${more}"
    done
    [[ -z "${ALIEN_DISK:-}" ]] || disks+=";${ALIEN_DISK}"
    for mark in "${CLOUD}-beside"/attached/*; do
      holder=$(first_of "${mark}")
      [[ "${holder}" != "${name}" ]] || disks+=";${mark##*/}"
    done
    [[ -z "${DISKS_UNSAID:-}" ]] || disks=
    printf '%s\t%s\n' "${status}" "${disks}"
    ;;
  *)
    printf 'stand-in gcloud: asked instances describe %s, which it never is\n' "$*" >&2
    exit 2
    ;;
  esac
  ;;
set-scheduling)
  [[ -e "${CLOUD:?}-beside/${name}.stopped" ]] || {
    printf 'ERROR: (gcloud.compute.instances.set-scheduling) the instance must be stopped\n' >&2
    exit 1
  }
  [[ " $* " = *" --no-preemptible "* ]] || {
    printf "ERROR: (gcloud.compute.instances.set-scheduling) Invalid value for field 'resource.provisioningModel': 'STANDARD'. For preemptible, only allowed provisioning_model value is SPOT.\n" >&2
    exit 1
  }
  printf 'STANDARD\n' >"${CLOUD}-beside/${name}.model"
  ;;
add-metadata) ;;
add-labels)
  mkdir -p "${CLOUD:?}-beside"
  flag labels "$@" >>"${CLOUD}-beside/${name}.labels"
  ;;
get-guest-attributes)
  [[ -f "${CLOUD:?}/${name}" ]] || exit 1
  path=$(flag query-path "$@")
  if [[ "${path}" = room/boot ]]; then
    printf 'boot read as\t%s\n' "${named_as}" >>"${ASKED}"
    [[ -z "${BOOT_UNSAID:-}" ]] || {
      printf 'ERROR: (gcloud.compute.instances.get-guest-attributes) The resource was not found\n' >&2
      exit 1
    }
    boots=1
    [[ ! -s "${CLOUD}-beside/${name}.boots" ]] || boots=$(<"${CLOUD}-beside/${name}.boots")
    # Counted only once a start has begun the count, and while the VM
    # runs: the boot says its word at the read past the lateness its
    # start was given, and the word is kept, so a read while the VM is
    # stopped, before a start or during one a stop overtook, says the
    # last word a boot said, the make's while none has.
    if [[ -e "${CLOUD}-beside/${name}.boot-reads" && ! -e "${CLOUD}-beside/${name}.stopped" ]]; then
      [[ -z "${BOOT_HANGS:-}" ]] || exec sleep 30
      printf 'read\n' >>"${CLOUD}-beside/${name}.boot-reads"
      reads=$(wc -l <"${CLOUD}-beside/${name}.boot-reads")
      late=$(cat "${CLOUD}-beside/${name}.boot-late" 2>/dev/null) || late=0
      ((reads <= late)) || printf '%s\n' "${boots}" >"${CLOUD}-beside/${name}.boot-said"
    fi
    said=1
    [[ ! -s "${CLOUD}-beside/${name}.boot-said" ]] || said=$(<"${CLOUD}-beside/${name}.boot-said")
    printf '%08d-0000-4000-8000-000000000000\n' "${said}"
    exit 0
  fi
  if [[ -n "${KEY_ONCE_STARTED:-}" && -e "${CLOUD}-beside/${name}.started" ]]; then
    printf '%s\n' "${KEY_ONCE_STARTED}"
    exit 0
  fi
  printf '%s\n' "${HOST_KEY:-AAAAC3NzaC1lZDI1NTE5AAAAIStandInHostKeyStandInHostKeyStandInHostKey1}"
  ;;
*)
  printf 'stand-in gcloud: asked instances %s, which it never is\n' "${verb}" >&2
  exit 2
  ;;
esac
