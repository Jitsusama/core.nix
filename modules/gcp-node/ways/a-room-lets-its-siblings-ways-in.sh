# shellcheck shell=bash
# The ways the node holds (node-ways-read.sh, $1) become the node's links,
# the hosts it knows and let-in lines ending ` ways-peer`, each dial
# of a way heard from the maker named beneath it and no other, and each
# let-in line naming whom its way was heard from (20JEF4 b4df5fe0,
# c1bf6ff5, cd378c61), for every way
# but the room's own and its maker's whose name home's lines don't let
# in, whose address the bar neither dials nor knows, whose address is
# inner and the first of its name and address. The keys' other lines
# stay as they were, in
# order, with the file's mode; each file is written whole and only on a
# change; a way gone is taken out, said with whom it was heard from; the
# bar's lock is held for the run; no keys kept yet makes no folder; a
# maker's name that can't be read takes no way and lets none in; and a
# name or realm not a room's ends in error, writing nothing (KP0L6A
# 0af2c604, PUR3W9 0d831460, HBZALA fee457a0). The bar's folder is laid
# as on a machine: home's hosts in root/known_hosts.home, and known_hosts
# the join the bar's hosts-write makes of them and the reader's own; the
# reader is given the one the program reads ($2, below the bar's
# folder), so a run after the join takes none of its own let-ins out
# (PUR3W9 1ee94bc4, 9R6RA6 85da2a67). Run as the test's own account, so
# the keys' owner it copies is its own.
set -o errexit
set -o nounset
set -o pipefail

source=$1
barHosts=$2
here=${PWD}
fail() {
  echo "the ways read $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

mkdir said ways keys bar bar/root state elsewhere
echo made-room-1 >said/name
echo work >said/realm
echo made-room-maker >said/from
declare -A link=() host=()
for each in own a b c home known dialled public twice again maker; do
  ssh-keygen -q -t ed25519 -N '' -C '' -f "link-${each}"
  ssh-keygen -q -t ed25519 -N '' -C '' -f "host-${each}"
  link[${each}]=$(cut -d' ' -f1-2 "link-${each}.pub")
  host[${each}]=$(cut -d' ' -f1-2 "host-${each}.pub")
done
way() {
  printf '# heard from %s at 2026-12-06T03:00:00Z\n%s %s %s %s\n' \
    "$1" "$2" "$3" "${link[$4]}" "${host[$4]}"
}
{
  way made-room-1 made-room-1 10.128.0.1 own
  way made-room-maker made-room-a 10.128.0.2 a
  way made-room-a made-room-b 10.128.0.3 b
  way made-room-b made-room-home 10.128.0.4 home
  way made-room-b made-room-known 10.128.0.5 known
  way made-room-b made-room-dialled 10.128.0.6 dialled
  way made-room-b made-room-public 34.1.2.3 public
  way made-room-b made-room-a 10.128.0.8 twice
  way made-room-b made-room-again 10.128.0.2 again
  way made-room-b made-room-maker 10.128.0.11 maker
  echo 'made-room-c 10.128.0.9 not a way'
  printf '# heard from made-room-b at 2026-12-06T03:00:00Z\nMADE 10.128.0.10 x y z w\n'
} >ways/ways
mycelium=/nix/store/x-mycelium/bin/mycelium
home="restrict,pty,command=\"${mycelium} --realm work ssh --steer /var/lib/mycelium-steer --from made-room-home\" ${link[home]} room-peer"
first="restrict,pty,command=\"${mycelium} --realm work ssh --steer /var/lib/mycelium-steer --from first-home\" ${link[c]}"
printf '%s\n%s\n' "${first}" "${home}" >keys/mycelium
chmod 444 keys/mycelium
echo "10.128.0.5,10.0.0.99 ${host[known]}" >bar/root/known_hosts.home
cp bar/root/known_hosts.home bar/known_hosts
# As the bar's hosts-write joins them: home's lines, then each of the
# reader's whose address home doesn't name.
join() {
  {
    cat bar/root/known_hosts.home
    awk 'FILENAME == ARGV[1] { seen[$1] = 1; next } !($1 in seen)' \
      bar/root/known_hosts.home ways/known_hosts
  } >bar/known_hosts
}
printf 'mycelium@10.128.0.6\n# mycelium@10.128.0.6 is named made-room-dialled\n' >bar/ssh-file
runs=(env -i PATH="${PATH}" mycelium="${mycelium}" said="${here}/said"
  ways="${here}/ways/ways" out="${here}/ways" barSsh="${here}/bar/ssh-file"
  barHosts="${here}/bar/${barHosts}" keys="${here}/keys/mycelium"
  lock="${here}/keys/.lock" state="${here}/state")
peer() {
  printf 'restrict,pty,command="MYCELIUM_FROM_A_WAY=%s %s --realm work ssh --steer /var/lib/mycelium-steer --from %s" %s ways-peer\n' \
    "$3" "${mycelium}" "$1" "${link[$2]}"
}

said=$("${runs[@]}" "${BASH}" "${source}" 2>&1) ||
  fail "ends in error where it should read the ways" "${said}"
dials=$(<ways/ssh-file)
[[ ${dials} == $'mycelium@10.128.0.2\n# mycelium@10.128.0.2 is named made-room-a\nmycelium@10.128.0.3' ]] ||
  fail "dials other than the two siblings it takes, the maker's way alone named beneath it" "${dials}"
knows=$(<ways/known_hosts)
[[ ${knows} == "10.128.0.2 ${host[a]}"$'\n'"10.128.0.3 ${host[b]}" ]] ||
  fail "knows other than the two siblings' hosts" "${knows}"
kept=$(<keys/mycelium)
meant=$(printf '%s\n%s\n' "${first}" "${home}"; peer made-room-a a made-room-maker; peer made-room-b b made-room-a)
[[ ${kept} == "${meant}" ]] ||
  fail "lets in other than home's lines, in order, and the two siblings" "${kept}"
for file in ways/ssh-file ways/known_hosts keys/mycelium; do
  mode=$(stat -c %a "${file}")
  case ${file} in
    keys/*) [[ ${mode} == 444 ]] || fail "doesn't keep the keys' mode" "${mode}" ;;
    *) [[ ${mode} == 644 ]] || fail "writes ${file} not open to read" "${mode}" ;;
  esac
done
for line in "lets made-room-a in, its way heard from made-room-maker" \
  "lets made-room-b in, its way heard from made-room-a" \
  "the way to made-room-home heard from made-room-b is home's to say" \
  "the way to made-room-known heard from made-room-b is home's to say" \
  "the way to made-room-dialled heard from made-room-b is home's to say" \
  "the way to made-room-public heard from made-room-b names no inner address" \
  "a second way to made-room-a or 10.128.0.8 heard from made-room-b" \
  "a second way to made-room-again or 10.128.0.2 heard from made-room-b" \
  "the way to made-room-maker heard from made-room-b bears the maker's name" \
  "a line not under whom it was heard from is passed over" \
  "a way heard from made-room-b isn't one this room takes"; do
  [[ ${said} == *"${line}"* ]] || fail "doesn't say: ${line}" "${said}"
done
[[ ${said} != *made-room-1* ]] || fail "takes or speaks of the room's own way" "${said}"
left=$(find ways keys -mindepth 1 ! -name ways ! -name ssh-file \
  ! -name known_hosts ! -name mycelium ! -name .lock) || true
[[ -z ${left} ]] || fail "leaves a file beside what it writes" "${left}"

# Asked again with nothing changed: nothing is written, nothing said.
before=$(stat -c %i ways/ssh-file ways/known_hosts keys/mycelium)
said=$("${runs[@]}" "${BASH}" "${source}" 2>&1) ||
  fail "ends in error asked again" "${said}"
after=$(stat -c %i ways/ssh-file ways/known_hosts keys/mycelium)
[[ ${after} == "${before}" ]] || fail "writes again where nothing changed"
[[ ${said} != *lets* ]] || fail "says a let-in again" "${said}"

# The bar joins the reader's hosts to home's, which wakes the reader:
# its own hosts are not home's word, so it lets in and takes out
# nothing.
join
said=$("${runs[@]}" "${BASH}" "${source}" 2>&1) ||
  fail "ends in error after the bar's join" "${said}"
kept=$(<keys/mycelium)
meant=$(printf '%s\n%s\n' "${first}" "${home}"; peer made-room-a a made-room-maker; peer made-room-b b made-room-a)
[[ ${kept} == "${meant}" ]] ||
  fail "takes its own let-ins out once the bar joins its hosts to home's" "${kept}"
[[ ${said} != *" out, its way heard from "* ]] ||
  fail "says a take-out after the bar's join" "${said}"

# A way gone is taken out, said with whom it was heard from; home's
# lines and their order stay.
{
  way made-room-maker made-room-a 10.128.0.2 a
} >ways/ways
said=$("${runs[@]}" "${BASH}" "${source}" 2>&1) ||
  fail "ends in error with a way gone" "${said}"
kept=$(<keys/mycelium)
meant=$(printf '%s\n%s\n' "${first}" "${home}"; peer made-room-a a made-room-maker)
[[ ${kept} == "${meant}" ]] || fail "doesn't take out the way gone alone" "${kept}"
[[ ${said} == *"takes made-room-b out, its way heard from made-room-a gone"* ]] ||
  fail "doesn't say whom it takes out and whom its way was heard from" "${said}"
dials=$(<ways/ssh-file)
[[ ${dials} == $'mycelium@10.128.0.2\n# mycelium@10.128.0.2 is named made-room-a' ]] ||
  fail "still dials or names the way gone" "${dials}"

# The maker's name can't be read, gone, a link or not a name: no way
# is taken and the one let in is taken out; home's lines stay.
for maker in gone link 'Room maker' ''; do
  rm -f said/from
  case ${maker} in
    gone) ;;
    link) ln -s name said/from ;;
    *) printf '%s\n' "${maker}" >said/from ;;
  esac
  said=$("${runs[@]}" "${BASH}" "${source}" 2>&1) ||
    fail "ends in error with the maker's name ${maker:-blank}" "${said}"
  kept=$(<keys/mycelium)
  meant=$(printf '%s\n%s\n' "${first}" "${home}")
  [[ ${kept} == "${meant}" ]] ||
    fail "lets a way in with the maker's name ${maker:-blank}" "${kept}"
  [[ ! -s ways/ssh-file ]] || fail "dials a way with the maker's name ${maker:-blank}"
  [[ ${said} == *"the room's maker can't be read, so no way is taken"* ]] ||
    fail "doesn't say the maker's name ${maker:-blank} can't be read" "${said}"
  rm -f said/from
  echo made-room-maker >said/from
  "${runs[@]}" "${BASH}" "${source}" >/dev/null 2>&1 ||
    fail "ends in error with the maker's name back"
done

# The bar's lock is held for the run: with it held elsewhere, the run
# waits.
flock keys/.lock sleep 5 &
holder=$!
sleep 1
if timeout 2 "${runs[@]}" "${BASH}" "${source}" 2>/dev/null; then
  fail "doesn't wait for the bar's lock"
fi
wait "${holder}"

# No keys kept yet: the links and hosts are written, no folder nor lock
# is made, and it ends well, saying so.
rm -r keys
said=$("${runs[@]}" "${BASH}" "${source}" 2>&1) ||
  fail "ends in error before the keys are kept" "${said}"
[[ ! -e keys ]] || fail "makes the keys' folder before node-keys does"
[[ ${said} == *"no let-in keys are kept yet"* ]] ||
  fail "doesn't say no sibling is let in yet" "${said}"

# A name not a room's ends in error and writes nothing.
mkdir keys
printf '%s\n' "${first}" >keys/mycelium
echo 'Room 1' >said/name
before=$(stat -c %i ways/ssh-file keys/mycelium)
if said=$("${runs[@]}" "${BASH}" "${source}" 2>&1); then
  fail "takes a name not a room's" "${said}"
fi
after=$(stat -c %i ways/ssh-file keys/mycelium)
[[ ${after} == "${before}" ]] || fail "writes with a name not a room's"
echo "the ways read: every case holds"
