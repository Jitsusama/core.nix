# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# A boot disk swapped onto a stopped place gcp-provider made is booted
# only once the place's asker adopts it by its numeric id, asked through
# stand-in-gcloud.sh as a-made-machine-is-spot-and-holds-no-account.sh
# asks it.
#
# - A start of a place whose VM boots a disk no record names is refused,
#   as one whose disk was swapped always was.
# - `adopt-boot PLACE ID` is refused an asker other than the place's own
#   or the person, an id that isn't digits, and a VM not the instance
#   made here or not stopped, or one booting a regional disk, or a disk
#   not named for the place or named as a read's copy. It is refused a disk whose id isn't the one
#   asked, though its labels are right; one attached to another VM too,
#   in another zone, or detached since it was attached; one made from an
#   image gcp-image's make never logged, or not labelled a swap's for
#   the room; and one kept for another place. Each refusal is written
#   down in `stops` and records nothing.
# - An adopt keeps the disk's name, id and attach time, with the name and
#   id it stands in for, and writes one line naming both. Asked again of
#   the same disk it writes nothing.
# - A place that boots the disk it adopted starts; once that disk is
#   attached again, or detached and attached again, after the adopt, the
#   start is refused, as it is while a regional disk of its name boots.
# - The way back, the disk make made attached again, is adopted by the
#   same ask, naming the id make kept, and its record keeps the swap's
#   disk as what it stands in for.
# - A place released while it boots an adopted disk is started no more.
# - A release deletes every boot disk the place adopted, however many
#   swaps stood between, which the VM's delete leaves, once the cloud
#   says each has the id kept and no VM uses it; one with another id
#   is refused, written down, and keeps the place for the next try.
#
#   bash a-swapped-boot-disk-is-adopted-by-its-id.sh PROVIDER
set -euo pipefail

provider=$1
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
mkdir -p "${HOME}" "${CLOUD}" "${CLOUD}-beside/disks"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
places=${state}/places
stops=${state}/stops
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"
touch "${stops}"

fail() {
  printf 'a-swapped-boot-disk-is-adopted-by-its-id: %s\n--- stops holds:\n' "$1" >&2
  cat "${stops}" >&2
  exit 1
}

# Whether stops holds one line more than its first $1, saying $2.
wrote() {
  [[ "$(tail -n +"$(($1 + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "$2"$ ]]
}

# The place made and stopped for the asker $1, each in a later second
# than the last, since a place's name is its asker's and the second.
place_for() {
  local made at
  at=$(date +%s)
  until (($(date +%s) > at)); do
    sleep 0.05
  done
  made=$(MYCELIUM_ASKER=$1 "${provider}" make c3-standard-4-spot --lasting 600)
  made=$(jq -r .place <<<"${made}")
  MYCELIUM_ASKER=$1 "${provider}" stop "${made}"
  printf '%s\n' "${made}"
}

# Plants the disk $1 of the id $2 as the cloud would say it, attached
# to the VMs $3 (a JSON list of names), from the image $4, labelled for
# the room $5, attached at $6 and detached at $7, and has the VM $8
# boot it when that's given.
plant() {
  jq -n --arg id "$2" --argjson users "$3" --arg image "$4" --arg room "$5" \
    --arg attached "$6" --arg detached "$7" \
    '{id: $id, zone: "projects/p/zones/us-central1-a", sourceImageId: $image,
      users: ($users | map("projects/p/zones/us-central1-a/instances/\(.)")),
      labels: {purpose: "boot-swap", room: $room, "made-by": "9r6ra6"},
      lastAttachTimestamp: $attached}
    + (if $detached == "" then {} else {lastDetachTimestamp: $detached} end)' \
    >"${CLOUD}-beside/disks/$1"
  [[ -z "${8:-}" ]] || printf '%s\n' "$1" >"${CLOUD}-beside/$8.boot"
}

image=4485624313914713517
place=$(place_for Owner-1) || fail "it made and stopped no place"
other=$(place_for Owner-1) || fail "it made and stopped no second place"
room=${place##*-}
made_id=$(<"${places}/${place}/disk")
attached=2026-12-08T08:33:55.493-08:00
detached=2026-12-08T08:33:16.497-08:00
new=${place}-b1
plant "${new}" 5550001 "[\"${place}\"]" "${image}" "${room}" "${attached}" "${detached}" "${place}"
export DETACHED_AT=2026-12-08T08:33:41.776-08:00

# A swap no record names is refused a start.
lines=$(wc -l <"${stops}")
if MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place}, which boots a disk no record names"
fi
wrote "${lines}" "${place} Owner-1 start refused, not the VM made here" ||
  fail "its refusal to start a swapped place wasn't written down once"

# Each refusal records nothing and is written down once.
refused() {
  local asker=$1 id=$2 why=$3
  lines=$(wc -l <"${stops}")
  if MYCELIUM_ASKER=${asker} "${provider}" adopt-boot "${place}" "${id}" 2>/dev/null; then
    fail "it adopted ${id} for ${asker}, which it refuses: ${why}"
  fi
  [[ ! -e "${places}/${place}/boot" ]] || fail "it recorded a disk it refused: ${why}"
  wrote "${lines}" "${place} ${asker} adopt of disk ${id} refused, ${why}" ||
    fail "its refusal (${why}) wasn't written down once in stops"
}
refused Owner-2 5550001 "it was made for another asker"
refused Owner-1 5550002 "${new} is not the disk 5550002 attached to it alone, in its zone"
# An id not said in digits is refused before anything is asked.
for odd in '' 0 abc 5550001x '5550001 5550002'; do
  if MYCELIUM_ASKER=Owner-1 "${provider}" adopt-boot "${place}" "${odd}" 2>/dev/null; then
    fail "it adopted a disk said as '${odd}'"
  fi
done
VM_STATUS=RUNNING refused Owner-1 5550001 "it is not stopped"
INSTANCE_ID=1 refused Owner-1 5550001 "it is not the instance made here"
BOOT_DEVICE=data refused Owner-1 5550001 "it boots no disk of ours as persistent-disk-0"
BOOT_REGIONAL=1 refused Owner-1 5550001 "it boots no disk of ours as persistent-disk-0"
plant "${place}-b-1" 5550001 "[\"${place}\"]" "${image}" "${room}" "${attached}" "${detached}" "${place}"
refused Owner-1 5550001 "it boots no disk of ours as persistent-disk-0"
rm -f "${CLOUD}-beside/disks/${place}-b-1"
# Nor one ending -read, the name a read keeps for its copies.
plant "${place}-read" 5550001 "[\"${place}\"]" "${image}" "${room}" "${attached}" "${detached}" "${place}"
refused Owner-1 5550001 "it boots no disk of ours as persistent-disk-0"
rm -f "${CLOUD}-beside/disks/${place}-read"
plant "${new}" 5550001 "[\"${place}\"]" "${image}" "${room}" "${attached}" "${detached}" "${place}"
plant "${new}" 5550001 "[\"${place}\", \"${other}\"]" "${image}" "${room}" "${attached}" "${detached}"
refused Owner-1 5550001 "${new} is not the disk 5550001 attached to it alone, in its zone"
plant "${new}" 5550001 "[\"${place}\"]" "${image}" "${room}" "${attached}" 2026-12-08T08:34:00.000-08:00
refused Owner-1 5550001 "${new} was detached since it was attached"
plant "${new}" 5550001 "[\"${place}\"]" 999 "${room}" "${attached}" "${detached}"
refused Owner-1 5550001 "${new} is made from no image gcp-image's make logged"
plant "${new}" 5550001 "[\"${place}\"]" "${image}" 1 "${attached}" "${detached}"
refused Owner-1 5550001 "${new} isn't labelled a swap's for this room"
plant "${new}" "$(<"${places}/${other}/disk")" "[\"${place}\"]" "${image}" "${room}" "${attached}" "${detached}"
refused Owner-1 "$(<"${places}/${other}/disk")" "the disk is kept for ${other}"

# The disk asked is adopted, written down once, and starts.
plant "${new}" 5550001 "[\"${place}\"]" "${image}" "${room}" "${attached}" "${detached}"
lines=$(wc -l <"${stops}")
said=$(MYCELIUM_ASKER=Owner-1 "${provider}" adopt-boot "${place}" 5550001) ||
  fail "it refused the disk asked, attached to the place alone"
[[ "${said}" = "${place} adopts ${new} 5550001, was ${place} ${made_id}" ]] ||
  fail "its adopt said '${said}'"
wrote "${lines}" "${place} Owner-1 adopted boot ${new} 5550001, was ${place} ${made_id}" ||
  fail "its adopt wasn't written down once in stops"
[[ "$(<"${places}/${place}/boot")" = "${new}
5550001
${attached}
${place}
${made_id}" ]] || fail "its record holds $(tr '\n' ' ' <"${places}/${place}/boot")"
lines=$(wc -l <"${stops}")
said=$(MYCELIUM_ASKER=Owner-1 "${provider}" adopt-boot "${place}" 5550001) ||
  fail "it refused the disk it adopted already"
[[ "${said}" = "${place} adopts ${new} already" && "$(wc -l <"${stops}")" = "${lines}" ]] ||
  fail "a second adopt of the same disk wrote something, or said '${said}'"
if BOOT_REGIONAL=1 MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place}, which boots a regional disk of its adopted disk's name"
fi
MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" >/dev/null ||
  fail "it refused to start ${place}, which boots the disk it adopted"
MYCELIUM_ASKER=Owner-1 "${provider}" stop "${place}" || fail "it didn't stop ${place} again"

# Attached again after the adopt, the disk is refused a start.
plant "${new}" 5550001 "[\"${place}\"]" "${image}" "${room}" 2026-12-08T09:00:00.000-08:00 "${detached}"
if MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place}, whose adopted disk was attached again since"
fi
# So is one detached after the attach the record keeps.
plant "${new}" 5550001 "[\"${place}\"]" "${image}" "${room}" "${attached}" 2026-12-08T09:00:00.000-08:00
if MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place}, whose adopted disk was detached since"
fi

# The way back: the disk make made, attached again, adopted by its id.
rm -f "${CLOUD}-beside/${place}.boot" "${CLOUD}-beside/disks/${new}"
plant "${new}" 5550001 '[]' "${image}" "${room}" "${attached}" 2026-12-08T09:10:00.000-08:00
export ATTACHED_AT=2026-12-08T09:11:00.000-08:00 DETACHED_AT=2026-12-08T09:09:00.000-08:00
if MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place} on its own disk again, which its record doesn't name"
fi
lines=$(wc -l <"${stops}")
said=$(MYCELIUM_ASKER=Owner-1 "${provider}" adopt-boot "${place}" "${made_id}") ||
  fail "it refused the disk make made, attached again"
wrote "${lines}" "${place} Owner-1 adopted boot ${place} ${made_id}, was ${new} 5550001" ||
  fail "its adopt of the way back wasn't written down once in stops"
MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" >/dev/null ||
  fail "it refused to start ${place} on the disk make made, adopted back"
MYCELIUM_ASKER=Owner-1 "${provider}" stop "${place}" || fail "it didn't stop ${place} again"

# Released, a place booting an adopted disk starts no more.
MYCELIUM_ASKER=Owner-1 "${provider}" release "${place}" >/dev/null 2>&1 ||
  fail "it didn't release ${place}"
if MYCELIUM_ASKER=Owner-1 "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place} after its release"
fi

# Released, a place's adopted disk, left by its VM's delete, goes too,
# but only by the id its record keeps.
unset ATTACHED_AT DETACHED_AT
swapped=${other}-b1
plant "${swapped}" 5550003 "[\"${other}\"]" "${image}" "${other##*-}" "${attached}" "" "${other}"
MYCELIUM_ASKER=Owner-1 "${provider}" adopt-boot "${other}" 5550003 >/dev/null ||
  fail "it refused ${other}'s swapped disk"
# Two swaps more, so the record no longer names the first.
plant "${swapped}" 5550003 '[]' "${image}" "${other##*-}" "${attached}" ""
plant "${other}-b2" 5550005 "[\"${other}\"]" "${image}" "${other##*-}" "${attached}" "" "${other}"
MYCELIUM_ASKER=Owner-1 "${provider}" adopt-boot "${other}" 5550005 >/dev/null ||
  fail "it refused ${other}'s second swapped disk"
plant "${other}-b2" 5550005 '[]' "${image}" "${other##*-}" "${attached}" ""
plant "${other}-b3" 5550006 "[\"${other}\"]" "${image}" "${other##*-}" "${attached}" "" "${other}"
MYCELIUM_ASKER=Owner-1 "${provider}" adopt-boot "${other}" 5550006 >/dev/null ||
  fail "it refused ${other}'s third swapped disk"
plant "${swapped}" 5550004 "[\"${other}\"]" "${image}" "${other##*-}" "${attached}" ""
if MYCELIUM_ASKER=Owner-1 "${provider}" release "${other}" >/dev/null 2>&1; then
  fail "it released ${other} though its adopted disk's name holds another id"
fi
[[ -f "${CLOUD}-beside/disks/${swapped}" && -f "${places}/${other}/boot" ]] ||
  fail "it deleted a disk of another id, or forgot the record of the one it adopted"
grep -qF "${other} release refused boot disk ${swapped}, not the 5550003 kept here or still used" "${stops}" ||
  fail "its refusal of a disk of another id wasn't written down"
plant "${swapped}" 5550003 '[]' "${image}" "${other##*-}" "${attached}" ""
MYCELIUM_ASKER=Owner-1 "${provider}" release "${other}" >/dev/null 2>&1 ||
  fail "it didn't release ${other} once its adopted disk was the one kept"
for gone in "${swapped}" "${other}-b2" "${other}-b3"; do
  [[ ! -e "${CLOUD}-beside/disks/${gone}" ]] ||
    fail "its release left ${other}'s adopted disk ${gone}"
done
[[ ! -e "${places}/${other}" ]] || fail "its release left ${other}'s place"
for gone in "${swapped} 5550003" "${other}-b2 5550005" "${other}-b3 5550006"; do
  grep -qF "${other} release deleted boot disk ${gone}" "${stops}" ||
    fail "its delete of ${other}'s adopted disk ${gone% *} wasn't written down"
done

rm -rf "${work}"
