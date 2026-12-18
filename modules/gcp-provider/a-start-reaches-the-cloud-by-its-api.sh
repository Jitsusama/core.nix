# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# The check a-start-reaches-the-cloud-by-its-api: a gcp-provider built
# with a program that says the agents' account's token asks Compute
# Engine's API, through stand-in-curl.sh and stand-in-api-token.sh,
# and starts no gcloud where the API answers; stand-in-gcloud.sh is the
# cloud behind both, and is asked itself only where the API road is
# left.
#
# Long because each start here is judged against the place, the lists
# kept beside it and the cloud the verbs before it left, and a second
# file would make that place and cloud over again with the same
# helpers.
#
# - A start asks for one token, reads the VM, its boot disk and its
#   boot's word by three GETs, asks the start by one POST and waits its
#   operation out, for as long as the cloud says it still runs: no
#   gcloud is started, and nothing but the token and the three reads
#   comes before the start. Its place is marked and its `start asked`
#   written before the cloud hears, how long after the ask the cloud
#   heard is written down, and the place keeps its end and the second
#   it started.
# - A start is said, to its node and in `stops`, only once the VM's
#   boot says another word than the one read before the start, read
#   again until it does; a boot that says none within its bound still
#   has its start said, and `stops` says the boot said no new word. A
#   VM whose word wasn't read before, or is unchanged since a boot that
#   said none, is not waited for, the word is read of gcloud alone once
#   the API fails it, a read that hangs is cut off, and a start a stop
#   overtook as it waited says nothing after the stop.
# - An answer said on many lines is read as one said on one.
# - Each guard holds on what the API said: a VM running, one made again
#   under the name, a boot disk of another id or detached since, and a
#   swapped disk no record names are refused before any start is asked;
#   a disk the place adopted starts, read by its own name, and is
#   refused once attached again; at the most nothing is started.
# - Where the places alone reach the most, the list a start counts by
#   is asked of the API beside its three reads, in the one curl, of its
#   own zone, though no place short of its end keeps it, and each one
#   does, of gcloud not at all, with make's lock let go, and kept; one
#   place short of the most none is asked. A start within ten
#   minutes of a kept list counts by it and asks none before its
#   start, says how old it was, and asks a fresh one behind its wait,
#   its place's mark closed to the asking, what a verb cut off left
#   beside the places hours ago going then; a stop asks one once its
#   VM has stopped. A kept list that finds no room refuses nothing: a
#   fresh one is asked and the places counted again, so a VM stopped
#   since by another hand leaves room, and one the provider started
#   since, which the kept list says is stopped, still counts; the fold
#   is judged after such a recount, so a place another asker made in
#   it meanwhile refuses the start. A list
#   older than ten minutes, torn or of a second to come is read by no
#   start, and is replaced, one of a second to come going as it is
#   read. A list the API gives in part, of one zone
#   of two, with no body, without the VM the start read or not at all
#   is gcloud's, before the count or at the recount, a line in `stops`
#   saying why and the line of how long the cloud took to hear saying
#   `list fresh by gcloud`, and the start still goes by the API. A make counts by a fresh
#   list always.
# - Where no token is said, what is said is no token, of too few
#   letters or of one no token holds, the API takes it for none, or the
#   reads are answered 503 or not at all, the start goes by gcloud as
#   it stood, and a line in `stops` says why, with what curl said and
#   without a long word the token program let slip. So does one whose
#   start the API never answered or refused, or whose wait it refused,
#   once its asking is written down and with nothing read again; one
#   the cloud heard and never answered is started once. A start whose
#   operation ended with an error is the cloud's refusal: gcloud isn't
#   asked to start it, and it is written down as failed.
# - A stop reads, labels and stops by the API too, the system's label
#   laid before the stop is asked and one already there replaced; where
#   the API won't take the label gcloud lays it, still before the stop,
#   and where no token is said, or the API refuses the stop, never
#   answers it or refuses its wait, the stop goes by gcloud, with a
#   line in `stops` saying why. A stop whose operation ended with an
#   error isn't asked of gcloud.
# - A provider built with no token program says nothing of the API.
# - The token is written nowhere under the folders the provider and
#   the stand-ins write in.
#
#   bash a-start-reaches-the-cloud-by-its-api.sh PROVIDER PLAIN-PROVIDER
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
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-start-reaches-the-cloud-by-its-api: %s\n--- stops holds:\n' "$1" >&2
  cat "${stops}" >&2
  printf -- '--- the token program, curl, gcloud and ssh were asked:\n' >&2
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

# What `stops` holds past the lines counted, its times left off.
wrote() {
  tail -n +"$((lines + 1))" "${stops}" | sed -E 's/^[0-9-]+T[0-9:]+Z //'
}

# Whether gcloud was asked for the words $1 after `compute instances`.
by_gcloud() {
  grep -q "^compute	instances	$1	" "${ASKED}"
}

# The lines of $ASKED that are a call of curl's, gcloud's or the token
# program's, their kinds alone: what a stop's own run asks of ssh is
# not the verb's.
kinds() {
  grep -E '^(token|curl|compute)	' "${ASKED}" | cut -f 1,2 | tr '\t' ' '
}

owner=Owner-1
shape=c3-standard-4-spot
said=$(MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" --lasting 600) || fail "it made no place"
place=$(jq -r .place <<<"${said}")
zone=$(<"${places}/${place}/zone")
at=https://compute.googleapis.com/compute/v1/projects/made-up-project/zones/${zone}
account=maker@made-up-project.iam.gserviceaccount.com
token_asked="token	auth	print-access-token	--impersonate-service-account=${account}"
vm_read="curl	GET	${at}/instances/${place}?prettyPrint=false&fields=id,status,disks(source),scheduling/maxRunDuration,labels,labelFingerprint"
disk_read="curl	GET	${at}/disks/${place}?prettyPrint=false&fields=id,lastAttachTimestamp,lastDetachTimestamp"
start_asked="curl	POST	${at}/instances/${place}/start?prettyPrint=false"
boot_read="curl	GET	${at}/instances/${place}/getGuestAttributes?prettyPrint=false&variableKey=room%2Fboot"
# How many times the boot's word was read, of the API or of gcloud.
boot_reads() {
  {
    grep -xF -- "${boot_read}" "${ASKED}" || true
    grep "^compute	instances	get-guest-attributes	${place}	" "${ASKED}" | grep -F -- --query-path=room/boot || true
  } | wc -l
}

# A stop by the API: the VM and its disk read, the label laid, and then
# the stop asked with its local disks dropped and waited out.
system=/nix/store/0123456789abcdfghijklmnpqrsvwxyz-nixos-system-stand-in-26.11
other=/nix/store/zyxwvsrqpnmlkjihgfdcba9876543210-nixos-system-stand-in-27.05
afresh
FAR_ANSWERS=${system} MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} by the API"
[[ -e "${CLOUD}-beside/${place}.stopped" ]] || fail "its stop by the API left the VM running"
[[ "$(sed -n 1,3p "${ASKED}")" = "${token_asked}
${vm_read}
${disk_read}" ]] || fail "its stop didn't open with one token and the two reads"
! by_gcloud stop || fail "its stop by the API asked gcloud to stop the VM too"
! by_gcloud add-labels || fail "its stop by the API asked gcloud to label the VM"
stopped_at=$(grep -n "^curl	POST	${at}/instances/${place}/stop?discardLocalSsd=true&prettyPrint=false$" "${ASKED}" | cut -d : -f 1)
labelled_at=$(grep -n "^curl	POST	${at}/instances/${place}/setLabels?prettyPrint=false$" "${ASKED}" | cut -d : -f 1)
[[ -n "${stopped_at}" && -n "${labelled_at}" && "${labelled_at}" -lt "${stopped_at}" ]] ||
  fail "its stop by the API didn't lay the label and then ask the stop, local disks dropped"
# The label the VM carries for the system it stopped on: the last laid.
label() {
  grep '^mycelium-stopped-system=' "${CLOUD}-beside/${place}.labels" | tail -n 1
}
[[ "$(label)" = mycelium-stopped-system=0123456789abcdfghijklmnpqrsvwxyz ]] ||
  fail "its stop by the API laid no label of the system it read: $(tr '\n' ' ' <"${CLOUD}-beside/${place}.labels")"
[[ "$(wrote)" = "${place} ${owner} stopped on ${system}" ]] ||
  fail "its stop by the API wrote: $(wrote)"

# A stop on another system than the last replaces the label, by the
# API still.
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} for a second stop"
afresh
FAR_ANSWERS=${other} MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
  fail "it didn't stop ${place} by the API on another system"
! grep -q '^compute	' "${ASKED}" || fail "its stop on another system asked gcloud"
[[ "$(label)" = mycelium-stopped-system=zyxwvsrqpnmlkjihgfdcba9876543210 ]] ||
  fail "its stop on another system left the label $(label)"
[[ "$(wrote)" = "${place} ${owner} stopped on ${other}" ]] ||
  fail "its stop on another system wrote: $(wrote)"

# A start by the API: one token, the three reads, the start and its
# operation waited out twice, the cloud saying first that it still runs,
# and the boot's word read again, which its new boot says at once.
afresh
export OP_RUNS_ONCE=${work}/ran-once
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} by the API"
unset OP_RUNS_ONCE
[[ ! -e "${CLOUD}-beside/${place}.stopped" ]] || fail "its start by the API left the VM stopped"
waited=$(tail -n 2 "${ASKED}" | head -n 1)
[[ "${waited}" = "curl	POST	${at}/operations/operation-start-"*"/wait?prettyPrint=false" ]] ||
  fail "its start by the API didn't wait for its operation before it read the boot's word"
[[ "$(<"${ASKED}")" = "${token_asked}
${vm_read}
${disk_read}
${boot_read}
${start_asked}
${waited}
${waited}
${boot_read}" ]] || fail "its start asked for more, or less, than one token, the three reads, the start, its operation's end, asked twice, and the boot's word"
[[ "$(sort -u "${ASKED}.cloud" | grep '^start of a place')" = "start of a place its start holds
start of a place marked
start of a place written down" ]] ||
  fail "the cloud heard its start by the API before the place was marked, its mark held and its asking written down"
[[ "$(wrote | sed -E 's/ -?[0-9]+\.[0-9]{3} s / N s /')" = "${place} ${owner} start asked
${place} ${owner} start heard by the cloud N s after it was asked
${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start by the API wrote: $(wrote)"
started=$(<"${places}/${place}/started")
[[ "$(<"${places}/${place}/ends")" = "$((started + 600))" ]] ||
  fail "its start by the API kept $(<"${places}/${place}/ends") for its end, not the run the API said past ${started}"
[[ ! -e "${places}/${place}/starting" && ! -e "${places}/${place}/stopped" ]] ||
  fail "its start by the API left the place marked as being started, or as stopped"

# An API that says every body on many lines, as it says its refusal of
# a token, is read all the same.
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
afresh
API_PRETTY=1 MYCELIUM_ASKER=${owner} "${provider}" start "${place}" ||
  fail "it didn't start ${place} by an API saying its bodies on many lines"
! grep -q '^compute	' "${ASKED}" || fail "it asked gcloud where the API said its bodies on many lines"

# A boot not yet said holds the start, to its node and in `stops`,
# until the new boot says it answers: the cloud says the word of the
# boot before for two reads after the start, and the node, a stand-in
# writing down how many times the word was read when it heard, hears
# the start only after the third.
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} before a late boot"
mkdir -p "${work}/node"
{
  printf '#!%s\n' "${BASH}"
  cat <<'NODE'
printf "%s %s\n" "${*: -1}" "$(grep -c getGuestAttributes "${ASKED}")" >>"${ASKED}.node"
NODE
} >"${work}/node/mycelium"
chmod +x "${work}/node/mycelium"
afresh
PATH=${work}/node:${PATH} BOOT_LATE=2 MYCELIUM_ASKER=${owner} "${provider}" start "${place}" ||
  fail "it didn't start ${place} whose boot said it answers late"
[[ "$(boot_reads)" = 4 ]] ||
  fail "its start read the boot's word $(boot_reads) times, not once before the start and three times after"
[[ "$(<"${ASKED}.node")" = "started 4" ]] ||
  fail "its node heard the start before the new boot said it answers: $(<"${ASKED}.node")"
[[ "$(wrote | sed -E 's/ -?[0-9]+\.[0-9]{3} s / N s /' | tail -n 2)" = "${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start whose boot answered late wrote: $(wrote)"
rm -f "${ASKED}.node"

# A boot that never says it answers holds the start no longer than its
# bound, eight seconds here: the start is said all the same, since its
# VM runs, and `stops` says the boot said nothing.
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} before a silent boot"
afresh
began=$(date +%s)
BOOT_LATE=99 MYCELIUM_ASKER=${owner} "${provider}" start "${place}" ||
  fail "it didn't say ${place} started though its boot said nothing"
held=$(($(date +%s) - began))
((held < 20)) || fail "its start held ${held} s for a boot that said nothing, past its bound"
(($(boot_reads) >= 3)) || fail "its start read the boot's word only $(boot_reads) times in its bound"
silent="boot said no new word within 8 s of the start being asked"
[[ "$(wrote | tail -n 2)" = "${place} ${owner} ${silent}
${place} ${owner} started" ]] || fail "its start whose boot said nothing wrote: $(wrote)"

# Its next start, the word still the one that wait went past, isn't
# waited for, as a VM rolled back to a system from before the word
# would hold every start to the bound.
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
  fail "it didn't stop ${place} after a silent boot"
afresh
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" ||
  fail "it didn't start ${place} after a silent boot"
[[ "$(boot_reads)" = 1 ]] ||
  fail "its start after a silent boot read the word $(boot_reads) times, not once before the start"
unchanged="boot not waited for, its word is unchanged since a boot that said none"
[[ "$(wrote | tail -n 2)" = "${place} ${owner} ${unchanged}
${place} ${owner} started" ]] || fail "its start after a silent boot wrote: $(wrote)"

# A VM that said no boot's word before the start, as one whose disk
# holds an image from before the word, isn't waited for: no word read
# after could be told from the boot before's, and one that never comes
# would hold each start to its bound.
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
  fail "it didn't stop ${place} before an older image"
afresh
BOOT_UNSAID=1 MYCELIUM_ASKER=${owner} "${provider}" start "${place}" ||
  fail "it didn't start ${place}, whose boot says no word"
[[ "$(boot_reads)" = 1 ]] ||
  fail "its start read the boot's word $(boot_reads) times, not once before the start alone"
unread="boot not waited for, no word of it was read before the start"
[[ "$(wrote | tail -n 2)" = "${place} ${owner} ${unread}
${place} ${owner} started" ]] || fail "its start whose boot says no word wrote: $(wrote)"

# Where the API answers the VM and its disk but not the boot's word,
# the word is read of gcloud, before the start and after it, and the
# API isn't asked it again.
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
  fail "it didn't stop ${place} before a lost word"
afresh
API_UNAVAILABLE='/getGuestAttributes$' BOOT_LATE=1 MYCELIUM_ASKER=${owner} \
  "${provider}" start "${place}" ||
  fail "it didn't start ${place} whose boot's word the API didn't answer"
! by_gcloud start ||
  fail "it asked gcloud for the start where the API answered all but the boot's word"
(($(grep -c "^compute	instances	get-guest-attributes	${place}	" "${ASKED}") >= 3)) ||
  fail "its start didn't read the boot's word of gcloud before the start and until a new one"
[[ "$(grep -c "^curl	GET	.*/getGuestAttributes?" "${ASKED}")" = 1 ]] ||
  fail "its start asked the API for the boot's word again after it failed: $(kinds)"
# Each by the provider's gcloud, which names the account it acts as, as
# a room's gcloud behind sudo drops the variable that would say it.
! grep -qvx 'boot read as	word' <(grep '^boot read as' "${ASKED}") ||
  fail "its start read the boot's word of gcloud without naming its account"
lost=$(wrote | sed -E 's/ -?[0-9]+\.[0-9]{3} s / N s /' | tail -n 2)
[[ "${lost}" = "${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start whose boot's word the API lost wrote: $(wrote)"

# A read of the word that hangs is cut off at its bound, two seconds
# here, so the start still gives the boot up at the end of its wait.
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
  fail "it didn't stop ${place} before a hanging read"
afresh
began=$(date +%s)
API_UNAVAILABLE='/getGuestAttributes$' BOOT_HANGS=1 MYCELIUM_ASKER=${owner} \
  "${provider}" start "${place}" ||
  fail "it didn't start ${place} whose boot's word hung"
held=$(($(date +%s) - began))
((held < 20)) || fail "its start held ${held} s for reads of the word that hung, past their bound"
[[ "$(wrote | tail -n 2)" = "${place} ${owner} ${silent}
${place} ${owner} started" ]] || fail "its start whose boot's word hung wrote: $(wrote)"

# A stop, or a stop and another start, asked while the boot is waited
# for has said its own word to the node, so the start, overtaken, stops
# waiting and says none after it; the start that overtook it is said
# once. $1 says what overtakes it.
overtaken() {
  local by=$1 starting heard want=1
  [[ "${by}" != "a stop" ]] || want=0
  MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
    fail "it didn't stop ${place} before a start overtaken by ${by}"
  afresh
  # The count of reads the stand-in cloud begins at a start, gone
  # until this one begins it, so a read counted is one after the start.
  rm -f "${CLOUD}-beside/${place}.boot-reads"
  PATH=${work}/node:${PATH} BOOT_LATE=99 MYCELIUM_ASKER=${owner} \
    "${provider}" start "${place}" 2>/dev/null &
  starting=$!
  for _ in {1..100}; do
    [[ ! -s "${CLOUD}-beside/${place}.boot-reads" ]] || break
    sleep 0.1
  done
  [[ -s "${CLOUD}-beside/${place}.boot-reads" ]] ||
    fail "its start never began to wait for the boot"
  PATH=${work}/node:${PATH} MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
    fail "it didn't stop ${place} while its boot was waited for"
  if [[ "${by}" = "a stop and a start" ]]; then
    PATH=${work}/node:${PATH} MYCELIUM_ASKER=${owner} "${provider}" start "${place}" ||
      fail "it didn't start ${place} again while its first start waited for the boot"
  fi
  if wait "${starting}"; then
    fail "its start said ${place} started though ${by} overtook it"
  fi
  heard=$(grep -c '^started ' "${ASKED}.node" 2>/dev/null) || true
  [[ "${heard:-0}" = "${want}" ]] ||
    fail "its node heard ${heard:-no} starts where ${by} overtook one: $(cat "${ASKED}.node")"
  [[ "$(wrote | grep -c " start overtaken while its boot was waited for$")" = 1 ]] ||
    fail "its start overtaken by ${by} wrote: $(wrote)"
  rm -f "${ASKED}.node"
}
overtaken "a stop"
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" ||
  fail "it didn't start ${place} after an overtaken start"
overtaken "a stop and a start"

# Each refusal asks for no start, of the API or of gcloud, and is
# written down once as $1, the start asked with the words after it.
refused() {
  local why=$1
  shift
  afresh
  if env "$@" MYCELIUM_ASKER="${owner}" "${provider}" start "${place}" 2>/dev/null; then
    fail "it started ${place}, which it refuses: ${why}"
  fi
  ! grep -q "^curl	POST	" "${ASKED}" || fail "it asked the API for something though it refuses: ${why}"
  ! by_gcloud start || fail "it asked gcloud for a start though it refuses: ${why}"
  [[ "$(wrote)" = "${place} ${owner} start refused, ${why}" ]] ||
    fail "its refusal (${why}) wrote: $(wrote)"
  [[ ! -e "${places}/${place}/starting" ]] || fail "its refusal (${why}) left the place marked as being started"
}
# Running, it needs no start.
refused RUNNING
[[ "$(kinds)" = "token auth
curl GET
curl GET
curl GET" ]] || fail "its refusal of a running VM asked more than a token and the three reads"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
refused "not the VM made here" INSTANCE_ID=1
refused "not the VM made here" DISK_ID=77
refused "not the VM made here" DETACHED_AT=2026-12-08T08:30:00.000-08:00
[[ "$(kinds)" = "token auth
curl GET
curl GET
curl GET" ]] || fail "its refusal of a disk detached since asked more than a token and the three reads"

# A swapped disk no record names is refused; adopted, it starts, read
# by its own name; attached again since, it is refused.
image=4485624313914713517
first_attach=2026-12-08T08:31:00.000-08:00
new=${place}-b1
plant() {
  jq -n --arg id 5550001 --arg vm "${place}" --arg zone "${zone}" --arg image "${image}" \
    --arg room "${place##*-}" --arg when "$1" \
    '{id: $id, zone: "projects/p/zones/\($zone)", sourceImageId: $image,
      users: ["projects/p/zones/\($zone)/instances/\($vm)"],
      labels: {purpose: "boot-swap", room: $room}, lastAttachTimestamp: $when}' \
    >"${CLOUD}-beside/disks/${new}"
  printf '%s\n' "${new}" >"${CLOUD}-beside/${place}.boot"
}
plant "${first_attach}"
refused "not the VM made here"
MYCELIUM_ASKER=${owner} "${provider}" adopt-boot "${place}" 5550001 >/dev/null ||
  fail "it refused the swapped disk its asker adopts"
afresh
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} on the disk it adopted"
[[ "$(sed -n 3p "${ASKED}")" = "curl	GET	${at}/disks/${new}?prettyPrint=false&fields=id,lastAttachTimestamp,lastDetachTimestamp" ]] ||
  fail "its start on an adopted disk didn't read that disk by its own name"
! grep -q '^compute	' "${ASKED}" || fail "its start on an adopted disk asked gcloud"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} on its adopted disk"
plant 2026-12-08T09:00:00.000-08:00
refused "not the VM made here"
plant "${first_attach}"

# At the most nothing is started: 44 places short of their end beside
# it, none of which the cloud lists as stopped. The list that says so
# is asked of the API beside the three reads, and of gcloud not at all.
full() {
  local n
  for n in $(seq "$1"); do
    mkdir -p "${places}/made-gcp-machine-full-${n}"
    printf '%s\n' "${zone}" >"${places}/made-gcp-machine-full-${n}/zone"
    printf '%s\n' "$(($(date +%s) + 600))" >"${places}/made-gcp-machine-full-${n}/ends"
    printf '%s\n' "${owner}" >"${places}/made-gcp-machine-full-${n}/asker"
  done
}
list_read="curl	GET	${at}/instances?prettyPrint=false&maxResults=500&filter=name%20eq%20made-gcp-machine-.*&fields=items(name,status,id),nextPageToken"
kept_list=${places}/.listed
# Whether gcloud was asked the list a count reads.
listed_by_gcloud() {
  grep -q '^list within	' "${ASKED}"
}
# What was asked up to the start's own asking: the kinds alone.
before_the_start() {
  sed "/^curl	POST	.*\/start?/,\$d" "${ASKED}" | cut -f 1,2 | tr '\t' ' '
}
# Waits until the clock is past the second $1 keeps, so a list asked
# next is asked in a later second than it.
past() {
  local kept
  kept=$(<"$1")
  while (($(date +%s) <= ${kept%%$'\n'*})); do
    sleep 0.05 # polled, until the second the file keeps is over
  done
}
full 44
refused "at the most"
[[ "$(kinds)" = "token auth
curl GET
curl GET
curl GET
curl GET" && "$(sed -n 5p "${ASKED}")" = "${list_read}" ]] ||
  fail "its refusal at the most asked more, or less, than a token, the three reads and the list beside them"
! listed_by_gcloud || fail "its refusal at the most asked gcloud for the list the API gave"
[[ "$(<"${ASKED}.calls")" = 4 ]] ||
  fail "its refusal at the most asked its list in another curl than its three reads: $(tr '\n' ',' <"${ASKED}.calls")"

# Each zone a place here keeps is listed, in the one curl, and the
# lists are taken whole or not at all: with one zone unanswered the
# list is gcloud's, a line says so, and none is kept.
printf 'made-up-zone-b\n' >"${places}/made-gcp-machine-full-1/zone"
other_list=${list_read/"/zones/${zone}/"/"/zones/made-up-zone-b/"}
rm -f "${kept_list}"
refused "at the most"
[[ "$(kinds)" = "token auth
curl GET
curl GET
curl GET
curl GET
curl GET" ]] || fail "its refusal with places in two zones didn't ask two lists beside the three reads: $(kinds | tr '\n' ',')"
grep -qxF -- "${list_read}" "${ASKED}" || fail "its refusal with places in two zones didn't list ${zone}"
grep -qxF -- "${other_list}" "${ASKED}" || fail "its refusal with places in two zones didn't list the other zone"
[[ "$(<"${ASKED}.calls")" = 5 ]] || fail "its refusal with places in two zones asked its lists in more than the one curl"
[[ -s "${kept_list}" ]] || fail "the lists of two zones weren't kept as one"
rm -f "${kept_list}"
afresh
if LIST_UNANSWERED_IN=made-up-zone-b MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place} at the most with one zone's list unanswered"
fi
[[ "$(wrote)" = "${place} ${owner} start counts by gcloud, the cloud's API answered 503 of the VMs in made-up-zone-b
${place} ${owner} start refused, at the most" ]] || fail "its refusal with one zone's list unanswered wrote: $(wrote)"
listed_by_gcloud || fail "it asked gcloud for no list with one zone's list unanswered"
[[ ! -e "${kept_list}" ]] || fail "it kept the list of one zone of two"
# A zone answered 200 with no body is no list of it either.
afresh
if LIST_BODILESS_IN=made-up-zone-b MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place} at the most with one zone's list answered with no body"
fi
[[ "$(wrote)" = "${place} ${owner} start counts by gcloud, the cloud's API listed the VMs in made-up-zone-b in part, or as no list
${place} ${owner} start refused, at the most" ]] || fail "its refusal with one zone's list of no body wrote: $(wrote)"
[[ ! -e "${kept_list}" ]] || fail "it kept a list holding a zone answered with no body"
# A zone only a place past its end keeps is asked for nothing.
printf '%s\n' "$(($(date +%s) - 5))" >"${places}/made-gcp-machine-full-1/ends"
mkdir "${places}/made-gcp-machine-full-45"
cp "${places}/made-gcp-machine-full-2/zone" "${places}/made-gcp-machine-full-2/ends" \
  "${places}/made-gcp-machine-full-2/asker" "${places}/made-gcp-machine-full-45/"
refused "at the most"
! grep -qxF -- "${other_list}" "${ASKED}" || fail "it listed a zone only a place past its end keeps"
# The start's own zone is listed though no place short of its end
# keeps it: its place past its end, and every other in another zone.
for each in "${places}"/made-gcp-machine-full-*; do
  printf 'made-up-zone-b\n' >"${each}/zone"
done
ends_kept=$(<"${places}/${place}/ends")
printf '%s\n' "$(($(date +%s) - 5))" >"${places}/${place}/ends"
rm -f "${kept_list}"
refused "at the most"
grep -qxF -- "${list_read}" "${ASKED}" ||
  fail "its refusal past its place's end didn't list its own zone, which no place short of its end keeps"
printf '%s\n' "${ends_kept}" >"${places}/${place}/ends"
rm -rf "${places}"/made-gcp-machine-full-*

# At exactly the most the list is asked and read, and one short of it
# none is: 43 places beside it, and then 42.
full 43
rm -f "${kept_list}"
afresh
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} with the places at exactly the most"
[[ "$(before_the_start)" = "token auth
curl GET
curl GET
curl GET
curl GET" ]] || fail "its start at exactly the most asked no list beside its reads: $(before_the_start | tr '\n' ',')"
! listed_by_gcloud || fail "its start at exactly the most asked gcloud for a list"
[[ "$(wrote)" = *"after it was asked, list fresh"$'\n'* ]] || fail "its start at exactly the most wrote: $(wrote)"
past "${places}/${place}/started"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} at exactly the most"
rm -rf "${places}/made-gcp-machine-full-43"
# What a verb cut off left two hours ago goes here too, where no list
# is asked.
mkdir "${places}/.asked.old"
touch -d '2 hours ago' "${places}/.asked.old"
afresh
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} one short of the most"
[[ ! -e "${places}/.asked.old" ]] ||
  fail "its start one short of the most left what a verb cut off two hours ago"
[[ "$(before_the_start)" = "token auth
curl GET
curl GET
curl GET" ]] || fail "its start one short of the most asked a list: $(before_the_start | tr '\n' ',')"
[[ "$(wrote)" != *", list "* ]] || fail "its start one short of the most says it read a list: $(wrote)"
! listed_by_gcloud || fail "its start one short of the most asked gcloud for a list"
past "${places}/${place}/started"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} one short of the most"
rm -rf "${places}"/made-gcp-machine-full-*

# A second place beside it, and 43 short of their end: a start of
# either has room only while the other's VM is stopped, which only the
# list says.
said=$(MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" --lasting 600) || fail "it made no second place"
second=$(jq -r .place <<<"${said}")
full 43
rm -f "${kept_list}"
refused "at the most"
[[ "$(sed -n 1p "${kept_list}")" =~ ^[1-9][0-9]+$ ]] ||
  fail "the list its count at the most kept doesn't open with the second it was asked in: $(tr '\n' ' ' <"${kept_list}")"
grep -q "^${second}	RUNNING	" "${kept_list}" ||
  fail "the list its count at the most kept doesn't say ${second} runs: $(tr '\n' ' ' <"${kept_list}")"
[[ "$(stat -c %a "${kept_list}")" = 600 ]] || fail "the list it kept is another's to read"

# The fold is judged after a recount, under the lock kept from then
# on: the second place's VM stopped by another hand, the kept list
# finds no room, and while the fresh list is asked another asker's
# place lands in this one's fold, which refuses the start.
: >"${CLOUD}-beside/${second}.stopped"
landing=${work}/landing
mkdir "${landing}"
printf '%s\n' "${zone}" >"${landing}/zone"
printf 'Another-9\n' >"${landing}/asker"
printf '%s\n' "$(($(date +%s) + 600))" >"${landing}/ends"
afresh
if MOVED_AS_LISTED="${landing} ${places}/${place%-*}-1" MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place}, whose fold another asker's place took while its recount asked the list"
fi
[[ "$(wrote)" = "${place} ${owner} start refused, its fold is another asker's" ]] ||
  fail "its start whose fold was taken during its recount wrote: $(wrote)"
rm -rf "${places}/${place%-*}-1"
# The kept list says again what it said before that recount.
printf '%s\n%s\tRUNNING\t%s\n' "$(date +%s)" "${second}" "$(<"${places}/${second}/id")" >"${kept_list}"

# A kept list that finds no room refuses nothing: the second place's VM
# stopped since, by another hand, a fresh list is asked and the place
# starts.
afresh
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>/dev/null ||
  fail "it refused a start by a kept list alone, though the cloud lists room"
[[ "$(before_the_start)" = "token auth
curl GET
curl GET
curl GET
curl GET" && "$(sed -n 5p "${ASKED}")" = "${list_read}" ]] ||
  fail "a kept list finding no room wasn't followed by a fresh one before the start: $(before_the_start | tr '\n' ',')"
! grep -q '^compute	' "${ASKED}" || fail "its start past a kept list asked gcloud"
! listed_by_gcloud || fail "its start past a kept list asked gcloud for a list"
[[ "$(wrote | sed -E 's/ -?[0-9]+\.[0-9]{3} s / N s /')" = "${place} ${owner} start asked
${place} ${owner} start heard by the cloud N s after it was asked, list fresh
${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start past a kept list wrote: $(wrote)"

# A stop asks the list afresh once its VM has stopped, and the start
# after it counts by that: nothing but the token and the three reads
# comes before the start, it says how old the list it read was, and it
# asks the list afresh behind its own wait, with its place's mark
# closed to the asking.
past "${places}/${place}/started"
past "${kept_list}"
listed_at=$(sed -n 1p "${kept_list}")
afresh
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} at the most"
[[ "$(grep '^curl	' "${ASKED}" | tail -n 1)" = "${list_read}" ]] ||
  fail "its stop at the most didn't ask the list last, once its VM had stopped"
(($(sed -n 1p "${kept_list}") > listed_at)) ||
  fail "its stop kept no list asked after it: $(tr '\n' ' ' <"${kept_list}")"
grep -q "^${place}	TERMINATED	" "${kept_list}" ||
  fail "the list its stop kept doesn't say its VM stopped: $(tr '\n' ' ' <"${kept_list}")"
past "${kept_list}"
listed_at=$(sed -n 1p "${kept_list}")
# What a verb cut off left beside the places two hours ago goes as
# the list is asked behind the wait; what one left just now stays.
mkdir "${places}/.asked.old" "${places}/.asked.new"
touch -d '2 hours ago' "${places}/.asked.old" "${kept_list}.old"
afresh
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} by a kept list"
[[ ! -e "${places}/.asked.old" && ! -e "${kept_list}.old" && -d "${places}/.asked.new" ]] ||
  fail "a list asked behind a wait left what a verb cut off two hours ago, or took what one left now"
rmdir "${places}/.asked.new"
[[ "$(before_the_start)" = "token auth
curl GET
curl GET
curl GET" ]] || fail "its start by a kept list asked more before the start than a token and the three reads: $(before_the_start | tr '\n' ',')"
! grep -q '^compute	' "${ASKED}" || fail "its start by a kept list asked gcloud"
! listed_by_gcloud || fail "its start by a kept list asked gcloud for a list"
[[ "$(wrote | sed -E 's/ -?[0-9]+\.[0-9]{3} s / N s /; s/ kept [0-9]+ s$/ kept N s/')" = "${place} ${owner} start asked
${place} ${owner} start heard by the cloud N s after it was asked, list kept N s
${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start by a kept list wrote: $(wrote)"
grep -qxF -- "${list_read}" "${ASKED}" || fail "its start by a kept list asked no list behind its wait"
(($(sed -n 1p "${kept_list}") > listed_at)) ||
  fail "its start by a kept list kept no list asked behind its wait: $(tr '\n' ' ' <"${kept_list}")"
[[ ! -e "${CLOUD}-beside/list-held-a-mark" ]] ||
  fail "the list asked behind a start's wait held its place's mark open, which a start cut off would leave locked"

# What the provider started itself counts though the kept list says it
# stopped: the second place started on a list asked before its start,
# the first, stopped, finds no room by it, asks a fresh one and is
# refused.
past "${places}/${place}/started"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
rm -f "${kept_list}"
MYCELIUM_ASKER=${owner} "${provider}" start "${second}" || fail "it didn't start ${second} with room left"
grep -q "^${second}	TERMINATED	" "${kept_list}" ||
  fail "the list a start asked itself wasn't kept as asked before it: $(tr '\n' ' ' <"${kept_list}")"
# Asked in a later second than that start ended in, so the place
# counts by the second its list was asked in, not the one it is read
# in, and a VM stopped after it rests by a list asked now.
past "${places}/${second}/started"
refused "at the most"
[[ "$(kinds)" = "token auth
curl GET
curl GET
curl GET
curl GET" ]] || fail "a start refused past a kept list asked other than a token, the three reads and a fresh list: $(kinds | tr '\n' ',')"

# A recount the API gives no list for is gcloud's, and a line says so:
# the second place's VM stopped by another hand, the kept list finds
# no room and the API lists nothing.
: >"${CLOUD}-beside/${second}.stopped"
afresh
API_UNAVAILABLE='^GET instances$' MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>/dev/null ||
  fail "it refused a start past a kept list where the API gave no fresh one, though gcloud lists room"
listed_by_gcloud || fail "a recount the API gave no list for asked gcloud for none"
[[ "$(wrote | sed -E 's/ -?[0-9]+\.[0-9]{3} s / N s /')" = "${place} ${owner} start counts by gcloud, the cloud's API answered 503 of the VMs in ${zone}
${place} ${owner} start asked
${place} ${owner} start heard by the cloud N s after it was asked, list fresh by gcloud
${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start recounted by gcloud wrote: $(wrote)"

# A list older than ten minutes, torn or of a second to come is read
# by no start: each says the second place's VM is stopped, by its own
# id and since before its last start, which would leave room, where
# the fresh list asked beside the reads says it runs. The one read is
# kept in its place, the one of a second to come too.
past "${places}/${place}/started"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
MYCELIUM_ASKER=${owner} "${provider}" start "${second}" || fail "it didn't start ${second} by the list a stop kept"
printf '%s\n' "$(($(date +%s) - 700))" >"${places}/${second}/started"
second_id=$(<"${places}/${second}/id")
for stale in "$(($(date +%s) - 601))" torn "$(($(date +%s) + 60))"; do
  printf '%s\n%s\tTERMINATED\t%s\n' "${stale}" "${second}" "${second_id}" >"${kept_list}"
  refused "at the most"
  [[ "$(kinds)" = "token auth
curl GET
curl GET
curl GET
curl GET" ]] || fail "its refusal with a kept list of ${stale} asked no fresh list beside its reads: $(kinds | tr '\n' ',')"
  kept_at=$(sed -n 1p "${kept_list}")
  [[ "${kept_at}" =~ ^[1-9][0-9]+$ && "${kept_at}" != "${stale}" && "${kept_at}" -le "$(date +%s)" ]] ||
    fail "a kept list of ${stale} wasn't replaced by the fresh one: $(tr '\n' ' ' <"${kept_list}")"
done
# A kept list of a second to come goes as a start reads it, though
# that start has no list of the API to keep in its place.
printf '%s\n%s\tTERMINATED\t%s\n' "$(($(date +%s) + 60))" "${second}" "${second_id}" >"${kept_list}"
if API_UNAVAILABLE='^GET instances$' MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>/dev/null; then
  fail "it started ${place} past the most by a kept list of a second to come"
fi
[[ ! -e "${kept_list}" ]] || fail "a kept list of a second to come stayed where no list of the API replaced it"
MYCELIUM_ASKER=${owner} "${provider}" stop "${second}" || fail "it didn't stop ${second}"

# A list the API gives in part, or not at all, is gcloud's to give, and
# a line says so; the start still goes by the API.
counted_by_gcloud_for() {
  local why=$1
  shift
  rm -f "${kept_list}"
  afresh
  env "$@" MYCELIUM_ASKER="${owner}" "${provider}" start "${place}" ||
    fail "it didn't start ${place} where ${why}"
  listed_by_gcloud || fail "it asked gcloud for no list where ${why}"
  ! by_gcloud start || fail "it asked gcloud for the start where only ${why}"
  [[ "$(wrote | sed -n 1p)" = "${place} ${owner} start counts by gcloud, ${why}" ]] ||
    fail "its start counted by gcloud (${why}) wrote: $(wrote)"
  [[ ! -e "${kept_list}" ]] || fail "it kept a list where ${why}"
  past "${places}/${place}/started"
  MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
}
counted_by_gcloud_for "the cloud's API listed the VMs in ${zone} in part, or as no list" LIST_IN_PART=1
counted_by_gcloud_for "the cloud's API answered 503 of the VMs in ${zone}" 'API_UNAVAILABLE=^GET instances$'
# A list that names no VM the start itself read is no list of the VMs
# here, as a filter the cloud read otherwise would give.
counted_by_gcloud_for "the cloud's API listed the VMs here without ${place}, which it read" LIST_EMPTY=1

# A make counts by a fresh list always, asked of the API by itself:
# a kept one is a start's alone to read
# (a-make-reads-the-cloud-by-its-api.sh).
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} before a make"
if MYCELIUM_ASKER=${owner} "${provider}" start "${second}" 2>/dev/null; then
  fail "it started ${second} past the most"
fi
[[ -s "${kept_list}" ]] || fail "no list was kept before the make"
full 44
afresh
if MYCELIUM_ASKER=${owner} "${provider}" make "${shape}" --lasting 600 >/dev/null 2>&1; then
  fail "it made a place past the most"
fi
grep -qxF -- "${list_read}" "${ASKED}" || fail "a make at the most counted by a kept list, not a fresh one"
! listed_by_gcloud || fail "a make at the most asked gcloud for the list the API gave it"
rm -rf "${places}"/made-gcp-machine-full-*
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
MYCELIUM_ASKER=${owner} "${provider}" release "${second}" >/dev/null || fail "it didn't release ${second}"
rm -f "${kept_list}"

# No list was asked of the cloud with make's lock held, at a count or
# at a recount: every make and start would wait on its answer.
[[ ! -e "${CLOUD}-beside/list-asked-under-the-lock" ]] ||
  fail "a list was asked of the cloud's API with make's lock held"

# Each start that leaves the API road goes by gcloud as it stood, and
# says why in one line before its asking: $1 is why, the rest the words
# it is asked with.
by_gcloud_for() {
  local why=$1
  shift
  afresh
  env "$@" MYCELIUM_ASKER="${owner}" "${provider}" start "${place}" 2>/dev/null ||
    fail "it didn't start ${place} by gcloud where ${why}"
  by_gcloud start || fail "it asked gcloud for no start where ${why}"
  [[ ! -e "${CLOUD}-beside/${place}.stopped" ]] || fail "its start by gcloud left the VM stopped where ${why}"
  [[ "$(wrote | sed -E 's/ [0-9]+\.[0-9]{3} s / N s /')" = "${place} ${owner} start goes by gcloud, ${why}
${place} ${owner} start asked
${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start by gcloud (${why}) wrote: $(wrote)"
  MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
}
unsaid="no token was said for the cloud's API (minting a token for ${account}: status 403 PERMISSION_DENIED: stand-in refusal)"
by_gcloud_for "${unsaid}" TOKEN_REFUSED=1
# A long word in what the token program said of its failure is left
# out of the line, as a token let slip would be.
slip=ya29.$(printf 'a%.0s' {1..70})
by_gcloud_for "${unsaid%)} (a long word left out))" TOKEN_REFUSED=1 "TOKEN_SLIPS=${slip}"
! grep -q "${slip}" "${stops}" || fail "a long word the token program let slip was written in stops"
by_gcloud_for "what was said for the cloud's API is no token" 'TOKEN_SAID=no token at all'
by_gcloud_for "what was said for the cloud's API is no token" 'TOKEN_SAID=too-few'
by_gcloud_for "what was said for the cloud's API is no token" 'TOKEN_SAID=a-token-long-enough-but-for-the-"-in-it'
by_gcloud_for "the cloud's API answered 401 of the VM and 401 of its disk" TOKEN_SAID=another-token-than-the-agents-accounts
by_gcloud_for "the cloud's API answered 503 of the VM and 200 of its disk" 'API_UNAVAILABLE=^GET instances/'
by_gcloud_for "the cloud's API answered 000 of the VM and 000 of its disk (curl: (28) Operation timed out curl: (28) Operation timed out curl: (28) Operation timed out)" 'API_SILENT=^GET '

# With no token said the API is asked nothing.
afresh
TOKEN_REFUSED=1 MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>/dev/null ||
  fail "it didn't start ${place} by gcloud with no token said"
! grep -q '^curl	' "${ASKED}" || fail "it asked the API with no token said"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"

# Each start the API read, but whose ask or the wait on it got no
# answer to go on, is asked of gcloud once its asking was written down,
# nothing read again: $1 is why, the rest the words it is asked with.
asked_of_gcloud_for() {
  local why=$1
  shift
  afresh
  env "$@" MYCELIUM_ASKER="${owner}" "${provider}" start "${place}" 2>/dev/null ||
    fail "it didn't start ${place} by gcloud where ${why}"
  by_gcloud start || fail "it asked gcloud for no start where ${why}"
  ! by_gcloud describe || fail "it asked gcloud to describe a VM the API had read where ${why}"
  [[ ! -e "${CLOUD}-beside/${place}.stopped" ]] || fail "its start by gcloud left the VM stopped where ${why}"
  [[ "$(wrote | grep -v ' start heard by the cloud ' | sed -E 's/ [0-9]+\.[0-9]{3} s / N s /')" = "${place} ${owner} start asked
${place} ${owner} start goes by gcloud, ${why}
${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "its start by gcloud (${why}) wrote: $(wrote)"
  MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"
}
timed_out='(curl: (28) Operation timed out)'
asked_of_gcloud_for "the cloud's API answered 000 to the start of ${place} ${timed_out}" \
  'API_SILENT=^POST instances/.*/start$'
asked_of_gcloud_for "the cloud's API answered 400 to the start of ${place}: stand-in refusal" \
  'API_REFUSES=^POST instances/.*/start$'
asked_of_gcloud_for "the cloud's API answered 400 to the wait on the start of ${place}" \
  'API_REFUSES=^POST operations/'

# A start the cloud heard by its API and never answered is asked again
# of gcloud and started once; gcloud's answer lost too, it is kept as
# started, as a start by gcloud alone is.
afresh
if START_ANSWER_LOST=1 MYCELIUM_ASKER=${owner} "${provider}" start "${place}" 2>"${work}/said"; then
  fail "its start passed though the cloud answered neither the API nor gcloud"
fi
[[ "$(<"${work}/said")" = *"whose VM is RUNNING after: it is kept as started"* ]] ||
  fail "its start the cloud never answered didn't say it is kept as started: $(<"${work}/said")"
[[ ! -e "${CLOUD}-beside/${place}.stopped" ]] || fail "its start the cloud never answered left the VM stopped"
[[ "$(wrote)" = "${place} ${owner} start asked
${place} ${owner} start goes by gcloud, the cloud's API answered 000 to the start of ${place} ${timed_out}
${place} ${owner} start failed, the VM RUNNING" ]] || fail "its start the cloud never answered wrote: $(wrote)"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"

# A start the cloud took by its API and then ended with an error is its
# refusal: it isn't asked of gcloud, and is written down as failed.
afresh
if said=$(START_REFUSED=1 MYCELIUM_ASKER="${owner}" "${provider}" start "${place}" 2>&1); then
  fail "it said it started ${place}, which the cloud refused"
fi
! by_gcloud start || fail "it asked gcloud for a start the cloud refused by its API"
[[ "${said}" == *"the cloud failed the start of ${place}"* && "${said}" == *"the cloud didn't start ${place}"* ]] ||
  fail "its refused start said: ${said}"
[[ "$(wrote | sed -n '1p;$p')" = "${place} ${owner} start asked
${place} ${owner} start failed" ]] || fail "its refused start wrote: $(wrote)"
[[ ! -e "${places}/${place}/starting" ]] || fail "its refused start left the place marked as being started"

# A stop the API won't label is labelled by gcloud, before its stop,
# which the API still takes.
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} for its stops"
afresh
FAR_ANSWERS=${system} API_REFUSES='^POST instances/.*/setLabels$' MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" ||
  fail "it didn't stop ${place} where the API took no label"
! by_gcloud stop || fail "it asked gcloud for a stop the API took"
stopped_at=$(grep -n "^curl	POST	${at}/instances/${place}/stop?" "${ASKED}" | cut -d : -f 1)
labelled_at=$(grep -n "^compute	instances	add-labels	${place}	.*--labels=mycelium-stopped-system=0123456789abcdfghijklmnpqrsvwxyz" "${ASKED}" | cut -d : -f 1)
[[ -n "${stopped_at}" && -n "${labelled_at}" && "${labelled_at}" -lt "${stopped_at}" ]] ||
  fail "a stop the API took no label of wasn't labelled by gcloud before it"
[[ "$(label)" = mycelium-stopped-system=0123456789abcdfghijklmnpqrsvwxyz ]] ||
  fail "a stop the API took no label of left the label $(label)"

# Each stop the API read, but whose ask or the wait on it got no answer
# to go on, is asked of gcloud: $1 is why, the rest the words it is
# asked with.
stopped_by_gcloud_for() {
  local why=$1
  shift
  MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} for its stops"
  afresh
  env "$@" MYCELIUM_ASKER="${owner}" "${provider}" stop "${place}" 2>/dev/null ||
    fail "it didn't stop ${place} by gcloud where ${why}"
  by_gcloud stop || fail "it asked gcloud for no stop where ${why}"
  [[ -e "${CLOUD}-beside/${place}.stopped" ]] || fail "its stop by gcloud left the VM running where ${why}"
  [[ "$(wrote)" = "${place} ${owner} stop goes by gcloud, ${why}
${place} ${owner} stopped" ]] || fail "its stop by gcloud (${why}) wrote: $(wrote)"
}
stopped_by_gcloud_for "the cloud's API answered 400 to the stop of ${place}: stand-in refusal" \
  'API_REFUSES=^POST instances/.*/stop$'
stopped_by_gcloud_for "the cloud's API answered 000 to the stop of ${place} ${timed_out}" \
  'API_SILENT=^POST instances/.*/stop$'
stopped_by_gcloud_for "the cloud's API answered 400 to the wait on the stop of ${place}" \
  'API_REFUSES=^POST operations/'

# A stop with no token said goes by gcloud, labelled before it stops.
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} for its stops"
afresh
FAR_ANSWERS=${system} TOKEN_REFUSED=1 MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" 2>/dev/null ||
  fail "it didn't stop ${place} by gcloud with no token said"
! grep -q '^curl	' "${ASKED}" || fail "its stop asked the API with no token said"
labelled_at=$(grep -n "^compute	instances	add-labels	${place}	" "${ASKED}" | cut -d : -f 1)
stopped_at=$(grep -n "^compute	instances	stop	${place}	" "${ASKED}" | cut -d : -f 1)
[[ -n "${stopped_at}" && -n "${labelled_at}" && "${labelled_at}" -lt "${stopped_at}" ]] ||
  fail "its stop by gcloud didn't label the VM and then stop it"
[[ "$(wrote)" = "${place} ${owner} stop goes by gcloud, ${unsaid}
${place} ${owner} stopped on ${system}" ]] || fail "its stop by gcloud wrote: $(wrote)"

# A stop the cloud took by its API and then ended with an error isn't
# asked of gcloud.
MYCELIUM_ASKER=${owner} "${provider}" start "${place}" || fail "it didn't start ${place} for its stops"
afresh
if STOP_REFUSED=1 MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" 2>/dev/null; then
  fail "it said it stopped ${place}, which the cloud refused"
fi
! by_gcloud stop || fail "it asked gcloud for a stop the cloud refused by its API"
[[ "$(wrote)" = "${place} ${owner} stop failed" ]] || fail "its refused stop wrote: $(wrote)"
MYCELIUM_ASKER=${owner} "${provider}" stop "${place}" || fail "it didn't stop ${place} again"

# A provider with no token program asks gcloud and says nothing of it:
# the boot's word is read of gcloud before the start is asked, and
# after it until the new boot says another.
afresh
BOOT_LATE=1 MYCELIUM_ASKER=${owner} "${plain}" start "${place}" ||
  fail "a provider with no token program didn't start ${place}"
by_gcloud start || fail "a provider with no token program asked gcloud for no start"
! grep -qE '^(token|curl)	' "${ASKED}" || fail "a provider with no token program asked for a token, or the API"
[[ "$(grep -E "^compute	instances	(start|get-guest-attributes)	${place}	" "${ASKED}" | cut -f 3)" = "get-guest-attributes
start
get-guest-attributes
get-guest-attributes" ]] ||
  fail "a provider with no token program didn't read the boot's word of gcloud before its start and until a new one"
[[ "$(wrote | sed -E 's/ [0-9]+\.[0-9]{3} s / N s /')" = "${place} ${owner} start asked
${place} ${owner} boot answered N s after the start was asked
${place} ${owner} started" ]] || fail "a provider with no token program wrote: $(wrote)"

# The token was held in memory alone: no file the provider or a
# stand-in wrote holds it.
! grep -rqF stand-in-token-of-the-agents-account "${work}" ||
  fail "the token was written down, in $(grep -rlF stand-in-token-of-the-agents-account "${work}" | tr '\n' ' ')"

rm -rf "${work}"
