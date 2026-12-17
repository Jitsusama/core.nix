# shellcheck shell=bash
# A make ends its waits on the cloud in time to delete what it asked
# for, given a provider whose waits are seconds long (checks.nix's
# `hurried`), which a-made-machine-is-spot-and-holds-no-account.sh,
# run on the waits as they are, can't wait out: every wait there ends
# at once.
#
# - An ask about a create still being made that the cloud refuses once
#   is asked again, and the machine is made once the insert is said done.
# - An insert that never ends is asked of until the make's own end and
#   no longer, though the wait a create is given is ten times that; the
#   make fails saying the insert ran yet, with no VM nor folder left.
# - The create's wait, and each ask's, is cut to what is left of the
#   make's time as it is asked, and each ask after that end, a describe
#   of a disk and the list of a make that fails, to twenty seconds and
#   to the end those asks have together.
# - A failed make whose list is refused asks for the delete in each
#   zone it asked for a create, and says so; the zone it asked last,
#   the one that may hold the VM, before those that were out of stock.
# - An insert the cloud never says is asked of until that end too, and
#   the make fails saying it was never read, with no VM nor folder left.
# - An insert said to run and then never said again is still said to
#   run when the make fails: an ask cut off or refused doesn't undo what
#   was last read.
# - A make whose time is out before a zone is asked asks for no create,
#   and its failure says so.
# - A make killed while its delete is asked leaves its folder naming
#   the VM, its zone and its insert.
#
# Asked through the stand-in gcloud, as that check asks.
#
#   bash a-make-ends-its-waits-on-the-cloud-in-time.sh HURRIED SECONDS SPENT
#
# HURRIED is the provider whose makes have SECONDS for the cloud, and
# SPENT the one whose makes have none.
set -euo pipefail

hurried=$1 seconds=$2 spent=$3
work=$(mktemp -d)
export HOME=${work}/home XDG_STATE_HOME=${work}/state CLOUD=${work}/cloud ASKED=${work}/asked
export LC_ALL=C
mkdir -p "${HOME}" "${CLOUD}"
touch "${ASKED}"
state=${XDG_STATE_HOME}/kept-apart/gcp-provider
places=${state}/places
# The log of the image's make, as whatever publishes it keeps it, of the image the
# stand-in cloud describes.
mkdir -p "${state}"
printf '%s\n' '{"image":"made-gcp-machine-node-standin","id":"4485624313914713517"}' \
  >"${state}/images.jsonl"

fail() {
  printf 'a-make-ends-its-waits-on-the-cloud-in-time: %s\n--- gcloud was asked:\n' "$1" >&2
  cat "${ASKED}" >&2
  exit 1
}

# Whether the make of $1 left neither a VM in the cloud nor a folder
# among the places.
left_nothing() {
  local what=$1 vms folders
  vms=$(ls -A "${CLOUD}")
  [[ -z "${vms}" ]] || fail "${what} left a VM: ${vms}"
  folders=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
  [[ -z "${folders}" ]] || fail "${what} left its folder: ${folders}"
}

# The seconds past a make's own end its asks after it have together,
# provider.sh's settle_within, and the second the make being checked
# began in, set before each.
settle=40
began=0

# Whether each wait the stand-in wrote down as `$1 within` was of $2
# seconds at the most, the make's own where none is given, and would
# have ended by the make's end, $3 seconds past it where given, counted
# from the second the make began in, and at least one was written down.
# A wait may end three seconds late by that count: the make sets its
# end after it starts, the stand-in reads the clock after the provider,
# and each reads it in whole seconds.
waited_in_time() {
  local what=$1 most=${2:-${seconds}} past=${3:-0} lines words at given seen=0 by
  by=$((began + seconds + past + 3))
  lines=$(grep "^${what} within	" "${ASKED}" || true)
  while IFS=$'\t' read -r _ words at; do
    [[ -n "${words}" ]] || continue
    given=${words##* }
    [[ "${given}" =~ ^[0-9]+$ && "${given}" -le "${most}" ]] ||
      fail "a ${what} was waited on for longer than the ${most} s it had: ${words}"
    [[ "${at}" =~ ^[0-9]+$ && $((at + given)) -le "${by}" ]] ||
      fail "a ${what} asked $((at - began)) s into its make was given ${given} s, past the end it had"
    seen=$((seen + 1))
  done <<<"${lines}"
  [[ "${seen}" -ge 1 ]] || fail "no ${what} was asked of the cloud"
}

# An ask the cloud refuses says nothing of the insert, which may end
# well all the same: it is asked again, and the machine is made.
began=$(date +%s)
made=$(WAITS_SAID=1 MYCELIUM_ASKER=Wait-Once SLOW=us-central1-a LATE_REFUSED_ONCE=us-central1-a \
  timeout 20 "${hurried}" make c3-standard-4-spot --lasting 600) ||
  fail "it failed a create whose insert the cloud refused to say once, and then said done"
asks=$(grep -c "^insert within	" "${ASKED}" || true)
[[ "${asks}" = 2 ]] ||
  fail "an insert refused once and then said done was asked of ${asks} times, not twice"
# Its id and its insert's name were asked for within what was left of
# the make's time, and its boot disk, after that end may have passed,
# within twenty seconds and the end such asks have.
waited_in_time id
waited_in_time operations
waited_in_time disk 20 "${settle}"
made=$(jq -r .place <<<"${made}")
MYCELIUM_ASKER=Wait-Once "${hurried}" release "${made}" ||
  fail "its release of a create whose insert was refused once failed"

# An insert that never ends is asked of until the make's own end, set
# from its start, not until the end of a second wait as long as the
# create's, which this provider puts far past the patience here. The
# make fails saying the insert ran yet, and deletes the VM.
: >"${ASKED}"
rc=0
began=$(date +%s)
said=$(WAITS_SAID=1 MYCELIUM_ASKER=Wait-Never SLOW=us-central1-a LATE_NEVER=us-central1-a \
  timeout 20 "${hurried}" make c3-standard-4-spot --lasting 600 2>&1 >/dev/null) || rc=$?
[[ "${rc}" != 0 ]] || fail "it said a create was made whose insert never ended"
[[ "${rc}" != 124 ]] ||
  fail "a make whose insert never ended was still asking of it long past the make's own end"
[[ "${said}" == *"last said RUNNING"* ]] ||
  fail "a make whose insert never ended failed without saying it ran yet: ${said}"
# The create was given what was left of the make's time as it was
# asked, not its own wait, and so was each ask; the list of the make
# that failed, twenty seconds and the end the asks after have.
waited_in_time create
waited_in_time insert
waited_in_time 'named list' 20 "${settle}"
left_nothing "a make whose insert never ended"

# An insert the cloud never says is asked of until that end too.
: >"${ASKED}"
rc=0
said=$(MYCELIUM_ASKER=Wait-Unread SLOW=us-central1-a LATE_REFUSED=us-central1-a \
  timeout 20 "${hurried}" make c3-standard-4-spot --lasting 600 2>&1 >/dev/null) || rc=$?
[[ "${rc}" != 0 ]] || fail "it said a create was made whose insert it could never read"
[[ "${rc}" != 124 ]] ||
  fail "a make whose insert it could never read was still asking long past the make's own end"
[[ "${said}" == *"last said unread"* ]] ||
  fail "a make whose insert it could never read failed without saying so: ${said}"
left_nothing "a make whose insert it could never read"

# One said to run, and never said again, is said to run yet when the
# make fails: the asks cut off or refused after don't undo what was
# read, and the last ask of an insert that runs on is the likeliest to
# be cut off. Its list is refused here too, which says nothing of where
# the VM is: the delete is asked of the zone the make asked for a
# create, and said, so the VM isn't left with no delete asked for.
: >"${ASKED}"
rc=0
said=$(MYCELIUM_ASKER=Wait-Lost SLOW=us-central1-a LATE_RUNNING=us-central1-a \
  LATE_REFUSED=us-central1-a LIST_REFUSED_ONCE=1 \
  timeout 20 "${hurried}" make c3-standard-4-spot --lasting 600 2>&1 >/dev/null) || rc=$?
[[ "${rc}" != 0 && "${rc}" != 124 ]] ||
  fail "a make whose insert ran and was then never said ended ${rc}"
[[ "${said}" == *"last said RUNNING"* ]] ||
  fail "a make forgot its insert was last said to run once an ask was refused: ${said}"
[[ "${said}" == *"can't be listed, so its delete is asked of each zone its make asked, the last first: us-central1-a"* ]] ||
  fail "a failed make whose list was refused didn't say it asked its zone for the delete: ${said}"
left_nothing "a failed make whose list was refused"

# With a zone out of stock before the one the create was asked of, the
# delete is asked of the later zone first: the earlier one holds no VM,
# and a delete that stalled there would keep the VM's own waiting past
# the node's kill.
: >"${ASKED}"
rm -f "${CLOUD}-beside/list-refused"
rc=0
said=$(MYCELIUM_ASKER=Wait-Two OUT_OF=us-central1-a SLOW=us-central1-b LATE_RUNNING=us-central1-b \
  LATE_REFUSED=us-central1-b LIST_REFUSED_ONCE=1 \
  timeout 20 "${hurried}" make c3-standard-4-spot --lasting 600 2>&1 >/dev/null) || rc=$?
[[ "${rc}" != 0 && "${rc}" != 124 ]] ||
  fail "a make out of stock in one zone, whose insert in the next was never said, ended ${rc}"
[[ "${said}" == *"the last first: us-central1-b us-central1-a"* ]] ||
  fail "a failed make whose list was refused didn't say it asked its last zone first: ${said}"
deletes=$(grep -oP '^compute\tinstances\tdelete\t.*--zone=\K[a-z0-9-]+' "${ASKED}" | tr '\n' ' ' || true)
[[ "${deletes}" = "us-central1-b us-central1-a " ]] ||
  fail "a failed make's delete was asked of ${deletes:-no zone}, not of the zone it asked last and then the one before"
left_nothing "a failed make in its second zone whose list was refused"

# A make whose time is out asks no zone for a create, which could only
# be cut off and leave a VM to delete, and says so.
: >"${ASKED}"
if said=$(MYCELIUM_ASKER=Wait-Spent timeout 20 "${spent}" make c3-standard-4-spot --lasting 600 2>&1); then
  fail "a make with no time left for the cloud made a machine"
fi
[[ "${said}" == *"not asked, the 0 s a make has for the cloud having run out"* ]] ||
  fail "a make with no time left for the cloud failed without saying so: ${said}"
! grep -q "^compute	instances	create	" "${ASKED}" ||
  fail "a make with no time left for the cloud asked for a create"
left_nothing "a make with no time left for the cloud"

# A make killed while its delete is asked, as a node's kill cuts one
# whose insert ran past its time, leaves its folder naming the VM, the
# zone its create was asked of and that create's insert, so a hand
# finds what the make never saw deleted.
: >"${ASKED}"
held=${work}/delete-held
: >"${held}"
MYCELIUM_ASKER=Wait-Killed SLOW=us-central1-a LATE_NEVER=us-central1-a DELETE_HELD=${held} \
  "${hurried}" make c3-standard-4-spot --lasting 600 >/dev/null 2>&1 &
making=$!
for _ in $(seq 1 400); do
  [[ ! -e "${held}.asked" ]] || break
  sleep 0.05 # polled, until the make asks for its delete
done
[[ -e "${held}.asked" ]] || fail "a make whose insert never ended asked for no delete"
kill -KILL "${making}"
wait "${making}" || true
# The delete asked goes through, as Compute Engine carries out one
# whose asker was killed.
rm "${held}"
for _ in $(seq 1 400); do
  vms=$(ls -A "${CLOUD}")
  [[ -n "${vms}" ]] || break
  sleep 0.05 # polled, until the delete let go ends
done
folder=$(find "${places}" -mindepth 1 -maxdepth 1 ! -name .making)
[[ -n "${folder}" ]] || fail "a make killed while its delete was asked left no folder to find it by"
name=${folder##*/}
written=$(cat "${folder}/asked" 2>&1) || true
grep -qx "${name} us-central1-a" <<<"${written}" ||
  fail "a make killed while its delete was asked left no line naming its VM and zone: ${written}"
grep -qx "${name} us-central1-a operation-insert-${name}-us-central1-a" <<<"${written}" ||
  fail "a make killed while its delete was asked left no line naming its insert: ${written}"
rm -rf "${folder}"
left_nothing "a make killed while its delete was asked"
