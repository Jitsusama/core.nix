# shellcheck shell=bash
# A machine gcp-provider makes boots the disk package.nix says, given a
# provider built with a size and a kind that aren't package.nix's own
# defaults, which a-made-machine-is-spot-and-holds-no-account.sh runs
# on: a provider that said 100 GiB of pd-balanced whatever it was built
# with would pass there.
#
# - Each offer says a disk of that size.
# - The create is asked for a boot disk of that size and that kind.
# - An image whose disk is as large as that size is made of, one of a
#   GiB more isn't, and the refusal says the size package.nix says.
# - The create is asked for a data disk of the size and kind
#   package.nix says for it, which aren't the boot disk's.
# - The create passes the startup script package.nix names, which that
#   check's provider, naming none, never passes, and after it each file
#   package.nix names as a key of the machine's metadata, the room's
#   door among them.
# - The 96-core room it offers is made as n2-standard-96, standard, on
#   those disks and with that script, and the 88-core C3 room it offers
#   as c3-standard-88 the same way, nested virtualization on for both.
# - A data disk made of a snapshot is of that size and kind too, and
#   of a larger snapshot's size at that kind: the line rooms are made
#   on, since theirs come of one.
# - A provider whose disks aren't of one kind makes each of its own,
#   a data disk made of a snapshot among them.
# - A provider naming no startup script passes none, whatever script
#   its caller's environment names, and one naming no metadata file
#   passes none, whatever file that environment names.
# - A provider makes no room it doesn't offer, and asks for none,
#   whether it offers no room or another one.
# - A provider whose startup script isn't there, is a folder, or has a
#   comma in its path makes nothing, and asks for no machine; nor does
#   one whose room's door isn't there.
#
# Asked through the stand-in gcloud, as that check asks.
#
#   bash a-made-machine-boots-the-disk-package-nix-says.sh PROVIDER GIB KIND \
#     DATA_GIB DATA_KIND ROOM_BAR PROVIDER_OF_NO_BAR \
#     PROVIDER_OF_TWO_KINDS ITS_KIND ITS_DATA_KIND \
#     PROVIDER_OF_A_FOLDER_BAR PROVIDER_OF_A_COMMA_BAR \
#     ROOM_DOOR PROVIDER_OF_NO_DOOR
set -euo pipefail

provider=$1
gib=$2
kind=$3
data_gib=$4
data_kind=$5
room_bar=$6
no_bar=$7
two_kinds=$8
its_kind=$9
its_data_kind=${10}
folder_bar=${11}
comma_bar=${12}
room_door=${13}
no_door=${14}
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
# The log of the image's make, as whatever publishes it keeps it, of the image the
# stand-in cloud describes.
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-made-machine-boots-the-disk-package-nix-says: %s\n--- gcloud was asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  exit 1
}

offered=$("${provider}" offers)
jq -se --argjson gib "${gib}" 'length > 0 and all(.[]; .facts.disk == $gib * 1073741824)' \
  <<<"${offered}" >/dev/null || fail "its offers don't say a disk of ${gib} GiB: ${offered}"

# An image as large as the boot disk fits it.
IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-One "${provider}" make c3-standard-4-spot --lasting 600 >/dev/null ||
  fail "it refused an image whose disk is the ${gib} GiB package.nix says for a boot disk"
created=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
for word in "--boot-disk-size=${gib}GB" "--boot-disk-type=${kind}"; do
  grep -qF "	${word}	" <<<"${created}	" || fail "it made the machine without ${word}"
done

# Whether the create in $1 asks for the data disk and the startup
# script package.nix says, saying what's missing of the machine $2.
holds_data_and_bar() {
  local asked=$1 what=$2 disk files
  disk=$(tr '\t' '\n' <<<"${asked}" | grep '^--create-disk=' || true)
  [[ "${disk}" = "--create-disk=name="*"-data,device-name=data,size=${data_gib}GB,type=${data_kind},auto-delete=yes" ]] ||
    fail "it made ${what} without a data disk of ${data_gib} GiB of ${data_kind}: ${disk}"
  files=$(tr '\t' '\n' <<<"${asked}" | grep '^--metadata-from-file=' || true)
  [[ "${files}" = "--metadata-from-file=mycelium-link-key="*",mycelium-run-key="*",startup-script=${room_bar},room-door=${room_door}" ]] ||
    fail "it made ${what} without the startup script ${room_bar} and the room's door ${room_door}: ${files}"
}
holds_data_and_bar "${created}" "the machine"

# The 96-core room is offered as it is, and made of its own machine
# type on the same disks and script.
jq -se 'map(select(.shape == "n2-standard-96-room"))
  | length == 1 and all(.[]; .facts.cores == 96 and .facts.memory == 384 * 1073741824
      and .lasts == 2592000)' <<<"${offered}" >/dev/null ||
  fail "it didn't offer the 96-core room as 96 cores and 384 GiB kept for thirty days: ${offered}"
IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Room "${provider}" make n2-standard-96-room --lasting 600 >/dev/null ||
  fail "it refused the 96-core room it offers"
created=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
for word in --machine-type=n2-standard-96 --provisioning-model=STANDARD \
  "--boot-disk-size=${gib}GB" "--boot-disk-type=${kind}"; do
  grep -qF "	${word}	" <<<"${created}	" || fail "it made the 96-core room without ${word}"
done
holds_data_and_bar "${created}" "the 96-core room"

# The 88-core C3 room is a room as the 96-core one is: offered as it
# is and made of its own machine type, standard, nested virtualization
# on, on the same disks and script.
jq -se 'map(select(.shape == "c3-standard-88-room"))
  | length == 1 and all(.[]; .facts.cores == 88 and .facts.memory == 352 * 1073741824
      and .lasts == 2592000)' <<<"${offered}" >/dev/null ||
  fail "it didn't offer the 88-core room as 88 cores and 352 GiB kept for thirty days: ${offered}"
IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Room-C3 "${provider}" make c3-standard-88-room --lasting 600 >/dev/null ||
  fail "it refused the 88-core room it offers"
created=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
for word in --machine-type=c3-standard-88 --provisioning-model=STANDARD \
  --enable-nested-virtualization "--boot-disk-size=${gib}GB" "--boot-disk-type=${kind}"; do
  grep -qF "	${word}	" <<<"${created}	" || fail "it made the 88-core room without ${word}"
done
holds_data_and_bar "${created}" "the 88-core room"

# A data disk made of a snapshot keeps the size and kind package.nix
# says, and one of a snapshot whose disk is larger takes that size at
# the same kind. $1 is the create asked for and $2 the size it's to be.
data_of_snapshot() {
  local asked=$1 size=$2 disk
  disk=$(tr '\t' '\n' <<<"${asked}" | grep '^--create-disk=' || true)
  [[ "${disk}" = "--create-disk=name="*"-data,device-name=data,size=${size}GB,type=${data_kind},auto-delete=yes,source-snapshot=data-standin" ]] ||
    fail "it made a data disk of a snapshot that isn't ${size} GiB of ${data_kind}: ${disk}"
}
printf 'data-standin 7716453201188226150\n' >"${state}/data-snapshot"
IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Snap "${provider}" make c3-standard-4-spot --lasting 600 >/dev/null ||
  fail "it refused a data disk of a snapshot no larger than the ${data_gib} GiB package.nix says"
created=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
data_of_snapshot "${created}" "${data_gib}"
larger=$((data_gib + 50))
IMAGE_GIB=${gib} SNAPSHOT_GIB=${larger} MYCELIUM_ASKER=Disk-Large "${provider}" make c3-standard-4-spot --lasting 600 >/dev/null ||
  fail "it refused a data disk of a snapshot larger than the ${data_gib} GiB package.nix says"
created=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
data_of_snapshot "${created}" "${larger}"
rm "${state}/data-snapshot"

# A provider whose two disks aren't of one kind makes each of its own:
# the provider above builds both of one kind, so a data disk made of
# the boot disk's kind, or the other way round, would pass there. It
# names no startup script and no metadata file, so it passes neither,
# though its caller's environment names both.
GCP_PROVIDER_ROOM_BAR=${room_bar} GCP_PROVIDER_METADATA_FILES=room-door=${room_door} \
  IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Kinds "${two_kinds}" \
  make c3-standard-4-spot --lasting 600 >/dev/null ||
  fail "a provider whose disks are ${its_kind} and ${its_data_kind} refused a make"
created=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
grep -qF "	--boot-disk-type=${its_kind}	" <<<"${created}	" ||
  fail "it made a machine whose boot disk isn't the ${its_kind} package.nix says"
disk=$(tr '\t' '\n' <<<"${created}" | grep '^--create-disk=' || true)
[[ "${disk}" = *",type=${its_data_kind},auto-delete=yes" ]] ||
  fail "it made a machine whose data disk isn't the ${its_data_kind} package.nix says: ${disk}"
[[ "${created}" != *startup-script* ]] ||
  fail "a provider naming no startup script passed the one its caller's environment names"
[[ "${created}" != *room-door* ]] ||
  fail "a provider naming no metadata file passed the one its caller's environment names"
# Its data disk made of a snapshot is of its data disk's kind too,
# not its boot disk's: the line rooms are made on, which the provider
# above, both of whose disks are one kind, can't tell apart.
printf 'data-standin 7716453201188226150\n' >"${state}/data-snapshot"
IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Mixed "${two_kinds}" make c3-standard-4-spot --lasting 600 >/dev/null ||
  fail "a provider whose disks are ${its_kind} and ${its_data_kind} refused a data disk of a snapshot"
created=$(grep "^compute	instances	create	" "${ASKED}" | tail -n 1)
disk=$(tr '\t' '\n' <<<"${created}" | grep '^--create-disk=' || true)
[[ "${disk}" = *",type=${its_data_kind},auto-delete=yes,source-snapshot=data-standin" ]] ||
  fail "it made a data disk of a snapshot that isn't the ${its_data_kind} package.nix says: ${disk}"
rm "${state}/data-snapshot"

# That provider offers no room, so it makes none, and nothing is asked
# for: none of the four its script lists.
for room in n2-standard-96-room c3-standard-22-room c3-standard-88-room c3-standard-176-room; do
  : >"${ASKED}"
  if said=$(IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Unoffered "${two_kinds}" make "${room}" --lasting 600 2>&1); then
    fail "it made ${room}, a room it doesn't offer"
  fi
  [[ "${said}" = *"${room} is a room this provider doesn't offer, so none is made"* ]] ||
    fail "its refusal of ${room}, a room it doesn't offer, didn't say so: ${said}"
  [[ ! -s "${ASKED}" ]] || fail "it asked the cloud for something though it doesn't offer ${room}"
done
# Nor does a provider that offers some rooms make another: the first
# offers the 96-core and 88-core rooms and not the 22-core one, which a
# provider refusing a room only while it offers none would make.
: >"${ASKED}"
if said=$(IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Unoffered "${provider}" make c3-standard-22-room --lasting 600 2>&1); then
  fail "a provider offering the 96-core room made c3-standard-22-room, which it doesn't offer"
fi
[[ "${said}" = *"c3-standard-22-room is a room this provider doesn't offer, so none is made"* ]] ||
  fail "a provider offering another room refused c3-standard-22-room without saying so: ${said}"
[[ ! -s "${ASKED}" ]] ||
  fail "a provider offering another room asked the cloud for something for a room it doesn't offer"
kept=$(find "${XDG_STATE_HOME}" -name 'made-gcp-machine-diskunoffered-*' -print -quit)
[[ -z "${kept}" ]] || fail "it kept a place for a room it doesn't offer"

# Whether the provider $1 refuses a make for the asker $2, whose places
# are named with $3, since its startup script $4: nothing is made,
# nothing is asked for and no place is kept.
refuses_its_bar() {
  local built=$1 asker=$2 named=$3 what=$4 said kept
  : >"${ASKED}"
  if said=$(IMAGE_GIB=${gib} MYCELIUM_ASKER=${asker} "${built}" make c3-standard-4-spot --lasting 600 2>&1); then
    fail "it made a machine though the startup script package.nix names ${what}"
  fi
  [[ "${said}" = *"is no file to read as the startup script package.nix names, so nothing is made"* ]] ||
    fail "its refusal of a startup script that ${what} didn't say so: ${said}"
  [[ ! -s "${ASKED}" ]] || fail "it asked the cloud for something though its startup script ${what}"
  kept=$(find "${XDG_STATE_HOME}" -name "made-gcp-machine-${named}-*" -print -quit)
  [[ -z "${kept}" ]] || fail "it kept a place though its startup script ${what}"
}
# A startup script that isn't there, one that is a folder, and one a
# file whose path holds a comma each make nothing: the comma would end
# the file's name where gcloud reads the next key.
refuses_its_bar "${no_bar}" Disk-Bar diskbar "isn't there"
refuses_its_bar "${folder_bar}" Disk-Folder diskfolder "is a folder"
refuses_its_bar "${comma_bar}" Disk-Comma diskcomma "has a comma in its path"

# A room's door that isn't there makes nothing either, rather than a
# machine whose door is never laid, and nothing is asked for.
: >"${ASKED}"
if said=$(IMAGE_GIB=${gib} MYCELIUM_ASKER=Disk-Door "${no_door}" make c3-standard-4-spot --lasting 600 2>&1); then
  fail "it made a machine though the room's door package.nix names isn't there"
fi
[[ "${said}" = *"/var/empty/no-room-door.sh is no file to read as the metadata room-door package.nix names, so nothing is made"* ]] ||
  fail "its refusal of a room's door that isn't there didn't say so: ${said}"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud for something though its room's door isn't there"
kept=$(find "${XDG_STATE_HOME}" -name 'made-gcp-machine-diskdoor-*' -print -quit)
[[ -z "${kept}" ]] || fail "it kept a place though its room's door isn't there"

# One a GiB larger doesn't, and nothing is asked for.
: >"${ASKED}"
if said=$(IMAGE_GIB=$((gib + 1)) MYCELIUM_ASKER=Disk-Two "${provider}" make c3-standard-4-spot --lasting 600 2>&1); then
  fail "it made a machine of an image whose disk is a GiB larger than its boot disk"
fi
[[ "${said}" = *"disk is $((gib + 1)) GiB, more than the ${gib} package.nix says for a boot disk"* ]] ||
  fail "its refusal of an image a GiB larger than its boot disk didn't say so: ${said}"
! grep -q "^compute	instances	create	" "${ASKED}" ||
  fail "it asked for a machine of an image larger than its boot disk"
