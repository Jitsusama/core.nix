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
# - With a data snapshot kept, and the provider told to clone, each
#   zone a make may land in is asked in that first curl for the disks
#   it keeps filled of it. Where the
#   make's zone keeps one that is ready, named for the snapshot's id
#   and saying that id, the make clones it, waits the clone out and
#   has its create attach it, and the clone is checked after as made
#   of that disk; else the data disk is filled of the snapshot inside
#   the create as it always was, and the cloud is asked once, and not
#   waited on, to keep one filled there. A clone the cloud ends as
#   asked too soon after another is asked for once more, past the
#   cloud's half minute. A clone the cloud refuses or fails leaves
#   the make to fill, one made and not attached is
#   deleted, in a zone out of stock too, or said where its delete
#   isn't heard, and a disk kept filled of
#   another snapshot, or not as a make here asks for one, is deleted
#   where seen. How a place got its data is kept in its `data` file
#   and said in `stops`. A provider not told to clone asks for no
#   filled disk and fills, as it always did.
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
#   bash a-make-reads-the-cloud-by-its-api.sh PROVIDER PLAIN-PROVIDER FILLING-PROVIDER
set -euo pipefail

provider=$1
plain=$2
filling=$3
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
# The provider and the stand-ins keep their temporary files under the
# work folder too, which the end searches for the token.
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

# Forgets what the token program, curl and gcloud were asked, and
# counts the lines `stops` holds, for `wrote` to say those after.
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

# With a data snapshot kept, it rides the image's curl, with the disks
# each zone keeps filled of it, and the data disk the boot disk's. No
# zone keeps one yet, so the data disk is filled of the snapshot
# inside the create, as it always was, and the cloud is asked, and not
# waited on, to keep one filled in the zone for the next make.
snapshot_id=7716453201188226150
kept_filled=made-gcp-machine-data-filled-${snapshot_id}
fills="--create-disk=name=%s-data,device-name=data,size=200GB,type=pd-balanced,auto-delete=yes,source-snapshot=data-standin"
clones="--disk=name=%s-data,device-name=data,auto-delete=yes"
# Whether the last create was asked with the words $1, the place's
# name put where they say %s.
created_with() {
  local words=${1//%s/$2} last
  last=$(grep '^compute	instances	create	' "${ASKED}" | tail -n 1)
  [[ "${last}	" = *"	${words}	"* ]]
}
printf 'data-standin %s\n' "${snapshot_id}" >"${state}/data-snapshot"
# What such a make asks first: the token, then in one curl the image,
# the snapshot and each of the four zones' filled disks.
reads="token auth$(printf '\ncurl GET%.0s' image snapshot a b c f)"
afresh
filled=$(made FILL_RUNS=1) || fail "it made no place with a data snapshot kept"
[[ "$(kinds)" = "${reads}
curl POST
compute instances create
curl GET
curl GET" ]] || fail "its make with a data snapshot asked: $(kinds | tr '\n' ',')"
[[ "$(sed -n 2,3p "${ASKED}")" = "${image_read}
${snapshot_read}" ]] || fail "its make with a data snapshot didn't read the image and the snapshot"
for each in a b c f; do
  grep -qxF -- "curl	GET	${api}/zones/us-central1-${each}/disks?prettyPrint=false&maxResults=500&filter=name%20eq%20made-gcp-machine-data-filled-.*&fields=items(name,id,status,sourceSnapshotId,sizeGb,type),nextPageToken" \
    <(sed -n 4,7p "${ASKED}") || fail "its make with a data snapshot didn't ask us-central1-${each} for its filled disks"
done
[[ "$(tail -n 2 "${ASKED}")" = "curl	GET	${at}/disks/${filled}?prettyPrint=false&fields=sourceImageId,id
curl	GET	${at}/disks/${filled}-data?prettyPrint=false&fields=sourceSnapshotId,sourceDiskId" ]] ||
  fail "its make with a data snapshot didn't read the two disks it made"
[[ "$(tr '\n' ' ' <"${ASKED}.calls")" = "6 1 2 " ]] ||
  fail "its make with a data snapshot asked its reads in more than one curl before the create and one after: $(tr '\n' ' ' <"${ASKED}.calls")"
created_with "${fills}" "${filled}" || fail "its make with no filled disk kept made no data disk of the snapshot named"
[[ "$(wrote)" = "${filled} ${owner} make fills its data disk of the snapshot, ${zone} keeps no disk ready that is filled of snapshot ${snapshot_id}, ${kept_filled} asked for
${filled} ${owner} make asked its create in ${zone} N s after it was asked
${filled} ${owner} made in ${zone} N s after it was asked" ]] || fail "its make with no filled disk kept wrote: $(wrote)"
[[ "$(<"${places}/${filled}/data")" = "fill data-standin ${snapshot_id}" ]] ||
  fail "its place filled of the snapshot keeps $(<"${places}/${filled}/data") for how it got its data"
jq -e --arg from projects/made-up-project/global/snapshots/data-standin \
  --arg type "projects/made-up-project/zones/${zone}/diskTypes/pd-balanced" \
  '.asked.sourceSnapshot == $from and .asked.sizeGb == "200" and .asked.type == $type
  and .asked.labels == {owner: "somebody", cell: "gcp-provider"}' \
  "${CLOUD}-beside/filled/${zone}/${kept_filled}" >/dev/null ||
  fail "the filled disk it asked for isn't of the snapshot, the data disk's size and kind and the provider's labels: $(<"${CLOUD}-beside/filled/${zone}/${kept_filled}")"

# While that disk is being filled no make clones it, and none asks for
# a second.
afresh
waiting=$(made) || fail "it made no place while the zone's filled disk was being made"
created_with "${fills}" "${waiting}" || fail "it didn't fill a data disk of the snapshot while the filled disk was being made"
! grep -q '^curl	POST	' "${ASKED}" || fail "it asked for a clone, or a second filled disk, while one was being made"
[[ "$(wrote | sed -n 1p)" = "${waiting} ${owner} make fills its data disk of the snapshot, ${zone} keeps no disk ready that is filled of snapshot ${snapshot_id}" ]] ||
  fail "its make while the filled disk was being made wrote: $(wrote)"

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

# Once the zone's filled disk is ready a make clones it, waits the
# clone out and has its create attach it: no data disk is filled of
# the snapshot, and no second filled disk is asked for.
ready() {
  jq -c '.status = "READY"' "${CLOUD}-beside/filled/${zone}/${kept_filled}" >"${work}/ready"
  mv "${work}/ready" "${CLOUD}-beside/filled/${zone}/${kept_filled}"
}
ready
filled_id=$(jq -r .id "${CLOUD}-beside/filled/${zone}/${kept_filled}")
afresh
cloned=$(made) || fail "it made no place of a clone of the zone's filled disk"
[[ "$(kinds)" = "${reads}
curl POST
curl POST
compute instances create
curl GET
curl GET" ]] || fail "its make of a clone asked: $(kinds | tr '\n' ',')"
[[ "$(sed -n 8,9p "${ASKED}")" = "curl	POST	${at}/disks?prettyPrint=false
curl	POST	${at}/operations/operation-clone-"*"/wait?prettyPrint=false" ]] ||
  fail "its make of a clone didn't ask the clone and wait it out before its create"
created_with "${clones}" "${cloned}" || fail "its create didn't attach the clone made for it"
! grep -q '^compute	instances	create	.*--create-disk=' "${ASKED}" || fail "its create of a clone filled a data disk too"
[[ "$(wrote)" = "${cloned} ${owner} make asked its create in ${zone} N s after it was asked, data cloned
${cloned} ${owner} made in ${zone} N s after it was asked" ]] || fail "its make of a clone wrote: $(wrote)"
[[ "$(<"${places}/${cloned}/data")" = "clone ${kept_filled} ${filled_id}" ]] ||
  fail "its place of a clone keeps $(<"${places}/${cloned}/data") for how it got its data"
[[ "$(<"${CLOUD}-beside/clones/${cloned}-data")" = "${zone}
${filled_id}" ]] || fail "the cloud holds no clone of the filled disk for ${cloned}"

# A clone the cloud says is of another disk than the one read is no
# VM's data: the VM is deleted, and its clone with it.
undone "data disk is a clone of disk 999, not of the ${filled_id} kept filled in ${zone}" CLONED_ID=999
[[ "$(find "${CLOUD}-beside/clones" -type f | wc -l)" = 1 ]] || fail "a make undone left its clone in the cloud"

# A clone the cloud ends as asked too soon after another of the same
# disk, which it makes one of in thirty seconds, is asked for once
# more past that gap and attached; one it ends so twice leaves the
# make to fill.
clone_asked="curl	POST	${at}/disks?prettyPrint=false"
rm -f "${CLOUD}-beside/rated"
afresh
left=$(made CLONE_RATED=1) || fail "it made no place where its clone was asked too soon after another"
created_with "${clones}" "${left}" || fail "it didn't attach the clone it asked for a second time"
[[ "$(grep -cxF -- "${clone_asked}" "${ASKED}")" = 2 ]] ||
  fail "it asked for a clone ended as too soon $(grep -cxF -- "${clone_asked}" "${ASKED}") times, not twice"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make asked its create in ${zone} N s after it was asked, data cloned at its second ask" ]] ||
  fail "its make of a clone asked for twice wrote: $(wrote)"
rm -f "${CLOUD}-beside/rated"
afresh
left=$(made CLONE_RATED=2) || fail "it made no place where its clone was ended twice as too soon"
created_with "${fills}" "${left}" || fail "it didn't fill a data disk of the snapshot where its clone was ended twice as too soon"
[[ "$(grep -cxF -- "${clone_asked}" "${ASKED}")" = 2 ]] ||
  fail "it asked for a clone ended twice as too soon $(grep -cxF -- "${clone_asked}" "${ASKED}") times, not twice"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make fills its data disk of the snapshot, the cloud failed the clone of ${kept_filled}: RESOURCE_OPERATION_RATE_EXCEEDED: "* ]] ||
  fail "its make whose clone was ended twice as too soon wrote: $(wrote)"
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "it left a clone in the cloud where its clone was ended twice as too soon"
rm -f "${CLOUD}-beside/rated"

# A clone the cloud refuses, or takes and then fails for another
# reason, leaves the make to fill its data disk of the snapshot at
# once; one the cloud failed is deleted first, since the fill is
# asked under its name.
filled_for() {
  local why=$1
  shift
  afresh
  left=$(made "$@") || fail "it made no place where ${why}"
  created_with "${fills}" "${left}" || fail "it didn't fill a data disk of the snapshot where ${why}"
  [[ "$(wrote | sed -n 1p)" = "${left} ${owner} make fills its data disk of the snapshot, ${why}" ]] ||
    fail "its make where the clone wasn't had wrote: $(wrote)"
  [[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "it left a clone in the cloud where ${why}"
  [[ "$(<"${places}/${left}/data")" = "fill data-standin ${snapshot_id}" ]] ||
    fail "its place keeps $(<"${places}/${left}/data") for how it got its data where ${why}"
}
filled_for "the cloud's API answered 400 to the clone of ${kept_filled}: stand-in refusal of a clone" CLONE_REFUSED=1
filled_for "the cloud failed the clone of ${kept_filled}: STAND_IN_REFUSAL: stand-in failure of a clone" CLONE_FAILS=1
deleted_at=$(grep -n "^curl	DELETE	${at}/disks/${left}-data?prettyPrint=false$" "${ASKED}" | cut -d : -f 1)
created_at=$(grep -n '^compute	instances	create	' "${ASKED}" | cut -d : -f 1)
[[ -n "${deleted_at}" && "${deleted_at}" -lt "${created_at}" ]] ||
  fail "a clone the cloud failed wasn't deleted before the fill was asked under its name"
[[ "$(grep -cxF -- "${clone_asked}" "${ASKED}")" = 1 ]] ||
  fail "it asked again for a clone the cloud failed for another reason than being asked too soon"
# A clone whose delete the cloud doesn't answer for is said, in
# `stops` and on the make's error output: nothing else here asks
# after a disk no VM holds. The disk filled under its name is then no
# disk of the snapshot, as the read after the create finds.
undone "-data may still stand in ${zone}, a clone no VM holds: the cloud's API answered 503 to the delete of" \
  CLONE_FAILS=1 API_UNAVAILABLE='^DELETE disks/'
left=$(wrote | sed -n 1p | cut -d ' ' -f 1)
unheard="${left}-data in ${zone}, a clone no VM holds: the cloud's API answered 503 to the delete of ${left}'s clone"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make may have left ${unheard}"* ]] ||
  fail "its make that may have left a clone wrote: $(wrote)"
rm -f "${CLOUD}-beside/clones/${left}-data"
# A zone whose filled disks the API didn't list is cloned by no make,
# and asked for nothing.
filled_for "the zone's filled disks weren't read" "FILLED_UNANSWERED_IN=${zone}"
! grep -qE '^curl	(POST|DELETE)	' "${ASKED}" || fail "it asked for a filled disk, or deleted one, in a zone it couldn't read"
# Nor is a disk of the kept snapshot's name that isn't what a make
# here asks for: one that says another snapshot, another kind or a
# larger size, or whose fill the cloud failed. It is deleted, for the
# make after to ask for anew, and not asked for while it stands.
cp "${CLOUD}-beside/filled/${zone}/${kept_filled}" "${work}/right"
for each in '.sourceSnapshotId = "1"' '.type |= sub("pd-balanced$"; "pd-ssd")' '.sizeGb = "201"' '.status = "FAILED"'; do
  jq -c "${each}" "${work}/right" >"${CLOUD}-beside/filled/${zone}/${kept_filled}"
  filled_for "${zone} keeps no disk ready that is filled of snapshot ${snapshot_id}, ${kept_filled} deleted"
  ! grep -q '^curl	POST	' "${ASKED}" || fail "it cloned, or asked again for, a filled disk with ${each}"
  [[ ! -e "${CLOUD}-beside/filled/${zone}/${kept_filled}" ]] || fail "it left in the zone a filled disk with ${each}"
done
cp "${work}/right" "${CLOUD}-beside/filled/${zone}/${kept_filled}"

# A zone keeps one: a disk kept filled of another snapshot is deleted
# where a make sees it.
jq -c '.name = "made-gcp-machine-data-filled-111" | .sourceSnapshotId = "111"' \
  "${CLOUD}-beside/filled/${zone}/${kept_filled}" >"${CLOUD}-beside/filled/${zone}/made-gcp-machine-data-filled-111"
afresh
left=$(made) || fail "it made no place where the zone kept a disk filled of an older snapshot"
created_with "${clones}" "${left}" || fail "it didn't clone the kept snapshot's disk beside an older one"
[[ ! -e "${CLOUD}-beside/filled/${zone}/made-gcp-machine-data-filled-111" ]] ||
  fail "it left a disk filled of an older snapshot in the zone"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make keeps one filled disk in ${zone}, made-gcp-machine-data-filled-111 deleted" ]] ||
  fail "its make beside an older filled disk wrote: $(wrote)"

# A zone out of stock leaves no clone behind: the one made there is
# deleted, and the next zone, keeping no filled disk, fills of the
# snapshot and is asked to keep one.
afresh
left=$(made "OUT_OF=${zone}") || fail "it made no place past a zone out of stock"
next=$(<"${places}/${left}/zone")
[[ "${next}" != "${zone}" ]] || fail "it made a place in the zone that was out of stock"
grep -qxF -- "curl	DELETE	${at}/disks/${left}-data?prettyPrint=false" "${ASKED}" ||
  fail "it left the clone it made in a zone out of stock"
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "the cloud still holds the clone made in a zone out of stock"
created_with "${fills}" "${left}" || fail "it didn't fill a data disk of the snapshot in a zone keeping no filled disk"
[[ -f "${CLOUD}-beside/filled/${next}/${kept_filled}" ]] || fail "it asked ${next} for no filled disk"
rm -rf "${CLOUD}-beside/filled/${next}"
rm -f "${state}/data-snapshot"

# The count below is of the first two places made, so each made since
# is released.
for each in "${places}"/made-gcp-machine-owner1-*; do
  each=${each##*/}
  [[ "${each}" = "${place}" || "${each}" = "${filled}" ]] ||
    MYCELIUM_ASKER=${owner} "${provider}" release "${each}" >/dev/null ||
    fail "it didn't release ${each}"
done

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

# A provider not told to clone asks no zone for a filled disk, makes
# none and fills of the snapshot, saying nothing of it.
afresh
later
MYCELIUM_ASKER=${owner} "${filling}" make "${shape}" --lasting 600 >"${work}/said" ||
  fail "a provider not told to clone made no place"
date +%s >"${last_make}"
left=$(jq -r .place "${work}/said")
! grep -qE '^curl	(POST|DELETE)	|^curl	GET	.*/disks\?' "${ASKED}" ||
  fail "a provider not told to clone asked for a zone's filled disks, or to make or delete one"
created_with "${fills}" "${left}" || fail "a provider not told to clone didn't fill its data disk of the snapshot"
[[ "$(wrote)" = "${left} ${owner} make asked its create in ${zone} N s after it was asked
${left} ${owner} made in ${zone} N s after it was asked" ]] || fail "a provider not told to clone wrote: $(wrote)"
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
