# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-make-reads-the-cloud-by-its-api: a gcp-provider built
# with a program that says the agents' account's token reads what a
# make asks of the cloud around its create by Compute Engine's API,
# through stand-in-curl.sh and stand-in-api-token.sh, and asks gcloud
# for the create alone; stand-in-gcloud.sh is the cloud behind both.
#
# - A make asks for one token and reads the image it boots by one GET
#   before its create, and the boot disk it made by one after: gcloud
#   is asked for the create and nothing else. With a data snapshot
#   kept, the snapshot rides the image's curl and the data disk the
#   boot disk's. How long the make took to ask its create, and to end,
#   is written in `stops`.
# - Where the places alone reach the most, the list the make counts by
#   rides the same curl, asked of each zone a place short of its end
#   keeps, with make's lock not held, and is kept for a start's count;
#   the line of its create says `list fresh`. A kept list is read by
#   no make. A make at the most is refused by that list, and one with a
#   VM the list says is stopped is made.
# - Each guard holds on what the API said: an image or a snapshot of
#   another id than the one logged or kept, or an image larger than
#   the boot disk, makes nothing and asks for no create; a boot disk
#   of another image, or a data disk of another snapshot, deletes the
#   VM made.
# - Where no token is said the whole make goes by gcloud as it stood,
#   and a line in `stops` says why. Where the API doesn't answer for
#   the image or the snapshot, that one is gcloud's, the other the
#   API's still; a list it gives in part, with no place here in it or
#   not at all is gcloud's; and a disk it doesn't answer for after the
#   create is gcloud's: a line says each.
# - A provider built with no token program asks no token and no API,
#   and writes nothing of its make in `stops`.
# - The token is written nowhere under the folders the provider and
#   the stand-ins write in.
#
#   bash a-make-reads-the-cloud-by-its-api.sh PROVIDER PLAIN-PROVIDER
set -euo pipefail

provider=$1
plain=$2
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
# Every temporary file of the provider's and the stand-ins' goes under
# the one folder, so the end can say the token was written in none.
export TMPDIR=${work}/tmp
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
stops=${state}/stops
places=${state}/places
mkdir -p "${HOME}" "${CLOUD}" "${CLOUD}-beside/disks" "${TMPDIR}" "${state}"
touch "${ASKED}" "${ASKED}.cloud" "${ASKED}.calls" "${stops}"
image=made-gcp-machine-node-standin
printf '{"image":"%s","id":"4485624313914713517"}\n' "${image}" >"${state}/images.jsonl"

fail() {
  printf 'a-make-reads-the-cloud-by-its-api: %s\n--- stops holds:\n' "$1" >&2
  cat "${stops}" >&2
  printf -- '--- the token program, curl and gcloud were asked:\n' >&2
  cat "${ASKED}" >&2
  exit 1
}

# Forgets what was asked, and counts the lines `stops` holds.
lines=0
afresh() {
  : >"${ASKED}"
  : >"${ASKED}.cloud"
  : >"${ASKED}.calls"
  lines=$(wc -l <"${stops}")
}

# What `stops` holds past the lines counted, its times left off and
# each count of seconds said as N.
wrote() {
  tail -n +"$((lines + 1))" "${stops}" |
    sed -E -e 's/^[0-9-]+T[0-9:]+Z //' -e 's/ [0-9]+\.[0-9]{3} s / N s /'
}

# The lines of $ASKED that are a call of the token program's, curl's
# or gcloud's, as its kind and, of gcloud's, what it was asked to do.
kinds() {
  grep -E '^(token|curl|compute)	' "${ASKED}" | cut -f 1-3 | sed -E -e 's/^(token|curl)	([^	]*)	.*/\1 \2/' -e 's/	/ /g'
}

# Waits until the clock is past the second the last make here ended
# in, kept in a file since a make is asked in a shell of its own: a
# place is named for its asker and the second it was asked in, and a
# second make in one is refused as being made already.
last_make=${work}/last-make
printf '0\n' >"${last_make}"
later() {
  while (($(date +%s) <= $(<"${last_make}"))); do
    sleep 0.05 # polled, until the second the last make ended in is over
  done
}

# Makes a place for the owner, the words before the provider its
# environment, and says its name; fails where none is made.
owner=Owner-1
shape=c3-standard-4-spot
made() {
  local said ended=0
  later
  said=$(env "$@" MYCELIUM_ASKER="${owner}" "${provider}" make "${shape}" --lasting 600) || ended=$?
  date +%s >"${last_make}"
  [[ "${ended}" = 0 ]] || return 1
  jq -r .place <<<"${said}"
}

# Whether a make with the environment after $1 is refused, saying $1
# on its error output, with no create asked for and no place left.
refused() {
  local why=$1 said before after
  shift
  afresh
  later
  before=$(find "${places}" -mindepth 1 -maxdepth 1 -name 'made-gcp-machine-*' | sort)
  if said=$(env "$@" MYCELIUM_ASKER="${owner}" "${provider}" make "${shape}" --lasting 600 2>&1); then
    fail "it made a place, which it refuses: ${why}"
  fi
  date +%s >"${last_make}"
  [[ "${said}" = *"${why}"* ]] || fail "a make it refuses said ${said}, not: ${why}"
  ! grep -q '^compute	instances	create	' "${ASKED}" || fail "it asked for a create though it refuses: ${why}"
  after=$(find "${places}" -mindepth 1 -maxdepth 1 -name 'made-gcp-machine-*' | sort)
  [[ "${before}" = "${after}" ]] || fail "a make it refuses left a place: ${why}"
}

api=https://compute.googleapis.com/compute/v1/projects/made-up-project
account=maker@made-up-project.iam.gserviceaccount.com
token_asked="token	auth	print-access-token	--impersonate-service-account=${account}"
image_read="curl	GET	${api}/global/images/${image}?prettyPrint=false&fields=id,diskSizeGb"
snapshot_read="curl	GET	${api}/global/snapshots/data-standin?prettyPrint=false&fields=id,diskSizeGb"

# A make by the API's reads: one token, the image, gcloud's create and
# the boot disk made, and nothing else.
afresh
place=$(made) || fail "it made no place"
zone=$(<"${places}/${place}/zone")
at=${api}/zones/${zone}
[[ "$(kinds)" = "token auth
curl GET
compute instances create
curl GET" ]] || fail "its make asked for more, or less, than a token, the image, the create and the boot disk: $(kinds | tr '\n' ',')"
[[ "$(sed -n 1,2p "${ASKED}")" = "${token_asked}
${image_read}" ]] || fail "its make didn't open with one token and the image's read"
[[ "$(tail -n 1 "${ASKED}")" = "curl	GET	${at}/disks/${place}?prettyPrint=false&fields=sourceImageId,id" ]] ||
  fail "its make didn't end on the read of the boot disk it made"
[[ "$(wrote)" = "${place} ${owner} make asked its create in ${zone} N s after it was asked
${place} ${owner} made in ${zone} N s after it was asked" ]] || fail "its make wrote: $(wrote)"
[[ "$(<"${places}/${place}/id")" =~ ^[0-9]+$ && "$(<"${places}/${place}/disk")" =~ ^[0-9]+$ ]] ||
  fail "its make kept no id of the VM and of its boot disk"
[[ "$(<"${places}/${place}/image")" = "${image} 4485624313914713517" ]] ||
  fail "its make kept $(<"${places}/${place}/image") for its image"

# With a data snapshot kept, it rides the image's curl, and the data
# disk the boot disk's.
printf 'data-standin 7716453201188226150\n' >"${state}/data-snapshot"
afresh
filled=$(made) || fail "it made no place with a data snapshot kept"
[[ "$(kinds)" = "token auth
curl GET
curl GET
compute instances create
curl GET
curl GET" ]] || fail "its make with a data snapshot asked: $(kinds | tr '\n' ',')"
[[ "$(sed -n 2,3p "${ASKED}")" = "${image_read}
${snapshot_read}" ]] || fail "its make with a data snapshot didn't read the image and the snapshot"
[[ "$(tail -n 2 "${ASKED}")" = "curl	GET	${at}/disks/${filled}?prettyPrint=false&fields=sourceImageId,id
curl	GET	${at}/disks/${filled}-data?prettyPrint=false&fields=sourceSnapshotId" ]] ||
  fail "its make with a data snapshot didn't read the two disks it made"
[[ "$(tr '\n' ' ' <"${ASKED}.calls")" = "2 2 " ]] ||
  fail "its make with a data snapshot asked its reads in more than one curl before the create and one after: $(tr '\n' ' ' <"${ASKED}.calls")"
grep -q "	--create-disk=name=${filled}-data,device-name=data,size=200GB,type=pd-balanced,auto-delete=yes,source-snapshot=data-standin	" "${ASKED}" ||
  fail "its make by the API's reads made no data disk of the snapshot named"

# Each guard holds on what the API said, before the create and after.
refused "is image 999 by the cloud's API, not the 4485624313914713517" IMAGE_ID=999
! grep -q '^compute	' "${ASKED}" || fail "it asked gcloud of an image the API said is another"
refused "disk is 101 GiB, more than the 100" IMAGE_GIB=101
refused "data-standin is snapshot 999 by the cloud's API, not the 7716453201188226150 kept" SNAPSHOT_ID=999
! grep -q '^compute	' "${ASKED}" || fail "it asked gcloud of a snapshot the API said is another"
# A boot disk of another image, and a data disk of another snapshot,
# are found by the API's read and the VM deleted.
undone() {
  local why=$1 said
  shift
  afresh
  later
  if said=$(env "$@" MYCELIUM_ASKER="${owner}" "${provider}" make "${shape}" --lasting 600 2>&1); then
    fail "it kept a place whose VM it deletes: ${why}"
  fi
  date +%s >"${last_make}"
  [[ "${said}" = *"${why}"* ]] || fail "a make it undoes said ${said}, not: ${why}"
  grep -q '^compute	instances	delete	' "${ASKED}" || fail "it deleted no VM: ${why}"
  ! grep -q '^compute	disks	describe	' "${ASKED}" || fail "it asked gcloud of a disk the API answered for: ${why}"
}
undone "booted image 999, not 4485624313914713517" BOOTED_ID=999
undone "data disk is of snapshot 999, not the 7716453201188226150 kept" FILLED_ID=999
rm -f "${state}/data-snapshot"

# Where the places alone reach the most, the list the make counts by
# rides the image's curl, with make's lock not held, and is kept. 42
# places beside the two made: the most, so a make is refused.
full() {
  local n
  for n in $(seq "$1"); do
    mkdir -p "${places}/made-gcp-machine-full-${n}"
    printf '%s\n' "${2:-${zone}}" >"${places}/made-gcp-machine-full-${n}/zone"
    printf '%s\n' "$(($(date +%s) + 600))" >"${places}/made-gcp-machine-full-${n}/ends"
    printf '%s\n' "${owner}" >"${places}/made-gcp-machine-full-${n}/asker"
  done
}
list_of() {
  printf 'curl	GET	%s/zones/%s/instances?prettyPrint=false&maxResults=500&filter=name%%20eq%%20made-gcp-machine-.*&fields=items(name,status,id),nextPageToken\n' "${api}" "$1"
}
kept_list=${places}/.listed
listed_by_gcloud() {
  grep -q '^list within	' "${ASKED}"
}
full 42
refused "places here are short of their end, and at most 44 may be"
[[ "$(kinds)" = "token auth
curl GET
curl GET" && "$(sed -n 3p "${ASKED}")" = "$(list_of "${zone}")" && "$(<"${ASKED}.calls")" = 2 ]] ||
  fail "its make at the most asked more, or less, than a token and one curl of the image and the list: $(kinds | tr '\n' ',')"
! listed_by_gcloud || fail "its make at the most asked gcloud for the list the API gave"
[[ "$(sed -n 1p "${kept_list}")" =~ ^[1-9][0-9]+$ && "$(<"${kept_list}")" = *$'\n'"${place}"$'\t'RUNNING$'\t'* ]] ||
  fail "its make at the most kept no list of the API's for a start's count"

# A kept list is no make's to count by: one saying a VM here stopped,
# which the cloud says runs, makes no room.
printf '%s\n%s\tTERMINATED\t%s\n' "$(date +%s)" "${place}" "$(<"${places}/${place}/id")" >"${kept_list}"
refused "places here are short of their end, and at most 44 may be"
grep -qxF -- "$(list_of "${zone}")" "${ASKED}" || fail "its make with a list kept asked no fresh one of the API"
grep -q "^${place}	RUNNING	" "${kept_list}" || fail "its make left a kept list its own fresh one should have replaced"

# A VM the fresh list says is stopped leaves room, and the make's line
# says which list it counted by. Places in two zones are listed in
# both, in the one curl.
printf 'made-up-zone-b\n' >"${places}/made-gcp-machine-full-1/zone"
: >"${CLOUD}-beside/${filled}.stopped"
afresh
roomed=$(made) || fail "it made no place at the most with a VM the API listed as stopped"
[[ "$(sed -n 2p "${ASKED}")" = "${image_read}" && "$(sed -n 1p "${ASKED}.calls")" = 3 &&
  "$(sed -n 3,4p "${ASKED}" | sort)" = "$({
    list_of "${zone}"
    list_of made-up-zone-b
  } | sort)" ]] ||
  fail "its make with places in two zones didn't ask the image and both lists in one curl"
! listed_by_gcloud || fail "its make with a stopped VM asked gcloud for a list"
[[ "$(wrote)" = "${roomed} ${owner} make asked its create in ${zone} N s after it was asked, list fresh
${roomed} ${owner} made in ${zone} N s after it was asked" ]] || fail "its make at the most wrote: $(wrote)"
[[ ! -e "${CLOUD}-beside/list-asked-under-the-lock" ]] ||
  fail "a make asked the cloud's API for its list with make's lock held"
printf '%s\n' "${zone}" >"${places}/made-gcp-machine-full-1/zone"
MYCELIUM_ASKER=${owner} "${provider}" release "${roomed}" >/dev/null || fail "it didn't release ${roomed}"

# A list not had whole of the API, or with no place here in it, is
# gcloud's, and a line says why; the image is the API's still.
counted_by_gcloud() {
  local why=$1
  shift
  afresh
  rm -f "${kept_list}"
  roomed=$(made "$@") || fail "it made no place where ${why}"
  listed_by_gcloud || fail "it asked gcloud for no list where ${why}"
  ! grep -q '^compute	images	' "${ASKED}" || fail "it asked gcloud of the image where only ${why}"
  [[ "$(wrote)" = "${roomed} ${owner} make counts by gcloud, ${why}
${roomed} ${owner} make asked its create in ${zone} N s after it was asked, list fresh by gcloud
${roomed} ${owner} made in ${zone} N s after it was asked" ]] || fail "its make where ${why} wrote: $(wrote)"
  [[ ! -e "${kept_list}" ]] || fail "it kept a list where ${why}"
  MYCELIUM_ASKER=${owner} "${provider}" release "${roomed}" >/dev/null || fail "it didn't release ${roomed}"
}
counted_by_gcloud "the cloud's API listed the VMs in ${zone} in part, or as no list" LIST_IN_PART=1
counted_by_gcloud "the cloud's API listed the VMs here without one place short of its end" LIST_EMPTY=1
counted_by_gcloud "the cloud's API answered 503 of the VMs in ${zone}" "LIST_UNANSWERED_IN=${zone}"
rm -f "${CLOUD}-beside/${filled}.stopped"
rm -rf "${places}"/made-gcp-machine-full-*

# Where the API doesn't answer for the image, gcloud is asked of it,
# and a line says why; the snapshot is the API's still, and so are the
# disks made. And the other way about.
printf 'data-standin 7716453201188226150\n' >"${state}/data-snapshot"
afresh
left=$(made API_UNAVAILABLE='^GET images ') || fail "it made no place where the API didn't answer for the image"
grep -q '^compute	images	describe	' "${ASKED}" || fail "it asked gcloud of no image the API didn't answer for"
! grep -qE '^compute	(snapshots|disks)	' "${ASKED}" || fail "it asked gcloud of more than the image the API didn't answer for"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make reads by gcloud, the cloud's API answered 503 of the image" ]] ||
  fail "its make where the API didn't answer for the image wrote: $(wrote)"
afresh
left=$(made API_SILENT='^GET snapshots ') || fail "it made no place where the API never answered for the snapshot"
grep -q '^compute	snapshots	describe	' "${ASKED}" || fail "it asked gcloud of no snapshot the API never answered for"
! grep -qE '^compute	(images|disks)	' "${ASKED}" || fail "it asked gcloud of more than the snapshot the API never answered for"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make reads by gcloud, the cloud's API answered 000 of the snapshot (curl: (28) Operation timed out)" ]] ||
  fail "its make where the API never answered for the snapshot wrote: $(wrote)"

# A disk the API doesn't answer for after the create is gcloud's, the
# other the API's.
afresh
left=$(made API_UNAVAILABLE='^GET disks/.*-data$') || fail "it made no place where the API didn't answer for the data disk"
[[ "$(grep '^compute	disks	describe	' "${ASKED}" | cut -f 4)" = "${left}-data" ]] ||
  fail "it asked gcloud of more, or less, than the data disk the API didn't answer for"
[[ "$(wrote | sed -n 2p)" = "${left} ${owner} make reads its disks by gcloud, the cloud's API answered 503 of its data disk" ]] ||
  fail "its make where the API didn't answer for the data disk wrote: $(wrote)"
afresh
left=$(made API_UNAVAILABLE='^GET disks/') || fail "it made no place where the API didn't answer for the disks"
[[ "$(grep -c '^compute	disks	describe	' "${ASKED}")" = 2 ]] ||
  fail "it asked gcloud of more, or less, than the two disks the API didn't answer for"
[[ "$(wrote | sed -n 2p)" = "${left} ${owner} make reads its disks by gcloud, the cloud's API answered 503 of its boot disk and 503 of its data disk" ]] ||
  fail "its make where the API didn't answer for the disks wrote: $(wrote)"

# Where no token is said the whole make goes by gcloud as it stood.
afresh
left=$(made TOKEN_REFUSED=1) || fail "it made no place where no token was said"
! grep -q '^curl	' "${ASKED}" || fail "it asked the API with no token said"
[[ "$(kinds)" = "token auth
compute images describe
compute snapshots describe
compute instances create
compute disks describe
compute disks describe" ]] || fail "its make with no token said asked: $(kinds | tr '\n' ',')"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make goes by gcloud, no token was said for the cloud's API ("*")" ]] ||
  fail "its make with no token said wrote: $(wrote)"
rm -f "${state}/data-snapshot"

# A provider with no token program asks gcloud and says nothing of it.
afresh
later
MYCELIUM_ASKER=${owner} "${plain}" make "${shape}" --lasting 600 >/dev/null ||
  fail "a provider with no token program made no place"
! grep -qE '^(token|curl)	' "${ASKED}" || fail "a provider with no token program asked for a token, or the API"
[[ -z "$(wrote)" ]] || fail "a provider with no token program wrote of its make: $(wrote)"

# The token was held in memory alone: no file the provider or a
# stand-in wrote holds it.
! grep -rqF stand-in-token-of-the-agents-account "${work}" ||
  fail "the token was written down, in $(grep -rlF stand-in-token-of-the-agents-account "${work}" | tr '\n' ' ')"

rm -rf "${work}"
