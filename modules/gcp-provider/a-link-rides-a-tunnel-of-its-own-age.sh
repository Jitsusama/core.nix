# shellcheck shell=bash
# shellcheck disable=SC2310 # held is asked for its answer: a socket no process holds is read, not a fault to stop at.
# A place's masters (provider.sh's master_start, master_age,
# master_bound and masters_of, $1): each master binds a socket of its
# own named for its start, and the place's socket is a link to the
# newest. A call rides the newest while it is younger than its bound,
# a link's five hours and any other call's eleven hours, and is given
# a master of its own past it, the older left standing to its riders
# (KP0L6A 6e1092d5, 3aa97734). A socket no process holds is cleared at
# the next start, and `masters` says each master's account, start, age,
# whether a link started it and whether it is the newest. Run against
# the functions' own text, with socat ($2) listening as a master does
# and a stand-in for ssh.
set -o errexit
set -o nounset
set -o pipefail

provider=$1
socat=$2
# The check runs the tunnels' cases one after another in one folder,
# so this one keeps its files in a folder of its own.
own=$(mktemp -d "${PWD}/rides.XXXXXX")
cd "${own}"
# What was wrong, then the file it was read in, where one is named.
fail() {
  echo "a place's masters $1" >&2
  [[ -z "${2-}" ]] || cat -- "$2" >&2
  exit 1
}

# The function $1's text, as provider.sh writes it.
text() {
  sed -n "/^$1() {\$/,/^}\$/p" "${provider}"
}
for f in master_start master_age master_bound masters_of held; do
  body=$(text "${f}")
  [[ -n "${body}" ]] || fail "have no ${f} in provider.sh"
  eval "${body}"
done
# The bound reach gives a link's call, in seconds, as its text says it:
# the cases below ask master_start with it, so a bound moved there is
# the one held to here.
rides_to=$(text reach | sed -n 's/^    fresh=\([0-9][0-9]*\)$/\1/p')
[[ "${rides_to}" =~ ^[0-9]+$ ]] || fail "read no one bound for a link in reach: ${rides_to}"

# What a machine's name opens with, which masters_of reads, as
# provider.sh takes it from its settings.
prefix=made-gcp-machine-
masters=${PWD}/ssh
now=$(date +%s)
mkdir -m 0700 "${masters}"
# Whether a master listens at the socket $1: a connection there is
# taken. The kernel's list, which held reads, can pass over a socket
# while others come and go, so the case asks the socket itself.
listens() {
  "${socat}" -u OPEN:/dev/null "UNIX-CONNECT:$1" </dev/null >/dev/null 2>&1
}
# A master standing at the socket $1, as ssh's binds it; its process
# is `stood`.
stand() {
  "${socat}" "UNIX-LISTEN:$1,fork" /dev/null </dev/null >/dev/null 2>&1 &
  stood=$!
  for _ in {1..50}; do
    ! listens "$1" || return 0
    # socat binds in a moment; five seconds is far past it.
    sleep 0.1
  done
  fail "never stood a master at $1"
}
# The stand-in ssh answers a check where a master listens at the
# ControlPath, and refuses it, as ssh does, where none does; asked
# anything else, it stands a master there. It says its words in
# ssh.words. A build's sandbox has no /usr/bin/env, so it names this
# bash.
mkdir bin
cat >bin/ssh <<SSH
#!${BASH}
printf '%s\n' "\$@" >>"${PWD}/ssh.words"
for word in "\$@"; do
  [[ "\${word}" != ControlPath=* ]] || path=\${word#ControlPath=}
done
if [[ " \$* " == *" -O check "* ]]; then
  "${socat}" -u OPEN:/dev/null "UNIX-CONNECT:\${path}" </dev/null >/dev/null 2>&1 || exit 255
  exit 0
fi
"${socat}" "UNIX-LISTEN:\${path},fork" /dev/null </dev/null >/dev/null 2>&1 &
for _ in {1..50}; do
  "${socat}" -u OPEN:/dev/null "UNIX-CONNECT:\${path}" </dev/null >/dev/null 2>&1 && exit 0
  sleep 0.1
done
exit 1
SSH
chmod +x bin/ssh
PATH=${PWD}/bin:${PATH}
# shellcheck disable=SC2329 # master_start, read from provider.sh, calls these.
answers() {
  local bound
  bound=$(master_bound "$2")
  [[ -S "${bound}" ]] && listens "${bound}"
}
# shellcheck disable=SC2329 # master_start, read from provider.sh, calls it.
reaches() { return 0; }
socket=${masters}/room-1-mycelium
count() { find "${masters}" -maxdepth 1 -type s -name "*[lm]-room-1" | wc -l; }
# Each master is named for its start second, and a name standing
# refuses another master, so a case that stands one waits for a second
# no master here is named for.
turn() {
  local stamp hex
  while :; do
    stamp=$(date +%s)
    printf -v hex '%x' "${stamp}"
    [[ -e "${masters}/${hex}l-room-1" || -e "${masters}/${hex}m-room-1" || -e "${masters}/${hex}w-room-1" ]] || return 0
    # The clock turns a second in at most one; a tenth is a fine step.
    sleep 0.1
  done
}

# The first call stands a link's master and the place's socket names it.
master_start "${socket}" true 10m '' "${rides_to}" l mycelium@room-1 -o Compression=yes
[[ -L "${socket}" ]] || fail "laid no link at the place's socket"
first=$(readlink "${socket}")
[[ "${first}" =~ ^[0-9a-f]+l-room-1$ ]] || fail "named a link's master ${first}, not its start, l and the place"
n=$(count)
[[ "${n}" = 1 ]] || fail "stood other than one master for the first call"
# A call while it is young rides it.
master_start "${socket}" true 10m '' "${rides_to}" l mycelium@room-1 -o Compression=yes
n=$(count)
to=$(readlink "${socket}")
[[ "${n}" = 1 && "${to}" = "${first}" ]] || fail "stood a second master beside a young one"

# A master 2,000 seconds old: a link begun again rides it, as it did
# the link before, and so does any other call.
old=$(printf '%x' $((now - 2000)))l-room-1
stand "${masters}/${old}"
ln -sfn "${old}" "${socket}"
master_start "${socket}" true 10m '' 39600 '' mycelium@room-1
to=$(readlink "${socket}")
[[ "${to}" = "${old}" ]] || fail "gave a call other than a link a master of its own under eleven hours"
master_start "${socket}" true 10m '' "${rides_to}" l mycelium@room-1
to=$(readlink "${socket}")
[[ "${to}" = "${old}" ]] || fail "gave a link a master of its own beside one 2,000 s old"

# A master 200 seconds past a link's bound: a link is given its own,
# and the old ones stand on; any other call rides it.
past=$(printf '%x' $((now - rides_to - 200)))l-room-1
stand "${masters}/${past}"
ln -sfn "${past}" "${socket}"
master_start "${socket}" true 10m '' 39600 '' mycelium@room-1
to=$(readlink "${socket}")
[[ "${to}" = "${past}" ]] ||
  fail "gave a call other than a link a master of its own under eleven hours"
turn
master_start "${socket}" true 10m '' "${rides_to}" l mycelium@room-1
to=$(readlink "${socket}")
[[ "${to}" != "${past}" ]] || fail "left a link on a master past its bound of ${rides_to} s"
listens "${masters}/${past}" || fail "ended an older master its riders still hold"
[[ -S "${masters}/${past}" ]] ||
  fail "took away the socket of an older master its riders still hold"
listens "${masters}/${old}" || fail "ended the oldest master, which its riders still hold"
age=$(master_age "${socket}")
((age < 5)) || fail "said a master just stood as ${age} s old"

# What masters says: both, the newest last, ages and links.
masters_of "${prefix}room-1" >said
mapfile -t said <said
[[ "${#said[@]}" -ge 2 ]] || fail "said fewer than the two masters standing" said
[[ "${said[-1]}" =~ ^mycelium\ [0-9T:Z-]+\ [0-9]+\ made-gcp-machine-room-1\ link=yes\ newest=yes\ standing$ ]] ||
  fail "didn't say the newest last, as a link's and standing" said
grep -Eq "^mycelium [0-9T:Z-]+ (199[0-9]|20[0-9][0-9]) made-gcp-machine-room-1 link=yes newest=no standing$" said ||
  fail "didn't say the older master's age and that it isn't the newest" said

# A socket no process holds is cleared at the next start.
gone=$(printf '%x' $((now - 9000)))m-room-1
stand "${masters}/${gone}"
kill "${stood}"
for _ in {1..50}; do
  listens "${masters}/${gone}" || break
  # A killed socat lets its socket go in a moment; five seconds is far past it.
  sleep 0.1
done
ln -sfn "${gone}" "${socket}"
turn
master_start "${socket}" true 10m '' "${rides_to}" l mycelium@room-1
[[ ! -e "${masters}/${gone}" ]] || fail "kept a socket no process holds"
to=$(readlink "${socket}")
[[ "${to}" != "${gone}" ]] || fail "left the place's socket naming a master gone"

# A master from before the links, bound at the place's socket itself:
# its age is its socket's, and a call past a bound of half an hour is
# given its own in place of it.
worker=${masters}/room-1-worker
stand "${worker}"
touch -h -d "@$((now - 4000))" "${worker}"
age=$(master_age "${worker}")
((age >= 3990)) || fail "read an old master's age as ${age} s, not its socket's"
master_start "${worker}" true 10m '' 39600 '' worker@room-1
[[ -S "${worker}" && ! -L "${worker}" ]] || fail "replaced an old master under eleven hours"
turn
master_start "${worker}" true 10m '' 1800 '' worker@room-1
[[ -L "${worker}" ]] || fail "left a call on an old master past its bound"
to=$(readlink "${worker}")
[[ "${to}" =~ ^[0-9a-f]+w-room-1$ ]] || fail "named a worker's master ${to}, not its start, w and the place"
echo "a place's masters let a link ride a tunnel of its own age"
