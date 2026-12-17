# shellcheck shell=bash # package.nix reads it into provider.sh, before its dispatch.
# gcp-provider's keep, asked as mycelium's node asks it once the person
# keeps a machine where it stands (KP0L6A's contract, 1371701c):
#
#   gcp-provider keep PLACE --lasting 0     (MYCELIUM_ASKER=person)
#
# A machine made here is a spot VM that Compute Engine deletes at its
# end. A machine the person keeps is his for good, as his own are
# (Joel, 25 November): it keeps its name, its disks and its keys, and
# becomes a standard VM with no end, labelled as his, that only its
# release deletes. Compute Engine changes a VM's provisioning only while
# it's stopped, so keep stops it, sets its scheduling and its end in the
# metadata, and starts it again: the session it holds is stopped too,
# which the node guards against. Its node takes the later end at that
# boot (node-said.sh), and its host key, on the boot disk, is checked as
# the one kept here at the first link. A start refused for want of stock
# leaves the VM stopped and fails; keep asked again goes on from where it
# stands. It answers one line of JSON, the place, the machine, its end
# and shape, and its cost an hour, now at the standard price.

# What provider.sh, which holds this, sets above it, each asked for
# here, so shellcheck takes any other name left unset for a mistake.
: "${project:?provider.sh sets it}" "${shapes[0]:?provider.sh sets it}" \
  "${kept_said:?provider.sh sets it}" "${kept_until:?provider.sh sets it}"

# Each machine type's hourly cost in USD at the standard (on-demand) list
# price in us-central1, rounded up, with the 0.05 of its two disks, as
# provider.sh's shapes are: c3-standard-4 was 0.2016 on 25 November.
kept_hourly() {
  case $1 in
  c3-standard-4) printf '0.26\n' ;;
  c3-standard-8) printf '0.46\n' ;;
  c3-standard-22) printf '1.16\n' ;;
  *) return 1 ;;
  esac
}

# The shape here of the machine type $1, the last of its shapes (the
# standard one, where it has one), never an agents' room's, or nothing.
shape_of() {
  local line shape type rest found=
  for line in "${shapes[@]}"; do
    read -r shape type rest <<<"${line}"
    ! is_room "${shape}" || continue
    [[ "${type}" != "$1" ]] || found=${shape}
  done
  [[ -z "${found}" ]] || printf '%s\n' "${found}"
}

# A keep refused for who asks or what's asked of it, which asking again
# won't change: exit 2, as the node reads it.
refuse() {
  printf 'gcp-provider: %s\n' "$*" >&2
  exit 2
}

keep_place() {
  local name=${1:-} dir kept zone answer status model type shape hourly pinned key now mark reading begun lock
  [[ "${2:-}" = --lasting && "${3:-}" = 0 ]] || refuse "keep takes PLACE --lasting 0: a kept machine lasts until its release"
  [[ "${MYCELIUM_ASKER:-}" = person ]] || refuse "only the person keeps a machine"
  dir=$(made "${name}")
  kept=$(cat "${dir}/asker" 2>/dev/null) || kept=
  [[ "${kept}" = person ]] ||
    refuse "${name} was made for ${kept:-no asker}, not the person, so it isn't his to keep"
  zone=$(<"${dir}/zone")
  # Its host key is kept before it's stopped, if no link read it yet, so
  # the key it boots with again is checked against the one made.
  host_key "${name}" "${dir}"
  pinned=$(cut -d ' ' -f 2- "${dir}/known_hosts")
  same_vm "${name}" "${dir}" "${zone}"
  answer=$(gcloud compute instances describe "${name}" --project="${project}" --zone="${zone}" \
    --format='value(status,scheduling.provisioningModel,machineType.basename())') ||
    fail "${name} couldn't be described, so it's left as it stands"
  read -r status model type <<<"${answer}" || true
  hourly=$(kept_hourly "${type}") || fail "${name} is a ${type:-machine of no type}, which has no standard price here"
  shape=$(shape_of "${type}")
  [[ -n "${shape}" ]] || fail "${name} is a ${type}, which is no shape offered here"
  # Read and counted as start reads and counts (start_place): a copy of
  # another place's boot disk still attached could be taken for this
  # one's root at the restart, and a stopped VM started again bills, so
  # it's started only while room is left under the most. The place is
  # marked `starting` across the stop and the start, so a make asked
  # meanwhile counts it, and a read asked meanwhile sees the mark and
  # leaves. A keep cut off or failed leaves the mark, which counts the
  # place until a stop, a start or a release, as a start's does.
  reading=("${dir}"/reads/*)
  [[ ! -e "${reading[0]}" ]] ||
    fail "${name} still reads another place's disks, whose copies a boot could take for its own: unread them first"
  now=$(date +%s)
  hold_places "${now}"
  if [[ "${status}" = TERMINATED ]] && ! (room_is_left "${now}" "${name}"); then
    exit 1
  fi
  exec {mark}>>"${dir}/starting"
  flock -n "${mark}" || fail "${name} is being started already"
  # A read asked since the check above wrote its note before it looked
  # for the mark, so either it saw the mark and left, or its note is here.
  begun=("${dir}"/reads/*)
  if [[ -e "${begun[0]}" ]]; then
    rm -f "${dir}/starting"
    fail "${name} began to read another place's disks, whose copies a boot could take for its own: unread them first"
  fi
  exec {lock}>&-
  # Marked kept before the stop, which ends its sessions, so the release
  # the node asks once none runs is refused (release), and counted from
  # then among the places that bill until their release.
  : >"${dir}/kept"
  if [[ "${model}" != STANDARD ]]; then
    if [[ "${status}" != TERMINATED ]]; then
      gcloud compute instances stop "${name}" --project="${project}" --zone="${zone}" \
        --discard-local-ssd=true --quiet --format=none || fail "${name} wasn't stopped, so it's left as it stands"
    fi
    # A spot VM is also marked preemptible, and Compute Engine refuses STANDARD while it
    # is, so that mark is cleared in the same call.
    gcloud compute instances set-scheduling "${name}" --project="${project}" --zone="${zone}" \
      --provisioning-model=STANDARD --no-preemptible --clear-max-run-duration --clear-instance-termination-action \
      --maintenance-policy=MIGRATE --restart-on-failure --quiet --format=none ||
      fail "${name}'s scheduling wasn't changed; it's stopped, and keep asked again goes on"
  fi
  # Its own room-keep attribute says yes with the end, over any no its
  # maker set there: a machine whose image reads that word over root's
  # mark would otherwise find the person's keep laid under it, and
  # declare a machine he keeps one to empty.
  gcloud compute instances add-metadata "${name}" --project="${project}" --zone="${zone}" \
    "--metadata=mycelium-leaves-at=${kept_said},room-keep=yes" --quiet --format=none ||
    fail "${name}'s end wasn't put off; keep asked again goes on"
  gcloud compute instances add-labels "${name}" --project="${project}" --zone="${zone}" \
    --labels=mycelium-machine=joel --quiet --format=none ||
    fail "${name} wasn't labelled as the person's; keep asked again goes on"
  if [[ "${status}" != RUNNING || "${model}" != STANDARD ]]; then
    answer=$(gcloud compute instances start "${name}" --project="${project}" --zone="${zone}" \
      --quiet --format=none 2>&1) || {
      out_of_stock "${answer}" &&
        fail "${name} is stopped: its zone has no standard ${type} to start it on; keep asked again goes on"
      fail "${name} is stopped, and its start was refused: ${answer//$'\n'/ }"
    }
  fi
  # Kept before the mark goes, as a start keeps it, so a count reading a
  # list asked before this second counts the place.
  date +%s >"${dir}/started"
  rm -f "${dir}/starting"
  # The key it booted with is the one kept, of the same instance and disk.
  for _ in $(seq 60); do
    key=$(gcloud compute instances get-guest-attributes "${name}" --project="${project}" \
      --zone="${zone}" --query-path=hostkeys/ssh-ed25519 --format='value(value)' 2>/dev/null || true)
    [[ -z "${key}" ]] || break
    sleep 5
  done
  [[ -n "${key}" ]] || fail "${name} never said its host key once started again"
  case ${key} in ssh-ed25519\ *) ;; *) key="ssh-ed25519 ${key}" ;; esac
  [[ "${key}" = "${pinned}" ]] || fail "${name} came back with another host key than the one kept; link it nowhere"
  same_vm "${name}" "${dir}" "${zone}"
  jq -nc --arg place "${name}" --arg until "${kept_until}" --arg shape "${shape}" \
    --arg hourly "${hourly}" \
    '{place: $place, machine: $place, until: $until, shape: $shape,
      costs: {currency: "USD", hourly: $hourly}}'
}
