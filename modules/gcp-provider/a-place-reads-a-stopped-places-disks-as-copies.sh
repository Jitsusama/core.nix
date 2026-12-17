# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# A place gcp-provider made reads a stopped place's disks only as copies,
# asked through stand-in-gcloud.sh as a-made-machine-is-spot-and-holds-
# no-account.sh asks it, in a script of its own since that one is long.
#
# - `let-read` keeps an asker among a place's readers for the place's own
#   asker, said exactly, or the person alone, once however often it's
#   said, and only an asker said in plain words. It asks the cloud
#   nothing.
# - `read` is refused an asker other than the reading place's own or the
#   person, and of a place neither its own nor let to it, a reader's name
#   holding the asker's not being that asker. It is refused of the place
#   itself, of one in another zone, of one it reads already, of either
#   VM made again under its name, of a VM not described as stopped and
#   of one said to hold no disk. None asks for a copy.
# - A read copies each disk named for the stopped place, never one that
#   isn't or that is itself a copy, in the place's zone, labelled with
#   the place read, and attaches each to the reader read-only under the
#   device name read-DISK, which it says. The stopped VM is asked only
#   what it is: nothing of it is started, stopped, detached or deleted.
# - Each copy is written down before it's asked for, so a read the cloud
#   failed part-way is dropped whole by an unread.
# - A read holds the place it reads for as long as it runs: a release
#   asked meanwhile deletes nothing and is written down, and nothing is
#   read of a place being released.
# - `unread`, for the reading place's asker or the person alone, detaches
#   and deletes the copies written down and no other disk, though one
#   were written among them. A copy the cloud keeps, or can't be asked
#   after, stays written down, and the unread fails.
# - An unread doesn't trust a name alone: a disk written down that the
#   cloud doesn't label as read of that place, or says any VM but the
#   reader's uses, or can't be asked of, is neither detached nor deleted, the
#   refusal written down, while the copy beside it goes.
# - A place that reads isn't started until it has unread, and its
#   release deletes the copies it read, writing down one the cloud kept.
# - One place at a time reads a stopped place, and no place being
#   started reads: neither asks for a copy, and a start that finds a
#   read begun since it was asked starts nothing.
# - Each letting, read and unread, each refusal of an asker, of a place
#   not let, of a VM's state or of a disk, and each failure of the
#   cloud's is written down in `stops`, once. A refusal of the words
#   alone, as of a place to read itself, another zone or twice, is said
#   to its asker and written nowhere.
#
#   bash a-place-reads-a-stopped-places-disks-as-copies.sh PROVIDER
set -euo pipefail

provider=$1
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
places=${state}/places
stops=${state}/stops
copies=${CLOUD}-beside/copies
attached=${CLOUD}-beside/attached
# The log of the image's make, as whatever publishes it keeps it, of the image the
# stand-in cloud describes.
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"
touch "${stops}"
here='--project=made-up-project	--zone=us-central1-a'
labels=owner=somebody,cell=gcp-provider

fail() {
  printf 'a-place-reads-a-stopped-places-disks-as-copies: %s\n--- gcloud was asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  printf -- '--- stops holds:\n' >&2
  cat "${stops}" >&2
  exit 1
}

# Whether stops holds one line more than its first $1, saying $2.
wrote() {
  [[ "$(tail -n +"$(($1 + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "$2"$ ]]
}

# The place made for the asker $1, stopped unless $2 is `running`, in
# us-central1-b when $3 is `far`. A second place for an asker is made in
# a later second than its first, since its name is its asker's and the
# second.
place_for() {
  local asker=$1 made at
  at=$(date +%s)
  until (($(date +%s) > at)); do
    sleep 0.05
  done
  if [[ "${3:-}" = far ]]; then
    made=$(OUT_OF=us-central1-a MYCELIUM_ASKER=${asker} "${provider}" make c3-standard-4-spot --lasting 600)
  else
    made=$(MYCELIUM_ASKER=${asker} "${provider}" make c3-standard-4-spot --lasting 600)
  fi
  made=$(jq -r .place <<<"${made}")
  [[ "${2:-}" = running ]] || MYCELIUM_ASKER=${asker} "${provider}" stop "${made}"
  printf '%s\n' "${made}"
}

reader=$(place_for Reader-1 running) || fail "it made no place to read at"
from=$(place_for Owner-2) || fail "it made and stopped no place to read"
far=$(place_for Owner-2 stopped far) || fail "it made and stopped no place in another zone"
own=$(place_for Reader-1) || fail "it made and stopped no second place for the reader's asker"
lines_said=$'Third-3\nReader-1'
third=$(place_for Third-3 running) || fail "it made no third place to read at"
[[ "$(<"${places}/${far}/zone")" = us-central1-b && "$(<"${places}/${from}/zone")" = us-central1-a ]] ||
  fail "its places aren't in the zones this check reads them in"

# Only the place's own asker, said exactly, or the person lets it be
# read, and each refusal of another is written down.
: >"${ASKED}"
for other in '' unknown Reader-1 OWNER-2; do
  lines=$(wc -l <"${stops}")
  if MYCELIUM_ASKER=${other} "${provider}" let-read "${from}" Reader-1 2>/dev/null; then
    fail "it let ${from} be read for '${other}', who isn't its asker"
  fi
  case ${other} in
  '' | unknown) [[ "$(wc -l <"${stops}")" = "${lines}" ]] ||
    fail "it wrote a letting down for an asker not proved" ;;
  *) wrote "${lines}" "${from} ${other} let-read refused" ||
    fail "its refusal to let ${from} be read for '${other}' wasn't written down once in stops" ;;
  esac
done
[[ ! -e "${places}/${from}/readers" ]] || fail "it kept a reader another asker than the place's let"
# Nor is it let to an asker not said in plain words.
for odd in '' 'Reader 1' '-._' "$(printf 'r%.0s' {1..65})" 'Reader-1
Third-3'; do
  if MYCELIUM_ASKER=Owner-2 "${provider}" let-read "${from}" "${odd}" 2>/dev/null; then
    fail "it let ${from} be read by an asker said as '${odd}'"
  fi
done
[[ ! -e "${places}/${from}/readers" ]] || fail "it kept a reader not said in plain words"

# A place not let isn't read, by a reader whose asker isn't its own.
lines=$(wc -l <"${stops}")
if MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${from}" 2>/dev/null; then
  fail "it read ${from}, which was never let to Reader-1"
fi
wrote "${lines}" "${reader} Reader-1 read of ${from} refused, not let" ||
  fail "its refusal to read a place not let wasn't written down once in stops"
# Nor one let to an asker whose name only holds the reader's.
MYCELIUM_ASKER=Owner-2 "${provider}" let-read "${far}" Reader-10 || fail "it refused Owner-2 a letting of ${far}"
lines=$(wc -l <"${stops}")
if MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${far}" 2>/dev/null; then
  fail "it read ${far}, which is let to Reader-10, for Reader-1"
fi
wrote "${lines}" "${reader} Reader-1 read of ${far} refused, not let" ||
  fail "its refusal to read a place let to Reader-10 for Reader-1 wasn't written down once in stops"

# Its asker and the person each let it, written down each time and kept
# once.
for asker in Owner-2 person Owner-2; do
  lines=$(wc -l <"${stops}")
  MYCELIUM_ASKER=${asker} "${provider}" let-read "${from}" Reader-1 ||
    fail "it refused ${asker} a letting of ${from}"
  wrote "${lines}" "${from} ${asker} let Reader-1 read" ||
    fail "its letting of ${from} for ${asker} wasn't written down once in stops"
done
[[ "$(<"${places}/${from}/readers")" = Reader-1 ]] ||
  fail "it kept $(tr '\n' ' ' <"${places}/${from}/readers")as ${from}'s readers, not Reader-1 once"
MYCELIUM_ASKER=Owner-2 "${provider}" let-read "${far}" Reader-1 || fail "it refused a second reader of ${far}"
[[ "$(<"${places}/${far}/readers")" = "Reader-10
Reader-1" ]] || fail "it didn't keep ${far}'s two readers, a line each"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud something to let a place be read"
# An asker said over several lines, one of them a reader's, is refused
# before anything is read, written down or asked of the cloud, as an
# asker holding a control character is.
lines=$(wc -l <"${stops}")
if MYCELIUM_ASKER=${lines_said} "${provider}" read "${third}" "${from}" 2>/dev/null; then
  fail "it read ${from}, let to Reader-1, for an asker said over two lines, one of them Reader-1"
fi
[[ "$(wc -l <"${stops}")" = "${lines}" ]] ||
  fail "it wrote a read down for an asker said over two lines, which it refuses before anything"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud something for an asker said over two lines"

# A read is refused an asker not said, and any but the reading place's
# own or the person, which is written down.
: >"${ASKED}"
for other in '' unknown Owner-2 READER-1; do
  lines=$(wc -l <"${stops}")
  if MYCELIUM_ASKER=${other} "${provider}" read "${reader}" "${from}" 2>/dev/null; then
    fail "it had ${reader} read a disk for '${other}', who isn't its asker"
  fi
  case ${other} in
  '' | unknown) [[ "$(wc -l <"${stops}")" = "${lines}" ]] ||
    fail "it wrote a read down for an asker not proved" ;;
  *) wrote "${lines}" "${reader} ${other} read refused" ||
    fail "its refusal of a read for '${other}' wasn't written down once in stops" ;;
  esac
done
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud something for another asker's read"
# Nor is a place in another zone read, a place no longer made here, or
# either VM made again under its name, which is written down.
lines=$(wc -l <"${stops}")
if MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${far}" 2>/dev/null; then
  fail "it read ${far}, which stands in another zone than ${reader}"
fi
if MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" made-gcp-machine-nobody-1 2>/dev/null; then
  fail "it read a place never made here"
fi
[[ "$(wc -l <"${stops}")" = "${lines}" && ! -s "${ASKED}" ]] ||
  fail "it asked the cloud of, or wrote down, a read of a place in another zone or never made"
for remade in "${reader}" "${from}"; do
  lines=$(wc -l <"${stops}")
  if REMADE=${remade} MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${from}" 2>/dev/null; then
    fail "it read ${from} at ${reader} though ${remade} was made again under its name"
  fi
  wrote "${lines}" "${reader} Reader-1 read of ${from} refused, not the VMs made here" ||
    fail "its refusal of a read with ${remade} made again wasn't written down once in stops"
done
# Nor a VM that isn't stopped, or one said to hold no disk.
for status in RUNNING STOPPING SUSPENDED; do
  lines=$(wc -l <"${stops}")
  if VM_STATUS=${status} MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${from}" 2>/dev/null; then
    fail "it read ${from} while its VM was ${status}"
  fi
  wrote "${lines}" "${reader} Reader-1 read of ${from} refused, ${status}" ||
    fail "its refusal to read a VM ${status} wasn't written down once in stops"
done
lines=$(wc -l <"${stops}")
if DISKS_UNSAID=1 MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${from}" 2>/dev/null; then
  fail "it read ${from} though its VM was said to hold no disk"
fi
wrote "${lines}" "${reader} Reader-1 read of ${from} refused, no disk of its own" ||
  fail "its refusal to read a VM holding no disk wasn't written down once in stops"
[[ ! -e "${places}/${reader}/reads" ]] || fail "a read refused left ${reader} something written down to unread"
! grep -q "^compute	disks	create	\|	attach-disk	" "${ASKED}" || fail "a read refused asked for a copy"

# A read copies each disk named for the stopped place, in its zone and
# labelled with it, and attaches each read-only under read-DISK: not a
# disk of another name its VM holds, nor a copy.
: >"${ASKED}"
lines=$(wc -l <"${stops}")
said=$(MORE_DISKS=data ALIEN_DISK="made-gcp-machine-other-1;${from}-read" MYCELIUM_ASKER=Reader-1 \
  "${provider}" read "${reader}" "${from}") || fail "it refused Reader-1 a read of ${from}, let to it"
[[ "${said}" = "read-${from}
read-${from}-data" ]] || fail "its read said '${said}', not the two device names it attached"
for disk in "${from}" "${from}-data"; do
  grep -qxF "compute	disks	create	${disk}-read	${here}	--source-disk=${disk}	--source-disk-zone=us-central1-a	--labels=${labels},reads=${from}	--quiet	--format=none" \
    "${ASKED}" || fail "it didn't copy ${disk} in its zone, labelled as read of ${from}"
  grep -qxF "compute	instances	attach-disk	${reader}	${here}	--disk=${disk}-read	--device-name=read-${disk}	--mode=ro	--quiet	--format=none" \
    "${ASKED}" || fail "it didn't attach ${disk}'s copy to ${reader} read-only as read-${disk}"
  [[ "$(cat "${attached}/${disk}-read")" = "${reader}	read-${disk}	ro" ]] ||
    fail "${disk}'s copy isn't attached to ${reader} read-only"
done
[[ "$(grep -c "^compute	disks	create	" "${ASKED}")" = 2 && "$(grep -c "	attach-disk	" "${ASKED}")" = 2 ]] ||
  fail "it copied or attached a disk that isn't ${from}'s own, or a copy"
! grep -q "^compute	instances	\(start\|stop\|delete\|detach-disk\|attach-disk\)	${from}	" "${ASKED}" ||
  fail "its read changed something of ${from}'s VM"
[[ "$(<"${places}/${reader}/reads/${from}")" = "${from}-read
${from}-data-read" ]] || fail "it didn't write ${from}'s two copies down for ${reader} to unread"
wrote "${lines}" "${reader} Reader-1 reads ${from}" || fail "its read wasn't written down once in stops"
# What it reads already it doesn't read again.
: >"${ASKED}"
if MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${from}" 2>/dev/null; then
  fail "it read ${from} at ${reader} a second time"
fi
[[ ! -s "${ASKED}" && "$(wc -l <"${places}/${reader}/reads/${from}")" = 2 ]] ||
  fail "a second read of ${from} asked the cloud something or changed what's written down"
# Nor does a second place read it while the first does, though the
# person asks: its copies would be the first's.
: >"${ASKED}"
lines=$(wc -l <"${stops}")
if MYCELIUM_ASKER=person "${provider}" read "${third}" "${from}" 2>/dev/null; then
  fail "it read ${from} at ${third} while ${reader} reads it"
fi
wrote "${lines}" "${third} person read of ${from} refused, read at ${reader}" ||
  fail "its refusal of a second place to read ${from} wasn't written down once in stops"
! grep -q "^compute	disks	create	\|	attach-disk	" "${ASKED}" ||
  fail "it asked for a copy for a second place to read ${from}"
[[ ! -e "${places}/${third}/reads" && "$(wc -l <"${places}/${reader}/reads/${from}")" = 2 ]] ||
  fail "a second place refused a read was left something written down, or changed the first's"

# An unread is refused an asker not said, and any but the reading
# place's own or the person, and of a place it reads nothing of.
: >"${ASKED}"
for other in '' unknown Owner-2; do
  lines=$(wc -l <"${stops}")
  if MYCELIUM_ASKER=${other} "${provider}" unread "${reader}" "${from}" 2>/dev/null; then
    fail "it had ${reader} unread for '${other}', who isn't its asker"
  fi
  case ${other} in
  '' | unknown) [[ "$(wc -l <"${stops}")" = "${lines}" ]] ||
    fail "it wrote an unread down for an asker not proved" ;;
  *) wrote "${lines}" "${reader} ${other} unread refused" ||
    fail "its refusal of an unread for '${other}' wasn't written down once in stops" ;;
  esac
done
for none in "${far}" "${reader}" not-a-place; do
  if MYCELIUM_ASKER=Reader-1 "${provider}" unread "${reader}" "${none}" 2>/dev/null; then
    fail "it unread ${none}, which ${reader} reads nothing of"
  fi
done
[[ ! -s "${ASKED}" && -e "${copies}/${from}-read" && -e "${attached}/${from}-read" ]] ||
  fail "an unread refused asked the cloud something or dropped a copy"

# A copy the cloud keeps, or can't be asked after, stays written down,
# and the unread fails, written down.
for kept in DELETE_REFUSED DISKS_LIST_REFUSED; do
  lines=$(wc -l <"${stops}")
  refusal=("DELETE_REFUSED=${from}-read")
  [[ "${kept}" = DELETE_REFUSED ]] || refusal+=(DISKS_LIST_REFUSED=1)
  if env "${refusal[@]}" MYCELIUM_ASKER=Reader-1 "${provider}" unread "${reader}" "${from}" 2>/dev/null; then
    fail "its unread passed though the cloud kept ${from}-read (${kept})"
  fi
  wrote "${lines}" "${reader} Reader-1 unread of ${from} failed" ||
    fail "its unread the cloud failed wasn't written down once in stops (${kept})"
  [[ -f "${places}/${reader}/reads/${from}" && -e "${copies}/${from}-read" ]] ||
    fail "its unread the cloud failed forgot ${from}'s copies (${kept})"
done
[[ ! -e "${copies}/${from}-data-read" ]] || fail "its unread left the copy the cloud would delete"
# The person unreads what's left: each copy written down is detached and
# deleted, one gone already passed over, and no other disk, though one
# of the place's own were written among them.
printf '%s\n' "${from}" "${from}-data" >>"${places}/${reader}/reads/${from}"
: >"${ASKED}"
lines=$(wc -l <"${stops}")
MYCELIUM_ASKER=person "${provider}" unread "${reader}" "${from}" || fail "it refused the person an unread of ${from}"
grep -qxF "compute	disks	delete	${from}-read	${here}	--quiet	--format=none" "${ASKED}" ||
  fail "its unread didn't delete ${from}-read in its zone"
! grep "^compute	disks	delete	\|	detach-disk	" "${ASKED}" | grep -qv -- "-read	" ||
  fail "its unread detached or deleted a disk that is no copy"
[[ -z "$(find "${copies}" "${attached}" -type f)" && ! -e "${places}/${reader}/reads" ]] ||
  fail "its unread left a copy, one attached, or something written down"
[[ -e "${CLOUD}/${from}" && -e "${CLOUD}-beside/${from}.stopped" ]] || fail "its unread changed ${from}'s VM"
wrote "${lines}" "${reader} person unread ${from}" || fail "its unread wasn't written down once in stops"

# A read the cloud failed part-way, at a copy or at its attaching, fails
# written down, and all it made is dropped by an unread: the reading
# place's asker reads its own stopped place unlet.
for failing in COPY_REFUSED ATTACH_REFUSED; do
  : >"${ASKED}"
  lines=$(wc -l <"${stops}")
  if env "${failing}=${own}-data-read" MORE_DISKS=data MYCELIUM_ASKER=Reader-1 \
    "${provider}" read "${reader}" "${own}" >/dev/null 2>&1; then
    fail "its read passed though the cloud refused ${own}-data-read (${failing})"
  fi
  wrote "${lines}" "${reader} Reader-1 read of ${own} failed at ${own}-data-read" ||
    fail "its read the cloud failed wasn't written down once in stops (${failing})"
  [[ "$(<"${places}/${reader}/reads/${own}")" = "${own}-read
${own}-data-read" ]] || fail "its read the cloud failed didn't keep both copies written down (${failing})"
  [[ -e "${attached}/${own}-read" ]] || fail "it didn't attach ${own}-read before the cloud failed (${failing})"
  grep -qxF "compute	instances	detach-disk	${reader}	${here}	--disk=${own}-read	--quiet	--format=none" \
    <(MYCELIUM_ASKER=Reader-1 "${provider}" unread "${reader}" "${own}" && cat "${ASKED}") ||
    fail "its unread of a read failed part-way didn't detach ${own}-read from ${reader} (${failing})"
  [[ -z "$(find "${copies}" "${attached}" -type f)" && ! -e "${places}/${reader}/reads" ]] ||
    fail "its unread of a read failed part-way left a copy or something written down (${failing})"
done

# An unread doesn't trust a name alone. A disk written down that the
# cloud can't be asked of, doesn't label as read of the place, labels
# as read of another, or says the place's own VM or any but the
# reader's uses, is neither
# detached nor deleted and stays written down, its refusal written in
# stops; the copy beside it that is one goes. First, a place being
# started reads nothing, since a boot could take a copy for its own
# disk; a mark no start holds, as one cut off left, refuses no read.
: >"${ASKED}"
lines=$(wc -l <"${stops}")
exec {held}>>"${places}/${reader}/starting"
flock -n "${held}" || fail "this check couldn't hold ${reader}'s mark as a start does"
if MORE_DISKS=data MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${own}" >/dev/null 2>&1; then
  fail "it had ${reader} read ${own} while ${reader} was being started"
fi
exec {held}>&-
wrote "${lines}" "${reader} Reader-1 read of ${own} refused, being started" ||
  fail "its refusal of a read at a place being started wasn't written down once in stops"
! grep -q "^compute	disks	create	\|	attach-disk	" "${ASKED}" ||
  fail "it asked for a copy for a place being started"
[[ ! -e "${places}/${reader}/reads" ]] || fail "a place being started, refused a read, was left something written down"
# It looks for that mark under make's lock, which a start holds from
# before it opens its mark until it has locked it: a read asked while a
# start stands between the two waits, finds the mark held and leaves.
# And from before it asks the cloud anything of the place it reads, it
# holds that place against a release.
: >"${ASKED}"
lines=$(wc -l <"${stops}")
exec {making}>>"${places}/.making"
flock -n "${making}" || fail "this check couldn't hold make's lock as a start does"
MORE_DISKS=data MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${own}" >/dev/null 2>&1 {making}>&- &
asked=$!
until [[ -e "${places}/${reader}/reads/${own}" ]]; do
  kill -0 "${asked}" 2>/dev/null || fail "a read asked under a start's lock ended before it wrote its note"
  sleep 0.05 # polled, until the read has written its note, the last it does before the mark
done
exec {theirs}>>"${places}/${own}/read-of"
if flock -n "${theirs}"; then
  fail "a read under way didn't hold ${own}, the place it reads, against a release"
fi
exec {theirs}>&-
for _ in 1 2 3 4 5 6 7 8 9 10; do
  ! grep -q "^compute	disks	create	" "${ASKED}" ||
    fail "it looked for ${reader}'s mark outside make's lock, and asked for a copy while a start held it"
  sleep 0.05 # polled, half a second in all: a read that never took the lock asks for its copy within it
done
exec {held}>>"${places}/${reader}/starting"
flock -n "${held}" || fail "this check couldn't hold ${reader}'s mark as a start under its lock does"
exec {making}>&-
if wait "${asked}"; then
  fail "it had ${reader} read ${own} though a start took its mark under the lock the read waited on"
fi
exec {held}>&-
wrote "${lines}" "${reader} Reader-1 read of ${own} refused, being started" ||
  fail "its refusal of a read that waited on a start wasn't written down once in stops"
! grep -q "^compute	disks	create	\|	attach-disk	" "${ASKED}" ||
  fail "it asked for a copy for a place a start had marked under its lock"
[[ ! -e "${places}/${reader}/reads" ]] || fail "a read that waited on a start, refused, was left something written down"
# Nor does it read or unread while a read or unread of its own runs,
# which holds the place's `reading` locked.
: >"${ASKED}"
exec {held}>>"${places}/${reader}/reading"
flock -n "${held}" || fail "this check couldn't hold ${reader}'s reading as a read does"
if MORE_DISKS=data MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${own}" >/dev/null 2>&1; then
  fail "it had ${reader} read ${own} while another read or unread of its own ran"
fi
exec {held}>&-
[[ ! -s "${ASKED}" && ! -e "${places}/${reader}/reads" ]] ||
  fail "a read refused while another ran asked the cloud something or wrote something down"
MORE_DISKS=data MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${own}" >/dev/null ||
  fail "it refused ${reader} a read of ${own}, its asker's own, for a mark no start holds"
rm "${places}/${reader}/starting"
: >"${ASKED}"
exec {held}>>"${places}/${reader}/reading"
flock -n "${held}" || fail "this check couldn't hold ${reader}'s reading as an unread does"
if MYCELIUM_ASKER=Reader-1 "${provider}" unread "${reader}" "${own}" 2>/dev/null; then
  fail "it had ${reader} unread ${own} while another read or unread of its own ran"
fi
exec {held}>&-
[[ ! -s "${ASKED}" && "$(wc -l <"${places}/${reader}/reads/${own}")" = 2 ]] ||
  fail "an unread refused while another ran asked the cloud something or changed what's written down"
held_copy=$(<"${copies}/${own}-read")
held_mark=$(<"${attached}/${own}-read")
[[ "${held_copy}" = *",reads=${own}" && "${held_mark}" = "${reader}	"* ]] ||
  fail "the stand-in cloud keeps a copy otherwise than this check reads it"
for not in unasked unlabelled another used elsewhere; do
  refusal=(COPY_UNDESCRIBED=)
  case ${not} in
  unasked) refusal=(COPY_UNDESCRIBED=1) ;;
  unlabelled) printf '%s\n' "${held_copy%,reads=*}" >"${copies}/${own}-read" ;;
  another) printf '%s\n' "${held_copy%,reads=*},reads=${from}" >"${copies}/${own}-read" ;;
  used) printf '%s;%s\n' "${reader}" "${own}${held_mark#"${reader}"}" >"${attached}/${own}-read" ;;
  *) printf '%s\n' "${third}${held_mark#"${reader}"}" >"${attached}/${own}-read" ;;
  esac
  : >"${ASKED}"
  lines=$(wc -l <"${stops}")
  if env "${refusal[@]}" MYCELIUM_ASKER=Reader-1 "${provider}" unread "${reader}" "${own}" 2>/dev/null; then
    fail "its unread passed over ${own}-read, no copy a read made (${not})"
  fi
  ! grep -q "	--disk=${own}-read	\|^compute	disks	delete	${own}-read	" "${ASKED}" ||
    fail "its unread detached or deleted ${own}-read, no copy a read made (${not})"
  [[ -e "${copies}/${own}-read" && -e "${attached}/${own}-read" ]] ||
    fail "its unread dropped ${own}-read, no copy a read made (${not})"
  grep -qxF "${own}-read" "${places}/${reader}/reads/${own}" ||
    fail "its unread forgot ${own}-read, which it refused to drop (${not})"
  if [[ "${not}" = unasked ]]; then
    ! grep -q "	detach-disk	\|^compute	disks	delete	" "${ASKED}" ||
      fail "its unread detached or deleted a disk the cloud wouldn't say anything of"
    wrote "${lines}" "${reader} Reader-1 unread of ${own} failed" ||
      fail "its unread of disks not asked of wasn't written down once in stops"
  else
    [[ "$(tail -n +"$((lines + 1))" "${stops}")" =~ ^[0-9-]+T[0-9:]+Z\ "${reader} unread of ${own} refused ${own}-read, not a copy a read made"$'\n'[0-9-]+T[0-9:]+Z\ "${reader} Reader-1 unread of ${own} failed"$ ]] ||
      fail "its refusal of ${own}-read and its unread's failing weren't each written down once in stops (${not})"
    [[ ! -e "${copies}/${own}-data-read" && ! -e "${attached}/${own}-data-read" ]] ||
      fail "its unread left ${own}-data-read, a copy a read made (${not})"
  fi
  printf '%s\n' "${held_copy}" >"${copies}/${own}-read"
  printf '%s\n' "${held_mark}" >"${attached}/${own}-read"
done
# A copy a read made that no VM holds, as one whose attaching failed,
# goes.
rm "${attached}/${own}-read"
MYCELIUM_ASKER=Reader-1 "${provider}" unread "${reader}" "${own}" ||
  fail "it refused an unread of ${own}-read, a copy a read made that no VM holds"
[[ -z "$(find "${copies}" "${attached}" -type f)" && ! -e "${places}/${reader}/reads" ]] ||
  fail "its unread of a copy a read made left it, or something written down"

# A place that reads isn't started, written down, until it has unread;
# nor does a stopped place read itself.
MYCELIUM_ASKER=Reader-1 "${provider}" stop "${reader}" || fail "it refused a stop of ${reader}"
: >"${ASKED}"
if MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${reader}" 2>/dev/null; then
  fail "it had ${reader} read its own disks"
fi
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud something for a place to read itself"
# A start that finds a read begun since it was asked starts nothing and
# leaves no mark.
mkdir "${places}/${reader}/reads"
lines=$(wc -l <"${stops}")
if DESCRIBED_MAKES=${places}/${reader}/reads/${from} MYCELIUM_ASKER=Reader-1 "${provider}" start "${reader}" 2>/dev/null; then
  fail "it started ${reader}, which began to read ${from} as its start asked"
fi
wrote "${lines}" "${reader} Reader-1 start refused, it reads a disk" ||
  fail "its refusal of a start overtaken by a read wasn't written down once in stops"
! grep -q "^compute	instances	start	" "${ASKED}" || fail "it asked the cloud to start a place a read overtook"
[[ ! -e "${places}/${reader}/starting" ]] || fail "a start overtaken by a read left its mark"
rm "${places}/${reader}/reads/${from}"
rmdir "${places}/${reader}/reads"
MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${from}" >/dev/null ||
  fail "it refused a stopped place a read of ${from}"
: >"${ASKED}"
lines=$(wc -l <"${stops}")
if MYCELIUM_ASKER=Reader-1 "${provider}" start "${reader}" 2>/dev/null; then
  fail "it started ${reader} while it reads ${from}'s disks"
fi
wrote "${lines}" "${reader} Reader-1 start refused, it reads a disk" ||
  fail "its refusal to start a place that reads wasn't written down once in stops"
[[ ! -s "${ASKED}" ]] || fail "it asked the cloud something to start a place that reads"

# Its release deletes the copies it read. One the cloud kept is written
# down and the place kept with its note of it, the release failing, so
# that asked again it deletes the copy: a place forgotten then would
# leave a disk billing that nothing here could unread.
MYCELIUM_ASKER=Reader-1 "${provider}" read "${reader}" "${own}" >/dev/null ||
  fail "it refused ${reader} a second place to read"
# Asked while a read or unread of the place still runs, which may have
# written a copy down and not asked for it yet, a release deletes the
# VM and keeps the place and what it has written down, said in stops,
# to be asked again.
lines=$(wc -l <"${stops}")
exec {held}>>"${places}/${reader}/reading"
flock -n "${held}" || fail "this check couldn't hold ${reader}'s reading as a read does"
if "${provider}" release "${reader}" 2>/dev/null; then
  fail "it released ${reader} while a read of it still ran"
fi
exec {held}>&-
wrote "${lines}" "${reader} release kept the place, it is reading" ||
  fail "its release of a place still reading wasn't written down once in stops"
[[ ! -e "${CLOUD}/${reader}" && -f "${places}/${reader}/reads/${from}" && -f "${places}/${reader}/reads/${own}" &&
  -e "${copies}/${from}-read" && -e "${copies}/${own}-read" ]] ||
  fail "its release of a place still reading kept its VM, or took a copy or what was written down"
lines=$(wc -l <"${stops}")
if DELETE_REFUSED=${own}-read "${provider}" release "${reader}" 2>/dev/null; then
  fail "it released ${reader} though the cloud kept a copy it read"
fi
[[ ! -e "${copies}/${from}-read" && -e "${copies}/${own}-read" ]] ||
  fail "its release didn't delete the copy it read of ${from}, or deleted one the cloud refused"
wrote "${lines}" "${reader} release left copies of ${own}: ${own}-read" ||
  fail "its release didn't write down once in stops the copy the cloud kept"
[[ -f "${places}/${reader}/reads/${own}" && ! -e "${places}/${reader}/reads/${from}" ]] ||
  fail "its release forgot the copy the cloud kept, or kept its note of one it deleted"
[[ -e "${CLOUD}/${from}" && -e "${CLOUD}/${own}" ]] || fail "its release deleted a VM it read"
"${provider}" release "${reader}" || fail "it refused the release asked again, the cloud willing"
[[ ! -e "${copies}/${own}-read" && ! -e "${places}/${reader}" ]] ||
  fail "its release asked again kept the copy the cloud had kept, or its place"
[[ -e "${CLOUD}/${from}" && -e "${CLOUD}/${own}" ]] || fail "its release asked again deleted a VM it read"

# A release of a place whose disks a read is copying, which holds the
# place's `read-of` shared, deletes nothing, is written down, and is
# asked again; and while a release holds it, nothing of the place is
# read.
: >"${ASKED}"
lines=$(wc -l <"${stops}")
exec {held}>>"${places}/${from}/read-of"
flock -s -n "${held}" || fail "this check couldn't hold ${from} as a read of it does"
if "${provider}" release "${from}" 2>/dev/null; then
  fail "it released ${from} while a read was copying its disks"
fi
exec {held}>&-
wrote "${lines}" "${from} release refused, a read or a release holds its disks" ||
  fail "its refusal of a release under a read wasn't written down once in stops"
[[ -e "${CLOUD}/${from}" && -f "${places}/${from}/zone" && ! -e "${state}/released/${from}" ]] ||
  fail "a release refused under a read deleted the VM, forgot the place or marked it released"
[[ ! -s "${ASKED}" ]] || fail "a release refused under a read asked the cloud something"
lines=$(wc -l <"${stops}")
exec {held}>>"${places}/${from}/read-of"
flock -n "${held}" || fail "this check couldn't hold ${from} as a release of it does"
if MYCELIUM_ASKER=person "${provider}" read "${third}" "${from}" >/dev/null 2>&1; then
  fail "it had ${third} read ${from} while ${from} was being released"
fi
exec {held}>&-
[[ ! -s "${ASKED}" && ! -e "${places}/${third}/reads" && "$(wc -l <"${stops}")" = "${lines}" ]] ||
  fail "a read refused for a release asked the cloud something or wrote something down"
"${provider}" release "${from}" || fail "it refused the release of ${from} once no read held it"
[[ ! -e "${CLOUD}/${from}" && ! -e "${places}/${from}" ]] || fail "its release of ${from}, no read holding it, kept its VM or its place"
