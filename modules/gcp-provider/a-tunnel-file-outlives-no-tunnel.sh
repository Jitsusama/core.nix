# shellcheck shell=bash
# The tunnels' files (provider.sh's sweep_tunnels, master_start,
# master_age and master_bound, $1)
# say why a link ended. The sweep never deletes a file a process still
# holds open, as a standing tunnel's bash and gcloud and a master hold
# theirs, the folder reached through a link or not, nor counts one among
# the 300 it keeps: a tunnel writes last as
# it starts, so one standing for hours was swept while it stood (20JEF4
# c8fa78ea). Past the open ones it keeps what it kept before: every file
# of the last three hours, the newest 300 of the last day, none older.
# And one that says how its WebSocket closed, or an error, is kept the
# whole day and not counted among the 300: nine tunnels cut together
# one night were swept within hours, before anyone read why (JS1WM0
# 51cdbbca).
# A master is dialled with its own words kept in the file it is given,
# and one ended here for its silence is said in one line, on the error
# output and in that file (KP0L6A 28cb4922). Run against the functions'
# own text, with a stand-in for ssh.
set -o errexit
set -o nounset
set -o pipefail

provider=$1
# What was wrong, then the file it was read in, where one is named.
fail() {
  echo "the tunnels' files $1" >&2
  [[ -z "${2-}" ]] || cat -- "$2" >&2
  exit 1
}

# The function $1's text, as provider.sh writes it.
text() {
  sed -n "/^$1() {\$/,/^}\$/p" "${provider}"
}
for f in sweep_tunnels open_tunnel_files master_start master_age master_bound; do
  body=$(text "${f}")
  [[ -n "${body}" ]] || fail "have no ${f} in provider.sh"
  eval "${body}"
done

# The state folder is reached through a link, as a home's may be, so
# the files are named by another path than the kernel's.
now=$(date +%s)
mkdir -m 0700 lies
ln -s lies state
tunnels=${PWD}/state
# 303 files not written in four hours, a second apart, so the newest
# 300 of them are kept and the three oldest swept.
for i in $(seq 1 303); do
  touch -d "@$((now - 14400 - i))" "${tunnels}/room-${i}.log"
done
# Two older still, one past a day, each held open as a standing tunnel
# holds its file, and one past a day that nothing holds.
touch -d "@$((now - 18000))" "${tunnels}/standing.log"
touch -d "@$((now - 90000))" "${tunnels}/standing-a-day.log"
touch -d "@$((now - 90000))" "${tunnels}/gone-a-day.log"
# Older than every room file, past the 300: two that say how their
# tunnel ended, kept, and one past a day that does, swept.
echo 'INFO: Received WebSocket Close message [104: 104].' >"${tunnels}/reset.log"
touch -d "@$((now - 15000))" "${tunnels}/reset.log"
echo 'ERROR: [0] Error during local connection to [stdin]' >"${tunnels}/failed.log"
touch -d "@$((now - 15001))" "${tunnels}/failed.log"
echo 'INFO: Received WebSocket Close message [104: 104].' >"${tunnels}/reset-a-day.log"
touch -d "@$((now - 90000))" "${tunnels}/reset-a-day.log"
# Each holds its file for the sweep's run and is ended after it; sixty
# seconds is far past a sweep of three hundred files.
sleep 60 2>>"${tunnels}/standing.log" &
standing=$!
sleep 60 2>>"${tunnels}/standing-a-day.log" &
standing_a_day=$!
sweep_tunnels
kill "${standing}" "${standing_a_day}"
[[ -e "${tunnels}/standing.log" ]] || fail "swept a file its tunnel still holds open"
[[ -e "${tunnels}/standing-a-day.log" ]] || fail "swept a file past a day its tunnel still holds open"
[[ ! -e "${tunnels}/gone-a-day.log" ]] || fail "kept a file past a day that nothing holds"
for i in 301 302 303; do
  [[ ! -e "${tunnels}/room-${i}.log" ]] || fail "kept room-${i}.log, past the newest 300 not held open"
done
[[ -e "${tunnels}/room-300.log" && -e "${tunnels}/room-1.log" ]] ||
  fail "swept one of the newest 300, counting files held open or telling among them"
[[ -e "${tunnels}/reset.log" ]] || fail "swept, within a day, a file saying how its WebSocket closed"
[[ -e "${tunnels}/failed.log" ]] || fail "swept, within a day, a file saying an error"
[[ ! -e "${tunnels}/reset-a-day.log" ]] || fail "kept a telling file past a day"
# A file of the last three hours is kept, whatever the count.
touch "${tunnels}/fresh.log"
sweep_tunnels
[[ -e "${tunnels}/fresh.log" ]] || fail "swept a file of the last three hours"

# The stand-in ssh says its words, one to a line, in ssh.words. A
# build's sandbox has no /usr/bin/env, so it names this bash.
mkdir bin
echo "#!${BASH}" >bin/ssh
cat >>bin/ssh <<'SSH'
printf '%s\n' "$@" >>"${PWD}/ssh.words"
echo -- >>"${PWD}/ssh.words"
SSH
chmod +x bin/ssh
PATH=${PWD}/bin:${PATH}
# The master answers its check and no word comes back through it, so it
# is ended and one dialled anew, which answers.
# shellcheck disable=SC2329 # master_start, read from provider.sh, calls these.
answers() { return 0; }
reaches() { return 2; }
held() { return 1; }
socket=${PWD}/socket
master_start "${socket}" true 10m "${tunnels}/room-master.log" 39600 '' mycelium@room -o Compression=yes 2>said
mapfile -t said <said
[[ "${#said[@]}" = 1 ]] || fail "said other than one line for a master ended" said
[[ "${said[0]}" =~ ^gcp-provider:\ ended\ the\ master\ for\ mycelium@room\ at\ .*:\ no\ word\ came\ back ]] ||
  fail "didn't say a master was ended, for whom and why" said
grep -qxF "${said[0]}" "${tunnels}/room-master.log" || fail "didn't keep the ended line in the master's file" "${tunnels}/room-master.log"
grep -qx -- -O ssh.words || fail "never ended the silent master" ssh.words
grep -qx -- -E ssh.words || fail "dialled the master without -E" ssh.words
grep -qxF "${tunnels}/room-master.log" ssh.words || fail "dialled the master without its kept file" ssh.words
grep -qx -- Compression=yes ssh.words || fail "dropped the dial's own options" ssh.words
# With no file to keep, the master is dialled as before, and nothing
# but the ended line is said.
: >ssh.words
master_start "${socket}" true 10m '' 39600 '' mycelium@room -o Compression=yes 2>said
! grep -qx -- -E ssh.words || fail "dialled a master with -E and no file" ssh.words
mapfile -t said <said
[[ "${#said[@]}" = 1 ]] || fail "said other than one line for a master ended with no file" said
echo "the tunnels' files outlive no tunnel and say a master ended"
