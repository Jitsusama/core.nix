# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-make-reads-the-cloud-by-its-api: a gcp-provider built
# with a program that says the agents' account's token reads what a
# make asks of the cloud by Compute Engine's API, its create and
# the wait on it too, through stand-in-curl.sh and
# stand-in-api-token.sh, and asks gcloud for nothing the API
# answers; stand-in-gcloud.sh is the cloud behind both.
#
# Long because each make here is judged against the cloud the makes
# before it left, the disks kept filled, the places made and the
# turns taken, and a second file would make that cloud over again
# with the same helpers.
#
# - A make asks for one token and reads the image it boots by one GET
#   before its create, and the boot disk it made by one after. The
#   create is one POST of the body its words translate to, given
#   thirty seconds at the most and no more than the make has left,
#   and holding a startup script larger than one word of a command
#   whole, and one wait the cloud holds until the insert ends, given
#   no more than the make has left either; the insert is written in
#   the place's folder and the VM's id is the one it says, asked of
#   gcloud where it says none. An insert the cloud ends with an
#   error is its refusal, in the cloud's words, a zone out of stock
#   among them. One running still at the seconds the make waits on
#   it, its VM's disks said, is the make's answer, the VM standing,
#   the insert kept and said in `stops`; the place's first link waits
#   on it, says the place gone in mycelium's words where it ends with
#   an error, takes it from the place where it ends done and leaves it
#   where it runs past that link's wait. One whose disks aren't said
#   is waited on, and one never ended then fails the make at its own
#   end, its VM deleted. A create the API refuses outright is asked of
#   gcloud; one it answers nothing to, or with a fault of its own,
#   may have been taken, so gcloud is asked after the VM first,
#   which is the make's where its insert ends done and the create's
#   refusal where it ends with an error, read of that zone's answer
#   alone, and for the create where there is none; a wait the API
#   refuses is waited out by gcloud; and words the body holds no
#   translation of are gcloud's to ask, the word said: a line in
#   `stops` says each. The person's machine and a room are made so
#   too, each as its words say it. With a data snapshot
#   kept, the snapshot rides the image's curl and the data disk the
#   boot disk's. How long the make took to ask its create, and to end,
#   is written in `stops`.
# - Each zone a make may land in is asked in that first curl for the
#   disks it keeps filled for clones. With a data snapshot kept, and
#   the provider told to clone, where the make's zone keeps one that
#   is ready, named for the snapshot's id and saying that id, and
#   that no VM holds or held, the make clones it, waits the clone out
#   and has its create attach it, and the clone is checked after as
#   made of that disk; else the data disk is filled of the snapshot
#   inside the create as it always was, and once the VM is made the
#   zone it landed in is asked, and not waited on, to keep one
#   filled. A clone the cloud
#   refuses, fails, ends as asked too soon after another or doesn't
#   end in the seconds a clone has leaves the make to fill, asked for
#   once; one made and not attached is deleted, in a zone out of
#   stock and after a failed make's VM too; where the cloud answers
#   its delete and it isn't known gone that is said, the zone asked
#   for no create until the others are tried, then come back to, its
#   delete asked again a clone's seconds after the first and the
#   zone filled in, and the delete asked once more at the make's end
#   where a VM is made elsewhere; one whose ask and delete both got
#   no answer is filled over in its zone, and where that fill is
#   refused for the clone's name the next zone is tried. A make asks for a clone in one zone: the zones after one
#   not had fill. Each of these asks is given the seconds it has.
#   Makes asked inside the forty seconds a make leaves between two
#   clones of one disk each take another zone: the first that keeps
#   a disk to clone and that none took, else the first none took,
#   where the make fills and a filled disk is asked for; with every
#   zone taken the make fills in the first, and asks for no clone.
#   A turn forty seconds old, or of a second yet to come, is none,
#   and where the turns can't be read a make clones as if none were
#   kept. A zone come to past one out of stock is cloned in only
#   where its turn is free.
#   Once the
#   VM is made, a disk kept filled that no make here
#   would clone is deleted in whichever zone it was read, one the
#   cloud is making or deleting still left be, and none whose name
#   isn't a filled disk's; a delete or a fill the cloud refuses is
#   said in `stops`. How a place got its data is kept in its `data`
#   file and said in `stops`. A provider not told to clone fills, as
#   it always did, and deletes each filled disk it reads.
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
#   bash a-make-reads-the-cloud-by-its-api.sh PROVIDER PLAIN-PROVIDER FILLING-PROVIDER \
#     HASTY-PROVIDER HURRIED-PROVIDER WORDY-PROVIDER
set -euo pipefail

provider=$1
plain=$2
filling=$3
hasty=$4
hurried=$5
wordy=$6
# The provider `made` asks, the first but where a case says another.
maker=${provider}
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
touch "${ASKED}" "${ASKED}.cloud" "${ASKED}.calls" "${ASKED}.within" "${stops}"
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
# The turns the makes before took at a zone's filled disk are
# forgotten too, but while `turns_kept` is set, so each make here
# lands in the first zone as one asked a minute after the last would.
lines=0
turns=${places}/.cloned
turns_kept=
afresh() {
  [[ -n "${turns_kept}" ]] || rm -f "${turns}"
  : >"${ASKED}"
  : >"${ASKED}.cloud"
  : >"${ASKED}.calls"
  : >"${ASKED}.within"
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

# The creates the stand-in cloud was asked for, each in the words
# gcloud's is given: those the API's create came to, read back from
# its body by stand-in-curl.sh, then gcloud's own.
creates() {
  grep -h '^compute	instances	create	' "${ASKED}.cloud" "${ASKED}" || true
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
  said=$(env "$@" MYCELIUM_ASKER="${owner}" "${maker}" make "${shape}" --lasting 600) || ended=$?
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
  [[ -z "$(creates)" ]] || fail "it asked for a create though it refuses: ${why}"
  after=$(find "${places}" -mindepth 1 -maxdepth 1 -name 'made-gcp-machine-*' | sort)
  [[ "${before}" = "${after}" ]] || fail "a make it refuses left a place: ${why}"
}

api=https://compute.googleapis.com/compute/v1/projects/made-up-project
account=maker@made-up-project.iam.gserviceaccount.com
token_asked="token	auth	print-access-token	--impersonate-service-account=${account}"
image_read="curl	GET	${api}/global/images/${image}?prettyPrint=false&fields=id,diskSizeGb"
snapshot_read="curl	GET	${api}/global/snapshots/data-standin?prettyPrint=false&fields=id,diskSizeGb"

# A make by the API: one token, the image and each of the four
# zones' filled disks in one curl, the create and the wait on its
# insert, the boot disk made, and nothing else: no gcloud at all.
afresh
place=$(made) || fail "it made no place"
zone=$(<"${places}/${place}/zone")
at=${api}/zones/${zone}
create_asked="curl	POST	${at}/instances?prettyPrint=false"
[[ "$(kinds)" = "token auth$(printf '\ncurl GET%.0s' image a b c f)
curl POST
curl POST
curl GET" && "$(tr '\n' ' ' <"${ASKED}.calls")" = "5 1 1 1 " ]] ||
  fail "its make asked for more, or less, than a token, the image and the zones' filled disks, the create, its wait and the boot disk: $(kinds | tr '\n' ',')"
[[ "$(sed -n 7,8p "${ASKED}")" = "${create_asked}
curl	POST	${at}/operations/operation-insert-"*"/wait?prettyPrint=false" ]] ||
  fail "its make didn't ask its create of the API and wait its insert out: $(sed -n 7,8p "${ASKED}")"
# Its startup script, larger than one word of a command may be, is
# in the body whole.
[[ "$(jq -r '.[] | select(.key == "startup-script") | .value | length' "${CLOUD}-beside/${place}.metadata")" = 206250 ]] ||
  fail "its create's body didn't hold its startup script of 206,250 bytes whole"
[[ "$(jq -r '.[] | select(.key == "mycelium-link-key") | .value' "${CLOUD}-beside/${place}.metadata")" = "$(<"${places}/${place}/key.pub")" ]] ||
  fail "its create's body didn't hold its link key as the place keeps it"
# The VM's id is the one the cloud's insert said it made.
[[ "$(<"${places}/${place}/id")" = "$(jq -r .targetId "${CLOUD}-beside/operations"/operation-insert-*)" ]] ||
  fail "its make kept $(<"${places}/${place}/id") for its VM's id, not the one its insert said"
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
  last=$(creates | tail -n 1)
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
curl POST
curl GET
curl GET
curl POST" ]] || fail "its make with a data snapshot asked: $(kinds | tr '\n' ',')"
[[ "$(sed -n 2,3p "${ASKED}")" = "${image_read}
${snapshot_read}" ]] || fail "its make with a data snapshot didn't read the image and the snapshot"
for each in a b c f; do
  grep -qxF -- "curl	GET	${api}/zones/us-central1-${each}/disks?prettyPrint=false&maxResults=500&filter=name%20eq%20made-gcp-machine-data-filled-.*&fields=items(name,id,status,sourceSnapshotId,sizeGb,type,users,lastAttachTimestamp),nextPageToken" \
    <(sed -n 4,7p "${ASKED}") || fail "its make with a data snapshot didn't ask us-central1-${each} for its filled disks"
done
[[ "$(sed -n 10,11p "${ASKED}")" = "curl	GET	${at}/disks/${filled}?prettyPrint=false&fields=sourceImageId,id
curl	GET	${at}/disks/${filled}-data?prettyPrint=false&fields=sourceSnapshotId,sourceDiskId" ]] ||
  fail "its make with a data snapshot didn't read the two disks it made"
# The filled disk is asked for once the VM is made, so no make waits
# on that ask for its create.
[[ "$(tr '\n' ' ' <"${ASKED}.calls")" = "6 1 1 2 1 " ]] ||
  fail "its make with a data snapshot asked its reads in more than one curl before the create and one after, or asked for the filled disk before them: $(tr '\n' ' ' <"${ASKED}.calls")"
# And that ask is given five seconds at the most, so a cloud slow to
# answer it holds the made machine's answer no longer.
grep -qxE 'POST disks [1-5]' "${ASKED}.within" ||
  fail "its ask for a filled disk was given for its answer: $(grep '^POST disks ' "${ASKED}.within" | tr '\n' ',')"
created_with "${fills}" "${filled}" || fail "its make with no filled disk kept made no data disk of the snapshot named"
[[ "$(wrote)" = "${filled} ${owner} make fills its data disk of the snapshot, ${zone} keeps no disk ready that is filled of snapshot ${snapshot_id}
${filled} ${owner} make asked its create in ${zone} N s after it was asked
${filled} ${owner} made in ${zone} N s after it was asked, ${kept_filled} asked for" ]] || fail "its make with no filled disk kept wrote: $(wrote)"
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
! grep -q '^curl	POST	.*/disks[?]' "${ASKED}" || fail "it asked for a clone, or a second filled disk, while one was being made"
[[ "$(wrote | sed -n 1p)" = "${waiting} ${owner} make fills its data disk of the snapshot, ${zone} keeps no disk ready that is filled of snapshot ${snapshot_id}" ]] ||
  fail "its make while the filled disk was being made wrote: $(wrote)"
# Nor is one the cloud is making still deleted for what the cloud
# doesn't yet say of it.
cp "${CLOUD}-beside/filled/${zone}/${kept_filled}" "${work}/being-made"
jq -c '{name, id, status}' "${work}/being-made" >"${CLOUD}-beside/filled/${zone}/${kept_filled}"
afresh
waiting=$(made) || fail "it made no place while the cloud said little of the filled disk it was making"
created_with "${fills}" "${waiting}" || fail "it didn't fill a data disk of the snapshot while the cloud said little of the filled disk"
! grep -qE '^curl	(POST|DELETE)	.*/disks[/?]' "${ASKED}" ||
  fail "it deleted, cloned or asked again for a filled disk the cloud was making still"
cp "${work}/being-made" "${CLOUD}-beside/filled/${zone}/${kept_filled}"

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
cloned=$(made "ASKED_SEEN=${work}/asked-seen") || fail "it made no place of a clone of the zone's filled disk"
# The clone is written down in the place's folder before it is asked
# for, as the create is: what a make killed between the two leaves.
grep -qxF -- "${cloned}-data ${zone} clone" "${work}/asked-seen" ||
  fail "its make of a clone hadn't written the clone down by its create: $(<"${work}/asked-seen")"
[[ "$(kinds)" = "${reads}
curl POST
curl POST
curl POST
curl POST
curl GET
curl GET" ]] || fail "its make of a clone asked: $(kinds | tr '\n' ',')"
[[ "$(sed -n 8,9p "${ASKED}")" = "curl	POST	${at}/disks?prettyPrint=false
curl	POST	${at}/operations/operation-clone-"*"/wait?prettyPrint=false" ]] ||
  fail "its make of a clone didn't ask the clone and wait it out before its create"
# The clone's ask has ten seconds at the most, and the wait on it no
# more than the twenty-five a clone has.
grep -qxE 'POST disks ([1-9]|10)' "${ASKED}.within" ||
  fail "its ask for a clone was given for its answer: $(<"${ASKED}.within")"
grep -qxE 'POST operations/operation-clone-[0-9]+/wait ([1-9]|1[0-9]|2[0-5])' "${ASKED}.within" ||
  fail "its wait on a clone was given: $(<"${ASKED}.within")"
created_with "${clones}" "${cloned}" || fail "its create didn't attach the clone made for it"
[[ "$(creates)" != *--create-disk=* ]] || fail "its create of a clone filled a data disk too"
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

# A clone the cloud refuses, takes and then fails, or ends as asked
# too soon after another of the same disk, which it makes one of in
# thirty seconds, leaves the make to fill its data disk of the
# snapshot at once, the clone asked for once; one the cloud failed
# is deleted first, since the fill is asked under its name.
clone_asked="curl	POST	${at}/disks?prettyPrint=false"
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
# The cloud's words for it, as the make cuts every line of the
# cloud's it writes to two hundred letters.
rated="the cloud failed the clone of ${kept_filled}: RESOURCE_OPERATION_RATE_EXCEEDED: Operation rate exceeded for"
rated+=" resource 'projects/made-up-project/zones/${zone}/disks/${kept_filled}'. Too frequent operations from the"
filled_for "${rated:0:200}" CLONE_RATED=1
[[ "$(grep -cxF -- "${clone_asked}" "${ASKED}")" = 1 ]] ||
  fail "it asked again for a clone the cloud ended as asked too soon after another"
filled_for "the cloud failed the clone of ${kept_filled}: STAND_IN_REFUSAL: stand-in failure of a clone" CLONE_FAILS=1
deleted_at=$(grep -n "^curl	DELETE	${at}/disks/${left}-data?prettyPrint=false$" "${ASKED}" | cut -d : -f 1)
created_at=$(grep -nxF -- "${create_asked}" "${ASKED}" | cut -d : -f 1)
[[ -n "${deleted_at}" && "${deleted_at}" -lt "${created_at}" ]] ||
  fail "a clone the cloud failed wasn't deleted before the fill was asked under its name"
[[ "$(grep -cxF -- "${clone_asked}" "${ASKED}")" = 1 ]] || fail "it asked again for a clone the cloud failed"
# Its delete and the wait for it to go have ten seconds each.
[[ "$(grep -cxE "(DELETE disks/${left}-data|POST operations/operation-delete-.*/wait) ([1-9]|10)" "${ASKED}.within")" = 2 ]] ||
  fail "the delete of a clone the cloud failed was given: $(<"${ASKED}.within")"
# A clone the cloud made, its answer lost, is deleted as one it
# failed is, and the data disk filled in the zone.
filled_for "the cloud's API answered 000 to the clone of ${kept_filled} (curl: (28) Operation timed out)" CLONE_UNSAID=1
[[ "$(<"${places}/${left}/zone")" = "${zone}" ]] || fail "it left the zone of a clone whose answer was lost and whose delete went"
# A clone the cloud doesn't end in the seconds a make gives one, six
# of this provider's, is given up, deleted and the data disk filled.
maker=${hasty}
began=${SECONDS}
filled_for "the cloud's API said no end of the clone of ${kept_filled} in time" CLONE_RUNS=1
maker=${provider}
# In seconds, not the ten minutes a wait with no end of its own has.
((SECONDS - began < 60)) || fail "it waited $((SECONDS - began)) s on a clone it gives six"
grep -qxF -- "curl	DELETE	${at}/disks/${left}-data?prettyPrint=false" "${ASKED}" ||
  fail "it asked no delete of a clone the cloud didn't end in time"
# A clone whose delete the cloud doesn't answer for is said, in
# `stops` and on the make's error output: nothing else here asks
# after a disk no VM holds. It holds the name the fill's disk would
# take, so the zone is asked for no create, and the next one is.
afresh
later
CLONE_FAILS=1 API_UNAVAILABLE='^DELETE disks/' MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" --lasting 600 \
  >"${work}/said" 2>"${work}/erred" || true
date +%s >"${last_make}"
[[ -s "${work}/said" ]] || fail "it made no place past a zone its clone may still stand in: $(<"${work}/erred")"
left=$(jq -r .place "${work}/said")
next=$(<"${places}/${left}/zone")
[[ "${next}" != "${zone}" ]] || fail "it made a place in the zone its clone may still stand in"
! creates | grep -q -- "	--zone=${zone}	" ||
  fail "it asked a create of the zone its clone may still stand in"
unheard="${left}-data in ${zone}, a clone no VM holds: the cloud's API answered 503 to the delete of ${left}'s clone"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make may have left ${unheard}"* ]] ||
  fail "its make that may have left a clone wrote: $(wrote)"
grep -qF -- "${left}-data may still stand in ${zone}, a clone no VM holds: the cloud's API answered 503 to the delete of" \
  "${work}/erred" || fail "its make that may have left a clone said on its error output: $(<"${work}/erred")"
rm -f "${CLOUD}-beside/clones/${left}-data"
rm -rf "${CLOUD}-beside/filled/${next}"
# A clone whose delete the cloud refuses at first, as of a disk it is
# making still, is asked deleted once more when the VM is made, and
# its going said.
afresh
left=$(made CLONE_FAILS=1 CLONE_DELETE_LATER=1 2>/dev/null) || fail "it made no place past a zone whose clone wasn't ready to delete"
next=$(<"${places}/${left}/zone")
[[ "${next}" != "${zone}" ]] || fail "it made a place in the zone whose clone wasn't ready to delete"
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "it left a clone the cloud would have deleted at a second ask"
[[ "$(wrote | sed -n 1p)" = "${left} ${owner} make may have left ${left}-data in ${zone}, a clone no VM holds: "* ]] ||
  fail "its make whose clone wasn't ready to delete wrote: $(wrote)"
wrote | grep -qxF -- "${left} ${owner} make left no ${left}-data in ${zone} after all, deleted at its second ask" ||
  fail "its make that deleted its clone at a second ask wrote: $(wrote)"
rm -f "${CLOUD}-beside/delete-refused"
rm -rf "${CLOUD}-beside/filled/${next}"
# So is one made with its answer lost, where the cloud answers its
# delete and it isn't gone: the cloud heard, so a clone may stand.
afresh
left=$(made CLONE_UNSAID=1 CLONE_DELETE_LATER=1 2>/dev/null) ||
  fail "it made no place past a zone whose clone, its answer lost, wasn't ready to delete"
next=$(<"${places}/${left}/zone")
[[ "${next}" != "${zone}" ]] || fail "it filled over a clone the cloud had answered for as standing"
! creates | grep -q -- "	--zone=${zone}	" ||
  fail "it asked a create of the zone a clone, its answer lost, may still stand in"
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "it left a clone, its answer lost, that a second ask would have deleted"
rm -f "${CLOUD}-beside/delete-refused"
rm -rf "${CLOUD}-beside/filled/${next}"
# A make asks for a clone in one zone: once one isn't had, the zone
# after fills, so a cloud slow to clone takes those seconds once.
# And the zone skipped is come back to when the others have no
# stock: its clone is asked deleted again and, gone, the zone filled
# in, so the make is made where a fill alone would have made it. The
# second ask comes a clone's own seconds after the first, six of
# this provider's: here the cloud deletes no clone younger than five,
# as one it is making still, and the other zones refuse at once.
afresh
maker=${hasty}
left=$(made CLONE_FAILS=1 CLONE_DELETE_AFTER=5 'OUT_OF=us-central1-b us-central1-c us-central1-f' 2>/dev/null) ||
  fail "it made no place in the one zone with stock, whose clone wasn't ready to delete at first"
maker=${provider}
[[ "$(<"${places}/${left}/zone")" = "${zone}" ]] || fail "it made a place in a zone out of stock"
created_with "${fills}" "${left}" || fail "it didn't fill a data disk in the zone it came back to"
[[ "$(grep -cxF -- "${clone_asked}" "${ASKED}")" = 1 ]] || fail "it asked for a clone in a second zone, the first not had"
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "it left a clone in the zone it came back to"
# Its last delete of the clone comes before the create that fills a
# disk of that name: none is asked of the data disk its VM holds.
deleted_at=$(grep -n "^curl	DELETE	${at}/disks/${left}-data?prettyPrint=false$" "${ASKED}" | tail -n 1 | cut -d : -f 1)
created_at=$(grep -nxF -- "${create_asked}" "${ASKED}" | cut -d : -f 1)
[[ -n "${deleted_at}" && -n "${created_at}" && "${deleted_at}" -lt "${created_at}" ]] ||
  fail "it asked the delete of the data disk of the VM it made in the zone it came back to"
[[ "$(wrote | sed -n '2,6p')" = "${left} ${owner} make fills its data disk of the snapshot, the clone this make asked for wasn't had
${left} ${owner} make asked its create in us-central1-b N s after it was asked
${left} ${owner} make fills its data disk of the snapshot, the clone this make asked for wasn't had
${left} ${owner} make asked its create in us-central1-c N s after it was asked
${left} ${owner} make fills its data disk of the snapshot, the clone this make asked for wasn't had" ]] ||
  fail "its make past a clone not had wrote: $(wrote)"
wrote | grep -qxF -- "${left} ${owner} make left no ${left}-data in ${zone} after all, deleted at its second ask" ||
  fail "its make that came back to a zone wrote: $(wrote)"
rm -f "${CLOUD}-beside/delete-refused"
# A clone the cloud made, with neither its ask nor its delete
# answered, is filled over and stands: the fill is refused for the
# name, which is no end of the make. The next zone is tried, and the
# clone asked after again once the VM is made.
afresh
left=$(made CLONE_UNSAID=1 API_SILENT='^DELETE disks/.*$' 2>/dev/null) ||
  fail "it made no place past a zone whose fill the cloud refused for the name of a clone left there"
next=$(<"${places}/${left}/zone")
[[ "${next}" != "${zone}" ]] || fail "it made a place in a zone holding a clone under its data disk's name"
[[ "$(grep -cxF -- "curl	DELETE	${at}/disks/${left}-data?prettyPrint=false" "${ASKED}")" = 2 ]] ||
  fail "it asked once more after no clone it had filled over, the fill refused for its name"
rm -f "${CLOUD}-beside/clones/${left}-data"
rm -rf "${CLOUD}-beside/filled/${next}"
# Where the API answers neither the clone's ask nor its delete, it
# has most likely made no clone, and gcloud may still make the VM:
# that is said, and the make fills in the zone, as it did before a
# make cloned.
afresh
left=$(made API_SILENT='^(POST disks|DELETE disks/.*)$' 2>"${work}/erred") ||
  fail "it made no place where the API answered neither a clone's ask nor its delete: $(<"${work}/erred")"
[[ "$(<"${places}/${left}/zone")" = "${zone}" ]] || fail "it left the zone where the API answered neither a clone's ask nor its delete"
created_with "${fills}" "${left}" || fail "it didn't fill a data disk of the snapshot where the API answered nothing to its clone"
[[ "$(wrote | sed -n 1,2p)" = "${left} ${owner} make may have left ${left}-data in ${zone}, a clone no VM holds: the cloud's API answered 000 to the delete of ${left}'s clone (curl: (28) Operation timed out)
${left} ${owner} make fills its data disk of the snapshot, the cloud's API answered 000 to the clone of ${kept_filled} (curl: (28) Operation timed out)" ]] ||
  fail "its make where the API answered nothing to its clone wrote: $(wrote)"
# A zone whose filled disks the API didn't list is cloned by no make,
# and asked for nothing.
filled_for "the zone's filled disks weren't read" "FILLED_UNANSWERED_IN=${zone}"
! grep -qE '^curl	(POST|DELETE)	.*/disks[/?]' "${ASKED}" ||
  fail "it asked for a filled disk, or deleted one, in a zone it couldn't read"
# Nor is a disk of the kept snapshot's name that isn't what a make
# here asks for: one that says another snapshot, another kind or a
# larger size, whose fill the cloud failed, or that a VM holds or
# held, which may have written it. It is deleted, for the make after
# to ask for anew, and not asked for while it stands.
cp "${CLOUD}-beside/filled/${zone}/${kept_filled}" "${work}/right"
deletes="make deletes the filled disks no make here clones"
for each in '.sourceSnapshotId = "1"' '.type |= sub("pd-balanced$"; "pd-ssd")' '.sizeGb = "201"' '.status = "FAILED"' \
  '.lastAttachTimestamp = "2026-12-18T00:00:00.000-08:00"' '.users = ["zones/a/instances/some-vm"]'; do
  jq -c "${each}" "${work}/right" >"${CLOUD}-beside/filled/${zone}/${kept_filled}"
  afresh
  left=$(made) || fail "it made no place beside a filled disk with ${each}"
  created_with "${fills}" "${left}" || fail "it didn't fill a data disk of the snapshot beside a filled disk with ${each}"
  [[ "$(wrote | sed -n '1p;3,4p')" = "${left} ${owner} make fills its data disk of the snapshot, ${zone} keeps no disk ready that is filled of snapshot ${snapshot_id}
${left} ${owner} ${deletes}, ${kept_filled} in ${zone}
${left} ${owner} made in ${zone} N s after it was asked" ]] ||
    fail "its make beside a filled disk with ${each} wrote: $(wrote)"
  ! grep -q '^curl	POST	.*/disks[?]' "${ASKED}" || fail "it cloned, or asked again for, a filled disk with ${each}"
  [[ ! -e "${CLOUD}-beside/filled/${zone}/${kept_filled}" ]] || fail "it left in the zone a filled disk with ${each}"
done
cp "${work}/right" "${CLOUD}-beside/filled/${zone}/${kept_filled}"

# A zone keeps one: a disk kept filled of another snapshot is deleted
# in whichever zone a make reads it, the one it lands in or another.
# A disk the cloud's filter lets through whose name isn't a filled
# disk's, digits to its end, is nothing of this provider's to delete.
older=made-gcp-machine-data-filled-111
elsewhere=us-central1-b
[[ "${elsewhere}" != "${zone}" ]] || fail "the case's other zone is the one its makes land in"
mkdir -p "${CLOUD}-beside/filled/${elsewhere}"
jq -c --arg name "${older}" '.name = $name | .sourceSnapshotId = "111"' "${work}/right" >"${CLOUD}-beside/filled/${zone}/${older}"
cp "${CLOUD}-beside/filled/${zone}/${older}" "${CLOUD}-beside/filled/${elsewhere}/${older}"
jq -c '.name = "made-gcp-machine-data-filled-7x"' "${work}/right" >"${CLOUD}-beside/filled/${zone}/made-gcp-machine-data-filled-7x"
# One the cloud is deleting already is left to it.
going=made-gcp-machine-data-filled-222
jq -c --arg name "${going}" '.name = $name | .sourceSnapshotId = "222" | .status = "DELETING"' "${work}/right" \
  >"${CLOUD}-beside/filled/${zone}/${going}"
afresh
left=$(made) || fail "it made no place where the zone kept a disk filled of an older snapshot"
created_with "${clones}" "${left}" || fail "it didn't clone the kept snapshot's disk beside an older one"
[[ ! -e "${CLOUD}-beside/filled/${zone}/${older}" && ! -e "${CLOUD}-beside/filled/${elsewhere}/${older}" ]] ||
  fail "it left a disk filled of an older snapshot in the zone it landed in, or in another it read"
[[ "$(wrote | sed -n 2p)" = "${left} ${owner} ${deletes}, ${older} in ${zone}, ${older} in ${elsewhere}" ]] ||
  fail "its make beside an older filled disk wrote: $(wrote)"
# Each of those deletes has five seconds at the most.
[[ "$(grep -cxE "DELETE disks/${older} [1-5]" "${ASKED}.within")" = 2 ]] ||
  fail "its deletes of an older filled disk were given: $(<"${ASKED}.within")"
[[ -e "${CLOUD}-beside/filled/${zone}/made-gcp-machine-data-filled-7x" ]] ||
  fail "it deleted a disk whose name is no filled disk's"
[[ -e "${CLOUD}-beside/filled/${zone}/${going}" ]] || fail "it asked the delete of a filled disk the cloud was deleting already"
rm -f "${CLOUD}-beside/filled/${zone}/made-gcp-machine-data-filled-7x" "${CLOUD}-beside/filled/${zone}/${going}"
rmdir "${CLOUD}-beside/filled/${elsewhere}"
# A filled disk the cloud won't delete, and one it won't take the ask
# for, are said with why, so a zone that keeps filling says what is
# in its way.
jq -c --arg name "${older}" '.name = $name | .sourceSnapshotId = "111"' "${work}/right" >"${CLOUD}-beside/filled/${zone}/${older}"
afresh
left=$(made API_REFUSES='^DELETE disks/') || fail "it made no place where the cloud wouldn't delete a filled disk"
[[ "$(wrote | sed -n 2p)" = "${left} ${owner} ${deletes}, ${older} in ${zone} not deleted (the cloud's API answered 400 to the delete of ${older}: stand-in refusal)" ]] ||
  fail "its make where the cloud wouldn't delete a filled disk wrote: $(wrote)"
rm -f "${CLOUD}-beside/filled/${zone}/${older}"
mv "${CLOUD}-beside/filled/${zone}/${kept_filled}" "${work}/right"
afresh
left=$(made API_REFUSES='^POST disks$') || fail "it made no place where the cloud wouldn't take the ask for a filled disk"
[[ "$(wrote | sed -n 3p)" = "${left} ${owner} made in ${zone} N s after it was asked, ${kept_filled} not asked for (the cloud's API answered 400 to the fill of ${kept_filled}: stand-in refusal)" ]] ||
  fail "its make where the cloud wouldn't take the ask for a filled disk wrote: $(wrote)"
cp "${work}/right" "${CLOUD}-beside/filled/${zone}/${kept_filled}"

# Makes asked inside the forty seconds a make leaves between two
# clones of one disk each take another zone. The second lands in the
# next zone, which keeps no filled disk: it fills there and says why
# it left the first, which is asked for no clone the cloud would end
# as asked too soon, and the zone it lands in is asked to keep a
# disk filled.
far=us-central1-f
# Whether the place $1 landed in the zone $2, its create asked with
# the words $3.
landed() {
  [[ "$(<"${places}/$1/zone")" = "$2" ]] && created_with "$3" "$1"
}
afresh
turns_kept=yes
left=$(made) || fail "it made no place of a clone before a second make at once"
afresh
second=$(made) || fail "it made no second place inside the seconds between two clones"
landed "${second}" "${elsewhere}" "${fills}" ||
  fail "its second make at once landed in $(<"${places}/${second}/zone"), not filling in the next zone"
! grep -qxF -- "${clone_asked}" "${ASKED}" || fail "its second make at once asked for a clone of the disk the first had just cloned"
leaves="make asks %s first: each zone before it keeps no filled disk ready, or one a make here took inside 40 s"
[[ "$(wrote | sed -n 1,2p)" = "${second} ${owner} ${leaves//%s/${elsewhere}}
${second} ${owner} make fills its data disk of the snapshot, ${elsewhere} keeps no disk ready that is filled of snapshot ${snapshot_id}" &&
  "$(wrote | tail -n 1)" = "${second} ${owner} made in ${elsewhere} N s after it was asked, ${kept_filled} asked for" ]] ||
  fail "its second make at once wrote: $(wrote)"
# Once that zone keeps its disk, a second make at once clones there.
rm -f "${turns}"
afresh
left=$(made) || fail "it made no place of a clone before a second make at once, two zones keeping a disk"
afresh
second=$(made) || fail "it made no second place at once where the next zone keeps a filled disk"
created_with "${clones}" "${second}" || fail "its second make at once didn't clone the next zone's filled disk"
[[ "$(<"${CLOUD}-beside/clones/${second}-data")" = "${elsewhere}
$(jq -r .id "${CLOUD}-beside/filled/${elsewhere}/${kept_filled}")" ]] ||
  fail "the cloud holds no clone of the next zone's filled disk for ${second}"
[[ "$(wrote)" = "${second} ${owner} ${leaves//%s/${elsewhere}}
${second} ${owner} make asked its create in ${elsewhere} N s after it was asked, data cloned
${second} ${owner} made in ${elsewhere} N s after it was asked" ]] || fail "its second make at once, of a clone, wrote: $(wrote)"
# A zone that keeps a disk to clone is taken before a nearer one that
# keeps none: the third lands past the zone between.
mkdir -p "${CLOUD}-beside/filled/${far}"
cp "${CLOUD}-beside/filled/${elsewhere}/${kept_filled}" "${CLOUD}-beside/filled/${far}/${kept_filled}"
afresh
third=$(made) || fail "it made no third place at once"
landed "${third}" "${far}" "${clones}" ||
  fail "its third make at once landed in $(<"${places}/${third}/zone"), not cloning in the zone whose disk none had taken"
# With every zone taken, a make fills in the first and asks for no
# clone there.
taken() {
  local now each
  now=$(date +%s)
  for each in us-central1-b us-central1-c "${far}"; do
    printf '%s %s\n' "${each}" "${now}"
  done >"${turns}"
  [[ -z "${1:-}" ]] || printf '%s %s\n' "${zone}" "$((now + $1))" >>"${turns}"
}
taken 0
filled_for "a make here took ${zone}'s filled disk inside the last 40 s"
landed "${left}" "${zone}" "${fills}" || fail "its make with every zone taken left the first zone"
! grep -q '^curl	POST	.*/disks[?]' "${ASKED}" || fail "its make with every zone taken asked for a clone"
# A turn forty seconds old is none, nor is one of a second yet to
# come, as a clock set back leaves: the first zone is cloned in.
for each in -41 1000; do
  taken "${each}"
  afresh
  left=$(made) || fail "it made no place where the first zone's turn was ${each} s from now"
  landed "${left}" "${zone}" "${clones}" || fail "it didn't clone in the first zone, its turn ${each} s from now"
done
# Where the turns can't be read, a make clones as it did before
# makes took turns, and the one after it too.
rm -f "${turns}"
mkdir "${turns}"
for each in first second; do
  afresh
  left=$(made) || fail "it made no ${each} place where the turns couldn't be read"
  landed "${left}" "${zone}" "${clones}" ||
    fail "its ${each} make where the turns couldn't be read didn't clone in the first zone"
done
rmdir "${turns}"
# A zone come to past one out of stock is cloned in where its turn
# is free, and filled in, with no clone asked for, where it isn't.
afresh
left=$(made "OUT_OF=${zone}") || fail "it made no place past a zone out of stock, the next keeping a filled disk"
landed "${left}" "${elsewhere}" "${clones}" || fail "it didn't clone in the zone after one out of stock, its turn free"
rm -f "${turns}"
taken
afresh
left=$(made "OUT_OF=${zone}") || fail "it made no place past a zone out of stock, the next one's turn taken"
landed "${left}" "${elsewhere}" "${fills}" || fail "it didn't fill in the zone after one out of stock, its turn taken"
! grep -qxF -- "curl	POST	${api}/zones/${elsewhere}/disks?prettyPrint=false" "${ASKED}" ||
  fail "it asked for a clone in a zone whose turn was taken"
wrote | grep -qxF -- "${left} ${owner} make fills its data disk of the snapshot, a make here took ${elsewhere}'s filled disk inside the last 40 s" ||
  fail "its make past a zone out of stock, the next one's turn taken, wrote: $(wrote)"
turns_kept=
rm -rf "${CLOUD}-beside/filled/${elsewhere}" "${CLOUD}-beside/filled/${far}"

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
# And where that delete isn't known to have gone, it is asked once
# more when the VM is made.
afresh
left=$(made "OUT_OF=${zone}" CLONE_DELETE_LATER=1 2>/dev/null) ||
  fail "it made no place past a zone out of stock whose clone wasn't ready to delete"
next=$(<"${places}/${left}/zone")
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "it left the clone made in a zone out of stock, its delete refused once"
wrote | grep -qxF -- "${left} ${owner} make left no ${left}-data in ${zone} after all, deleted at its second ask" ||
  fail "its make past a zone out of stock, its clone's delete refused once, wrote: $(wrote)"
rm -f "${CLOUD}-beside/delete-refused"
rm -rf "${CLOUD}-beside/filled/${next}"

# A create refused any other way ends the make, which deletes what
# VM there may be before it asks after the clone: here no VM took
# it, so it is deleted then, with nothing written of a clone that
# may have been left.
afresh
later
if REFUSED=${zone} MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" --lasting 600 >/dev/null 2>"${work}/erred"; then
  fail "it made a place in a zone that refused its create"
fi
date +%s >"${last_make}"
left=$(creates | tail -n 1 | cut -f 4)
listed_at=$(grep -n '^compute	instances	list	' "${ASKED}" | head -n 1 | cut -d : -f 1)
deleted_at=$(grep -n "^curl	DELETE	${at}/disks/${left}-data?prettyPrint=false$" "${ASKED}" | cut -d : -f 1)
[[ -n "${listed_at}" && -n "${deleted_at}" && "${listed_at}" -lt "${deleted_at}" ]] ||
  fail "a make whose create was refused didn't delete its clone after asking after its VM"
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "the cloud still holds the clone of a make whose create was refused"
[[ "$(wrote)" != *"may have left"* && "$(<"${work}/erred")" != *"may still stand"* ]] ||
  fail "a make whose create was refused said its clone may be left: $(wrote)"
# The insert the cloud ended with an error is its refusal, said in
# the cloud's words, and gcloud is asked for no create.
grep -qF -- "${zone}: the cloud failed the create of ${left}: STAND_IN_REFUSAL: Quota 'C3_CPUS' exceeded in ${zone}" \
  "${work}/erred" || fail "a make whose insert the cloud ended with an error said: $(<"${work}/erred")"
! grep -q '^compute	instances	create	' "${ASKED}" || fail "it asked gcloud for a create the cloud had refused by its insert"
# And where the make can't list its VM after the delete, so ends
# saying the VM may still run, the clone is asked after all the same.
afresh
later
if REFUSED=${zone} LIST_REFUSED=1 MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" --lasting 600 >/dev/null 2>"${work}/erred"; then
  fail "it made a place in a zone that refused its create, its VM unlisted"
fi
date +%s >"${last_make}"
left=$(creates | tail -n 1 | cut -f 4)
grep -qF -- "can't be listed after its delete" "${work}/erred" ||
  fail "a make that couldn't list its VM after the delete said: $(<"${work}/erred")"
grep -qxF -- "curl	DELETE	${at}/disks/${left}-data?prettyPrint=false" "${ASKED}" ||
  fail "a make that couldn't list its VM after the delete asked no delete of its clone"
[[ ! -e "${CLOUD}-beside/clones/${left}-data" ]] || fail "the cloud still holds the clone of a make that couldn't list its VM"
# Its folder is kept, as of any make whose VM may still run.
[[ -d "${places}/${left}" ]] || fail "a make that couldn't list its VM after the delete kept no folder of the place"
# And the insert is written there, with the VM's name and zone, for a
# hand to find.
grep -qxE -- "${left} ${zone} operation-insert-[0-9]+" "${places}/${left}/asked" ||
  fail "a make whose folder is kept wrote of its insert: $(<"${places}/${left}/asked")"
rm -rf "${places:?}/${left}"

# Releases each place made here but the first two, which the count
# further down is of, so the places made since don't reach the most.
lets_go() {
  local each
  for each in "${places}"/made-gcp-machine-owner1-*; do
    each=${each##*/}
    [[ "${each}" = "${place}" || "${each}" = "${filled}" ]] ||
      MYCELIUM_ASKER=${owner} "${provider}" release "${each}" >/dev/null ||
      fail "it didn't release ${each}"
  done
}
lets_go

# A create the API refuses outright is asked of gcloud, which makes
# the VM as it always did, and why is said.
by_gcloud="make asks its create by gcloud, the cloud's API answered"
afresh
left=$(made 'API_REFUSES=^POST instances$') || fail "it made no place where the API refused its create"
[[ "$(kinds | grep '^compute' | tr '\n' ',')" = "compute instances create," ]] ||
  fail "its make where the API refused its create outright asked gcloud: $(kinds | tr '\n' ',')"
[[ "$(wrote | sed -n 2p)" = "${left} ${owner} ${by_gcloud} 400 to the create of ${left}: stand-in refusal" ]] ||
  fail "its make where the API refused its create wrote: $(wrote)"
# One the API answers nothing to may have been taken all the same:
# gcloud is asked after the VM first, and for the create where there
# is none.
afresh
left=$(made 'API_SILENT=^POST instances$') || fail "it made no place where the API answered nothing to its create"
[[ "$(kinds | grep '^compute' | tr '\n' ',')" = "compute instances describe,compute instances create," ]] ||
  fail "its make where the API answered nothing to its create asked gcloud: $(kinds | tr '\n' ',')"
unsaid="000 to the create of ${left} (curl: (28) Operation timed out)"
[[ "$(wrote | sed -n 2,3p)" = "${left} ${owner} make asks after its create by gcloud, the cloud's API answered ${unsaid}
${left} ${owner} ${by_gcloud} ${unsaid}" ]] || fail "its make where the API answered nothing to its create wrote: $(wrote)"
# So may one the cloud answers with a fault of its own, where a
# plain refusal made nothing.
afresh
left=$(made 'API_UNAVAILABLE=^POST instances$') || fail "it made no place where the API answered its create with a fault"
[[ "$(kinds | grep '^compute' | tr '\n' ',')" = "compute instances describe,compute instances create," ]] ||
  fail "its make where the API answered its create with a fault asked gcloud: $(kinds | tr '\n' ',')"
# And one it answers that it gave up reading the ask, which says
# nothing of whether the cloud took it.
afresh
left=$(made 'API_REFUSES=^POST instances$' API_REFUSES_AS=408) ||
  fail "it made no place where the API gave up reading its create"
[[ "$(kinds | grep '^compute' | tr '\n' ',')" = "compute instances describe,compute instances create," ]] ||
  fail "its make where the API gave up reading its create asked gcloud: $(kinds | tr '\n' ',')"
# An insert of the name in another zone is none of this zone's: a
# make a first zone was out of stock for, its insert ended so, is
# made by gcloud in the second where the API answers nothing there.
afresh
left=$(made "OUT_OF=${zone}" 'API_SILENT=^POST instances$' "API_IN=${elsewhere}") ||
  fail "it made no place in a second zone whose API answered nothing, the first out of stock by its insert"
[[ "$(<"${places}/${left}/zone")" = "${elsewhere}" ]] ||
  fail "a make the first zone was out of stock for landed in $(<"${places}/${left}/zone")"
[[ "$(kinds | grep '^compute' | tr '\n' ',')" = "compute instances describe,compute instances create," ]] ||
  fail "its make in a second zone whose API answered nothing asked gcloud: $(kinds | tr '\n' ',')"
# And where the cloud took that create, the VM it made is the
# make's: its insert is waited out by gcloud, and no second create
# is asked, which the cloud would refuse for the name.
afresh
left=$(made "TAKEN=${zone}") || fail "it made no place where the cloud took a create and its answer was lost"
! grep -q '^compute	instances	create	' "${ASKED}" ||
  fail "it asked a second create of a VM the cloud had made, its answer lost"
[[ "$(creates | wc -l)" = 1 ]] || fail "the cloud was asked more than one create where its answer was lost"
[[ "$(<"${places}/${left}/zone")" = "${zone}" && "$(<"${places}/${left}/id")" =~ ^[0-9]+$ ]] ||
  fail "it kept no place of the VM the cloud made, its answer lost"
# Where it took the create and gcloud's ask after the VM is itself
# refused, gcloud's create is refused for the name, and the VM is
# asked after once more: it is the make's still, not deleted.
afresh
left=$(made "TAKEN=${zone}" DESCRIBE_REFUSED_ONCE=1) ||
  fail "it made no place where the cloud took a create and the first ask after its VM was refused"
[[ "$(kinds | grep '^compute' | tr '\n' ',')" = "compute instances describe,compute instances create,compute instances describe,compute operations list,compute operations describe," ]] ||
  fail "its make whose VM was asked after twice asked gcloud: $(kinds | tr '\n' ',')"
[[ -e "${CLOUD}/${left}" && "$(<"${places}/${left}/zone")" = "${zone}" ]] ||
  fail "it kept no place of a VM the cloud made, gcloud's create refused for its name"
rm -f "${CLOUD}-beside/describe-refused"
# One the stand-in cloud is slow to make is the make's by the API
# as well, its insert waited out.
afresh
left=$(made "SLOW=${zone}") || fail "it made no place of a create the cloud was slow to make"
! grep -q '^compute	' "${ASKED}" ||
  fail "it asked gcloud of a create the cloud was slow to make: $(kinds | tr '\n' ',')"
# One the cloud took and then ended with an error is the create's
# refusal, said so, and asked for no second time.
afresh
later
if TAKEN=${zone} LATE_ERRED=${zone} MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" --lasting 600 \
  >/dev/null 2>"${work}/erred"; then
  fail "it made a place of a create the cloud took, its answer lost, and ended with an error"
fi
date +%s >"${last_make}"
grep -q 'last said DONE.*QUOTA_EXCEEDED' "${work}/erred" ||
  fail "a make whose create the cloud took and ended with an error said: $(<"${work}/erred")"
! grep -q '^compute	instances	create	' "${ASKED}" ||
  fail "it asked a second create of one the cloud took and ended with an error"
# In a second zone too: the first zone's answer, out of stock, is
# not read again as this one's, which would send the make on to a
# third.
afresh
later
if OUT_OF=${zone} TAKEN=${elsewhere} LATE_ERRED=${elsewhere} MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" \
  --lasting 600 >/dev/null 2>"${work}/erred"; then
  fail "it made a place past a second zone whose create the cloud took and ended with an error"
fi
date +%s >"${last_make}"
grep -q 'last said DONE.*QUOTA_EXCEEDED' "${work}/erred" ||
  fail "a make whose create a second zone took and ended with an error said: $(<"${work}/erred")"
! creates | grep -q -- "	--zone=us-central1-c	" ||
  fail "it read the first zone's answer as the second's, and asked a third for a create"
# An insert that says no id of the VM it made is asked for it, not
# read as no VM.
afresh
left=$(made INSERT_UNTARGETED=1) || fail "it made no place where the insert said no id of its VM"
[[ "$(kinds | grep '^compute' | tr '\n' ',')" = "compute instances describe," && "$(<"${places}/${left}/id")" =~ ^[0-9]+$ ]] ||
  fail "its make whose insert said no id kept $(<"${places}/${left}/id"), asking gcloud: $(kinds | tr '\n' ',')"
# A wait the API refuses is gcloud's too, with the insert already
# asked: no create is asked again.
afresh
left=$(made 'API_REFUSES=^POST operations/operation-insert-') ||
  fail "it made no place where the API refused the wait on its create"
! grep -q '^compute	instances	create	' "${ASKED}" ||
  fail "it asked a second create where the API refused the wait on its first"
[[ "$(creates | wc -l)" = 1 ]] || fail "the cloud was asked more than one create where the wait was refused"
[[ "$(wrote | sed -n 2p)" = "${left} ${owner} make waits its create out by gcloud, the cloud's API answered 400 to the wait on the create of ${left}" ]] ||
  fail "its make where the API refused the wait on its create wrote: $(wrote)"
# And where gcloud finds no VM to wait on either, the cloud having
# ended the insert with an error, the make's refusal says the wait
# that wasn't had.
afresh
later
if REFUSED=${zone} API_REFUSES='^POST operations/operation-insert-' MYCELIUM_ASKER=${owner} "${provider}" make \
  "${shape}" --lasting 600 >/dev/null 2>"${work}/erred"; then
  fail "it made a place of an insert the cloud ended with an error, its wait refused"
fi
date +%s >"${last_make}"
grep -qE -- "'s insert operation-insert-[0-9]+ was waited on by neither road: the cloud's API answered 400 to the wait on the create of " \
  "${work}/erred" || fail "a make whose insert's wait was refused, its VM never made, said: $(<"${work}/erred")"
# An insert the cloud hasn't ended by the seconds a make waits on it,
# four for a provider whose makes have twenty for the cloud, is the
# make's answer, its VM's disks said as made of what was asked: as a
# fill of a room's data disk runs minutes on, the make answers in
# seconds, the VM standing, and keeps the insert for the first link.
# The create's ask is given no more than the make has, and the wait
# no more than those four.
afresh
later
began=${SECONDS}
said=$(INSERT_RUNS=1 API_SLOW='^POST instances$' MYCELIUM_ASKER=${owner} "${hurried}" make "${shape}" \
  --lasting 600 2>"${work}/erred") || fail "it made no place of an insert running past its wait: $(<"${work}/erred")"
date +%s >"${last_make}"
((SECONDS - began < 12)) || fail "its make answered $((SECONDS - began)) s on, waiting on an insert it has four for"
running=$(jq -r .place <<<"${said}")
[[ -f "${CLOUD}/${running}" ]] || fail "a make whose insert ran on left no VM"
grep -qxE 'operation-insert-[0-9]+' "${places}/${running}/insert" ||
  fail "a make whose insert ran on kept no insert for its link: $(cat "${places}/${running}/insert" 2>&1)"
[[ "$(wrote | tail -n 1)" = "${running} ${owner} made in $(<"${places}/${running}/zone") N s after it was asked, its insert running still" ]] ||
  fail "a make whose insert ran on wrote: $(wrote)"
grep -qxE 'POST instances ([1-9]|1[0-9]|20)' "${ASKED}.within" ||
  fail "its create's ask was given more than the twenty seconds its make has: $(<"${ASKED}.within")"
grep -q '^POST operations/operation-insert-' "${ASKED}.within" || fail "it waited on no insert: $(<"${ASKED}.within")"
! grep '^POST operations/operation-insert-' "${ASKED}.within" | grep -qvE ' [1-4]$' ||
  fail "its wait on its insert was given more than four seconds: $(<"${ASKED}.within")"
# Its first link waits on that insert, three seconds for this provider,
# and asks its host key as of a VM made once those are out, the
# insert kept for the next.
afresh
"${hurried}" link --realm work "${running}" </dev/null >/dev/null 2>"${work}/linked" || true
grep -q "^compute	operations	describe	$(<"${places}/${running}/insert")" "${ASKED}" ||
  fail "a first link didn't ask after the insert its make left running: $(kinds | tr '\n' ',')"
grep -q '^compute	instances	get-guest-attributes' "${ASKED}" ||
  fail "a first link whose insert ran on asked no host key once its wait was out: $(<"${work}/linked")"
[[ -s "${places}/${running}/insert" ]] || fail "a first link took away an insert it read as running"
# One that reads it done takes it from the place, and links as to a
# VM a make waited out: as of a link still to read the host key, the
# last one's master ended and its key unwritten, since a key read means
# a VM booted and its insert asks no more.
rm -f "${state}/ssh/"* "${places}/${running}/known_hosts"
op=$(<"${places}/${running}/insert")
jq -c '.status = "DONE"' "${CLOUD}-beside/operations/${op}" >"${work}/op"
mv "${work}/op" "${CLOUD}-beside/operations/${op}"
"${hurried}" link --realm work "${running}" </dev/null >/dev/null 2>"${work}/linked" || true
[[ ! -e "${places}/${running}/insert" ]] || fail "a first link that read its insert done kept it"
! grep -q '^mycelium-gone:' "${work}/linked" || fail "a link whose insert ended done said: $(<"${work}/linked")"
# And one the cloud ended with an error, as a zone out of stock is
# said minutes into a fill, is said gone, in mycelium's words, so its
# node releases it.
afresh
later
said=$(INSERT_RUNS=1 MYCELIUM_ASKER=${owner} "${hurried}" make "${shape}" --lasting 600 2>"${work}/erred") ||
  fail "it made no place of an insert running past its wait: $(<"${work}/erred")"
date +%s >"${last_make}"
running=$(jq -r .place <<<"${said}")
op=$(<"${places}/${running}/insert")
jq -c '.status = "DONE" | .error = {errors: [{code: "ZONE_RESOURCE_POOL_EXHAUSTED", message: "out"}]}' \
  "${CLOUD}-beside/operations/${op}" >"${work}/op"
mv "${work}/op" "${CLOUD}-beside/operations/${op}"
if "${hurried}" link --realm work "${running}" </dev/null >/dev/null 2>"${work}/linked"; then
  fail "a link whose insert ended with an error linked"
fi
[[ "$(<"${work}/linked")" = "mycelium-gone: ${running}'s insert ${op} ended with ZONE_RESOURCE_POOL_EXHAUSTED, so its VM was never made" ]] ||
  fail "a link whose insert ended with an error said: $(<"${work}/linked")"
! grep -q '^compute	instances	get-guest-attributes' "${ASKED}" ||
  fail "a link whose insert ended with an error asked its host key"
# An insert running past that wait whose VM the cloud doesn't say
# whole, its disks not read, is waited on to the make's own end and
# no longer, as every insert was: the waits two seconds less than
# the twenty, the create's answer taking those, the make fails
# saying the insert was not read, and its VM is deleted.
afresh
later
began=${SECONDS}
if INSERT_RUNS=1 API_SLOW='^POST instances$' API_REFUSES='^GET disks/' MYCELIUM_ASKER=${owner} "${hurried}" \
  make "${shape}" --lasting 600 >/dev/null 2>"${work}/erred"; then
  fail "it made a place of an insert the cloud never ended, its disks not said"
fi
date +%s >"${last_make}"
((SECONDS - began < 90)) || fail "it waited $((SECONDS - began)) s on an insert its make has twenty for"
left=$(creates | tail -n 1 | cut -f 4)
grep -qE -- "${left}'s insert operation-insert-[0-9]+ was last said unread: the cloud's API said no end of the create of ${left}" \
  "${work}/erred" || fail "a make whose insert never ended said: $(<"${work}/erred")"
grep -qxE 'POST instances ([1-9]|1[0-9]|20)' "${ASKED}.within" ||
  fail "its create's ask was given more than the twenty seconds its make has: $(<"${ASKED}.within")"
grep -q '^POST operations/operation-insert-' "${ASKED}.within" || fail "it waited on no insert: $(<"${ASKED}.within")"
! grep '^POST operations/operation-insert-' "${ASKED}.within" | grep -qvE ' ([1-9]|1[0-8])$' ||
  fail "a wait on its insert was given more than its make had left, eighteen seconds: $(<"${ASKED}.within")"
[[ ! -e "${CLOUD}/${left}" ]] || fail "a make whose insert never ended left its VM"
# Words the API's create holds no translation of are gcloud's to
# ask: a provider whose make says one more is made by gcloud, and
# which word is said.
afresh
maker=${wordy}
left=$(made) || fail "it made no place of words the API's create isn't made of"
maker=${provider}
! grep -qxF -- "${create_asked}" "${ASKED}" || fail "it asked the API for a create of words it holds no translation of"
[[ "$(wrote | grep 'by gcloud')" = "${left} ${owner} make asks its create by gcloud, the API's create isn't made of its words (no translation of can-ip-forward)" ]] ||
  fail "its make of words the API's create isn't made of wrote: $(wrote)"
created_with --can-ip-forward "${left}" || fail "gcloud wasn't asked for the create with the word the API's isn't made of"
# The person's machine and a room are made by the API as an agent's
# is, each as its words say it: standard, labelled whose it is, with
# its words in its metadata.
afresh
later
said=$(MYCELIUM_ASKER=person "${provider}" make c3-standard-22 --lasting 600) ||
  fail "it made nothing for the person by the API"
date +%s >"${last_make}"
owned=$(jq -r .place <<<"${said}")
! grep -q '^compute	instances	create	' "${ASKED}" || fail "it asked gcloud for the create of the person's machine"
created_with --provisioning-model=STANDARD "${owned}" || fail "the person's machine wasn't made standard by the API"
created_with --labels=owner=somebody,cell=gcp-provider,mycelium-machine=joel "${owned}" ||
  fail "the person's machine wasn't labelled his by the API"
jq -e 'map({(.key): .value}) | add | .["room-kept"] == "the-persons-own"' "${CLOUD}-beside/${owned}.metadata" >/dev/null ||
  fail "the person's machine wasn't said kept in its metadata: $(<"${CLOUD}-beside/${owned}.metadata")"
MYCELIUM_ASKER=person "${provider}" release "${owned}" >/dev/null || fail "it didn't release the person's machine"
afresh
later
mkdir -p "${XDG_STATE_HOME}/mycelium"
said=$(MYCELIUM_ASKER=Roomy "${provider}" make c3-standard-22-room --lasting 259200 --no-seats spare --builder) ||
  fail "it made no room by the API"
date +%s >"${last_make}"
room=$(jq -r .place <<<"${said}")
! grep -q '^compute	instances	create	' "${ASKED}" || fail "it asked gcloud for the create of a room"
created_with --labels=owner=somebody,cell=gcp-provider,mycelium-machine=room "${room}" ||
  fail "the room wasn't labelled a room by the API"
jq -e 'map({(.key): .value}) | add
  | .["room-wake"] == "off" and .["room-no-seats"] == "spare" and .["room-builder"] == "yes"' \
  "${CLOUD}-beside/${room}.metadata" >/dev/null ||
  fail "the room's words weren't in its metadata: $(<"${CLOUD}-beside/${room}.metadata")"
MYCELIUM_ASKER=Roomy "${provider}" release "${room}" >/dev/null || fail "it didn't release the room"

# The count below is of the first two places made, so each made since
# is released.
lets_go

# Where the places alone reach the most, the list the make counts by
# rides the image's curl, with the snapshot and the zones' filled
# disks, with make's lock not held, and is kept. 42 places beside the
# two made: the most, so a make is refused.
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
[[ "$(kinds)" = "${reads}
curl GET" && "$(sed -n 4p "${ASKED}")" = "$(list_of "${zone}")" && "$(<"${ASKED}.calls")" = 7 ]] ||
  fail "its make at the most asked more, or less, than a token and one curl of its reads and the list: $(kinds | tr '\n' ',')"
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
# both, in the one curl, and the filled disks read after the lists in
# it are each its zone's still: the make clones its own zone's.
printf 'made-up-zone-b\n' >"${places}/made-gcp-machine-full-1/zone"
: >"${CLOUD}-beside/${filled}.stopped"
afresh
roomed=$(made) || fail "it made no place at the most with a VM the API listed as stopped"
[[ "$(sed -n 2p "${ASKED}")" = "${image_read}" && "$(sed -n 1p "${ASKED}.calls")" = 8 &&
  "$(sed -n 4,5p "${ASKED}" | sort)" = "$({
    list_of "${zone}"
    list_of made-up-zone-b
  } | sort)" ]] ||
  fail "its make with places in two zones didn't ask the image and both lists in one curl"
! listed_by_gcloud || fail "its make with a stopped VM asked gcloud for a list"
[[ "$(wrote)" = "${roomed} ${owner} make asked its create in ${zone} N s after it was asked, list fresh, data cloned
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
${roomed} ${owner} make asked its create in ${zone} N s after it was asked, list fresh by gcloud, data cloned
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

# A provider not told to clone fills of the snapshot and asks for no
# filled disk; one kept from when it was told to is no make's to
# clone any longer, and is deleted where read, so being told no
# longer ends what the disks cost.
[[ -f "${CLOUD}-beside/filled/${zone}/${kept_filled}" ]] || fail "the case kept no filled disk for a provider not told to clone to find"
afresh
maker=${filling}
left=$(made) || fail "a provider not told to clone made no place"
maker=${provider}
! grep -q '^curl	POST	.*/disks[?]' "${ASKED}" || fail "a provider not told to clone asked for a clone, or a filled disk"
created_with "${fills}" "${left}" || fail "a provider not told to clone didn't fill its data disk of the snapshot"
[[ ! -e "${CLOUD}-beside/filled/${zone}/${kept_filled}" ]] || fail "a provider not told to clone left a filled disk it read"
[[ "$(wrote)" = "${left} ${owner} make asked its create in ${zone} N s after it was asked
${left} ${owner} ${deletes}, ${kept_filled} in ${zone}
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
