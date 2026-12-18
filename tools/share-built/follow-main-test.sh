# shellcheck shell=bash
# follow-main' test: over a made repository of seven first-parent mains,
# records for six of them and for a commit that is no main, and stand-ins
# for share-built, the store, nix, the push, the listing, the carry and
# the program a build runs through, it runs the follower and holds it to
# what it does at each record: the newest main first, none with no
# record, one that is no main or merged over three hours before left and
# said; a row for each call, with the second the listing says its paths
# stood, written at once with none where they don't stand yet and once
# more when they do, for an older call's path as well and never for one
# share-built's list holds from days ago; one row and no wait where the
# push was cut short, a failed call made again; the build of what a main
# falling to this machine lacks, through the program given, a kernel
# beneath its checks with it, each lacking output by name and none named
# debug, and none for a main merged over an hour before or falling to
# another machine; a kernel and a Qt module this store built and signed
# handed on once, and one bearing another's signature only where no key
# is given; a row for a merge that moved a kernel patch; the rows carried,
# and not twice in five minutes; a row left waiting at a restart waited
# for again; a listing that fails said once; a second follower in the
# folder ending; and newest-put, beside it, reading the rows it wrote.
#
#   bash follow-main-test.sh FOLLOW-MAIN
set -euo pipefail
script=$(readlink -f "$1")
beside=$(readlink -f "${BASH_SOURCE[0]}")
beside=${beside%/*}

work=$(mktemp -d "${TMPDIR:-/tmp}/follow-main-test.XXXXXX")
follower=''
# Ends the follower begun last, by the group setsid gave it, so no wait
# of its own outlives the test.
stop() {
  if [ -n "$follower" ]; then kill -- "-$follower" 2> /dev/null || true; fi
  follower=''
}
trap 'stop; rm -rf "$work"' EXIT
cd "$work"
rows=$work/kept/puts.tsv
log=$work/kept/follow.log

fail() {
  printf '%s\n' "$*" "the rows:" >&2
  sed 's/^/  /' "$rows" >&2 || true
  printf '%s\n' "follow.log:" >&2
  sed 's/^/  /' "$log" >&2 || true
  printf '%s\n' "the calls of share-built, the build and the push:" >&2
  sed 's/^/  /' calls through-calls nix-calls push-calls >&2 || true
  exit 1
}

# The follower's every wait is a sleep, which the stand-in on its path
# cuts to a tenth of a second; the test's own looks use the real one.
sleep=$(command -v sleep)
# Looks each tenth of a second until the words after the first hold, and
# fails with the first once two minutes of looks have passed or the
# follower begun has ended.
await() {
  local what=$1 looks=1200
  shift
  while ! "$@"; do
    looks=$((looks - 1))
    [ "$looks" -gt 0 ] || fail "after two minutes of looks, still not: $what"
    if [ -n "$follower" ] && ! kill -0 "$follower" 2> /dev/null; then
      fail "the follower ended before: $what"
    fi
    "$sleep" 0.1
  done
}

mkdir bin tool home store nixstore cache hub conf unsigned beneath lacked
export HOME=$work/home FOLLOW_MAIN_TEST=$work
unset XDG_CACHE_HOME XDG_STATE_HOME
# Git reads no settings but the made repository's own, as in a check's
# build, where there are none: a machine's would sign each made commit.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
records=$HOME/.cache/changed-checks
state=$HOME/.local/state/share-built
mkdir -p "$records" "$state"
cp "$script" tool/follow-main.sh
echo 'secret-key-files = /a/key' > conf/nix.conf
echo 'substituters = https://cache.example.org' > unsigned/nix.conf

# The path of a main's N-th output, as every stand-in spells it.
printf '#!%s\n' "$BASH" > bin/out
cat >> bin/out << 'EOF'
printf '/nix/store/%s%s-out-%s\n' "${1:0:31}" "$2" "${1:0:8}"
EOF
printf '#!%s\nexec %s 0.1\n' "$BASH" "$sleep" > bin/sleep

# share-built: hands on the main's N-th output at its N-th call and puts
# it in the cache at once, but for a main a file under held-back names,
# whose output the test puts. For a main under nothing it hands on
# nothing, for one under cut-short its push is cut short, and the first
# call for one under fails-first fails as one did under load. One under
# put-before has its output listed as put before the call, and the first
# call for one under held-once finds another run holding the store's
# hand-on lock.
cat > tool/share-built.sh << 'EOF'
set -euo pipefail
at=$FOLLOW_MAIN_TEST
main=$1
calls=$(grep -c "^$main " "$at/calls" 2> /dev/null || true)
calls=${calls:-0}
printf '%s %s\n' "$main" "${SHARE_BUILT_LARGEST:-unset}" >> "$at/calls"
if [ -e "$at/fails-first/$main" ] && [ "$calls" = 0 ]; then
  echo "share-built: handed on nothing: a step of its own ended 123 at line 469"
  exit 0
fi
if [ -e "$at/held-once/$main" ] && [ "$calls" = 0 ]; then
  echo "share-built: handed on nothing: another share-built hands on or bounds this store's" \
    "outputs now"
  exit 0
fi
if [ -e "$at/nothing/$main" ]; then
  echo "share-built: handed on nothing: this store built nothing of ${main:0:12}'s that it" \
    "hasn't handed on; closures asked in 0 s"
  exit 0
fi
path=$("$at/bin/out" "$main" "$calls")
printf '%s\n' "$path" >> "$HOME/.local/state/share-built/handed-on"
hash=${path##*/}
if [ -e "$at/put-before/$main" ]; then
  cp "$at/put-before/$main" "$at/cache/${hash%%-*}.narinfo"
elif [ ! -e "$at/held-back/$main" ]; then
  : > "$at/cache/${hash%%-*}.narinfo"
fi
if [ -e "$at/cut-short/$main" ]; then
  echo "share-built: handed on 1 of ${main:0:12}'s 9 outputs this store built; bash didn't" \
    "end within 900 s, so the rest are dropped until a later run; closures asked in 0 s"
  exit 0
fi
echo "share-built: handed on 1 of ${main:0:12}'s outputs this store built; closures asked in 0 s"
EOF

# The store: a record's first derivation rests on its second; beneath a
# second lies what a file under beneath says; the first makes the main's
# 0th output, the second its 1st and a 9th, a kernel an out, a dev and a
# debug, any other an out and a debug; and an output is lacking where a
# file under lacked names it or it is a debug.
printf '#!%s\n' "$BASH" | tee bin/nix-store bin/nix bin/through bin/carry bin/listing > bin/push
cat >> bin/nix-store << 'EOF'
set -euo pipefail
at=$FOLLOW_MAIN_TEST
case "$1 $2" in
'--query --references')
  shift 2
  for path in "$@"; do
    if [[ $path == *-a.drv ]]; then printf '%s\n' "${path%-a.drv}-b.drv" "$path"; fi
  done
  ;;
'--query --requisites')
  shift 2
  for path in "$@"; do
    printf '%s\n' "$path"
    if [ -e "$at/beneath/${path##*/}" ]; then cat "$at/beneath/${path##*/}"; fi
  done
  ;;
'--query --outputs')
  shift 2
  for path in "$@"; do
    main=${path##*/}
    case $path in
    *-a.drv) "$at/bin/out" "${main%-a.drv}" 0 ;;
    *-b.drv)
      "$at/bin/out" "${main%-b.drv}" 1
      "$at/bin/out" "${main%-b.drv}" 9
      ;;
    */*-linux-*.drv) printf '%s\n' "${path%.drv}" "${path%.drv}-dev" "${path%.drv}-debug" ;;
    *) printf '%s\n' "${path%.drv}" "${path%.drv}-debug" ;;
    esac
  done
  ;;
'--check-validity --print-invalid')
  shift 3
  for path in "$@"; do
    if [ -e "$at/lacked/${path##*/}" ] || [[ $path == *-debug ]]; then printf '%s\n' "$path"; fi
  done
  ;;
*) exit 2 ;;
esac
EOF
# nix: of a path in the made store, what its file says of its bytes and
# signatures; any other words are a build, kept as asked.
cat >> bin/nix << 'EOF'
set -euo pipefail
at=$FOLLOW_MAIN_TEST
if [ "$1" != path-info ]; then
  printf '%s\n' "$*" >> "$at/nix-calls"
  exit 0
fi
printf '%s\n' "${*: -1}" >> "$at/asked-of"
path=${*: -1}
[ -e "$path" ]
printf '%s %s\n' "$path" "$(< "$path")"
EOF
cat >> bin/through << 'EOF'
printf '%s\n' "$*" >> "$FOLLOW_MAIN_TEST/through-calls"
exec "$@"
EOF
# The carry lands each file in a folder of its own, named in the order
# they came.
cat >> bin/carry << 'EOF'
set -euo pipefail
at=$FOLLOW_MAIN_TEST
printf '%s\n' "$*" >> "$at/carry-calls"
printf -v landed '%s/hub/carry-%06d/rows' "$at" "$(wc -l < "$at/carry-calls")"
mkdir -p "$landed"
cp "$1" "$landed/"
EOF
# The listing fails at its first two calls, as one does where the cache
# isn't reached, and then says every narinfo as put at the one time, but for
# one whose file says a time of its own.
cat >> bin/listing << 'EOF'
set -euo pipefail
at=$FOLLOW_MAIN_TEST
echo listed >> "$at/listings"
if [ "$(wc -l < "$at/listings")" -le 2 ]; then
  echo "ERROR: the cache was not reached" >&2
  exit 1
fi
for narinfo in "$at"/cache/*.narinfo; do
  if [ -s "$narinfo" ]; then
    printf '%s %s\n' "${narinfo##*/}" "$(< "$narinfo")"
  elif [ -e "$narinfo" ]; then
    printf '%s %s\n' "${narinfo##*/}" "$(< "$at/stamp")"
  fi
done
EOF
# The push says what it was handed and puts each in the cache at once.
cat >> bin/push << 'EOF'
printf '%s\n' "$*" >> "$FOLLOW_MAIN_TEST/push-calls"
for path in "$@"; do
  hash=${path##*/}
  : > "$FOLLOW_MAIN_TEST/cache/${hash%%-*}.narinfo"
done
EOF
chmod +x bin/*
export PATH=$work/bin:$PATH

# The mains, oldest first: one merged over three hours ago, one over an
# hour ago, then five inside the hour, of which m1's merge moves a kernel
# patch and m3's a document; and a commit on a branch off m1.
now=$(date +%s)
later=$((now + 1000))
date -u -d "@$later" +%FT%TZ > stamp
git init --quiet --initial-branch main repo
git -C repo config uploadpack.allowfilter true
commit() {
  GIT_AUTHOR_DATE="@$1" GIT_COMMITTER_DATE="@$1" git -C repo -c user.name=test \
    -c user.email=test@example.org commit --quiet --allow-empty --message "$2"
  git -C repo rev-parse HEAD
}
moves() {
  mkdir -p "repo/${1%/*}"
  echo moved > "repo/$1"
  git -C repo add "$1"
}
old=$(commit $((now - 20000)) old)
m5=$(commit $((now - 5000)) m5)
m0=$(commit $((now - 1500)) m0)
m4=$(commit $((now - 1200)) m4)
moves modules/kernel/a-fix.patch
m1=$(commit $((now - 900)) m1)
m2=$(commit $((now - 600)) m2)
moves docs/kernel.md
m3=$(commit $((now - 300)) m3)
git -C repo checkout --quiet -b side "$m1"
side=$(commit $((now - 100)) side)
git -C repo checkout --quiet main

# Each record names two derivations, of which the store holds the first.
for main in "$old" "$m5" "$m0" "$m4" "$m1" "$m3" "$side"; do
  printf '{"check":"%s/%s-a.drv","other":"%s/%s-b.drv"}\n' "$work/store" "$main" \
    "$work/store" "$main" > "$records/$main-x86_64-linux.json"
  : > "store/$main-a.drv"
done
touch -d "@$((now - 700))" "$records/$side-x86_64-linux.json"
mkdir fails-first nothing cut-short held-back put-before held-once
date -u -d "@$((now - 4000))" +%FT%TZ > "put-before/$m5"
: > "held-once/$m5"
: > "fails-first/$m1"
: > "held-back/$m1"
: > "nothing/$m0"
: > "cut-short/$m4"

# Beneath the newest main lie a kernel, whose out and dev the store
# lacks, and a Qt module, whose out it holds and whose debug it lacks; no
# check names either. Its 0th output is lacking too.
# What a path's name opens with, as thirty-two of one letter.
letters() {
  local run
  printf -v run '%32s' ''
  printf '%s' "${run// /$1}"
}
kernel=$(letters m)
kernel=/nix/store/$kernel-linux-7.3.6
qtbase=$(letters n)
qtbase=/nix/store/$qtbase-qtbase-6.12.0
printf '%s\n' "$kernel.drv" "$qtbase.drv" > "beneath/$m3-b.drv"
lacking=$(bin/out "$m3" 0)
: > "lacked/${lacking##*/}"
: > "lacked/${kernel##*/}"
: > "lacked/${kernel##*/}-dev"

# The made store: a kernel built and signed here; one fetched; a Qt
# module built here that the cache lists; one built here past 1024 MiB;
# one built here bearing no signature of the key; a Qt module built and
# signed here; then a derivation, a lock and a name that is neither's.
ours='23000000 ultimate key-1:signature'
signed=$(letters a)-linux-7.3.6
fetched=$(letters b)-linux-7.3.6-modules
listed=$(letters c)
large=$(letters d)-linux-7.3.6-dev
unsigned=$(letters f)-linux-7.3.6-modules-shrunk
module=$(letters g)-qtbase-6.12.0
derivation=$(letters i)-linux-7.3.6.drv
lock=$(letters j)-linux-7.3.6.lock
neither=$(letters k)-hello-2.12
echo "$ours" > "nixstore/$signed"
echo '23000000 cache.example.org-1:signature' > "nixstore/$fetched"
echo "$ours" > "nixstore/$listed-qtdeclarative-6.12.0"
: > "cache/$listed.narinfo"
echo '2097152000 ultimate key-1:signature' > "nixstore/$large"
echo '23000000 ultimate' > "nixstore/$unsigned"
echo "$ours" > "nixstore/$module"
echo "$ours" > "nixstore/$derivation"
echo "$ours" > "nixstore/$lock"
echo "$ours" > "nixstore/$neither"

# An older call handed on m0's 1st output, which the cache doesn't hold
# yet; and share-built's list holds, from days ago, the newest main's
# 9th, which never reached the cache.
waited=$(bin/out "$m0" 1)
never=$(bin/out "$m3" 9)
# An older call handed on m1's 9th too, so m1's row waits for two paths.
also=$(bin/out "$m1" 9)
printf '%s\n' "$waited" "$never" "$also" > "$state/handed-on"
mkdir -p kept/logs
printf '%s\n' "$waited" "$also" > kept/logs/an-older-call.1.handed

export FOLLOW_MAIN_LISTING=$work/bin/listing FOLLOW_MAIN_FOLDER=$work/kept
export FOLLOW_MAIN_FROM=$work/repo FOLLOW_MAIN_NAME=builder-1
export FOLLOW_MAIN_THROUGH=$work/bin/through FOLLOW_MAIN_CARRY=$work/bin/carry
export FOLLOW_MAIN_SIGNED_BY=key-1 FOLLOW_MAIN_LIST_AGE=0 FOLLOW_MAIN_CARRY_EACH=0
# A row waits for longer than the test runs, so one written only when
# its wait ends is never seen.
export FOLLOW_MAIN_WAITS=3000000
export NIX_STORE_DIR=$work/nixstore NIX_CONF_DIR=$work/conf

# Begins the follower in a group of its own, and keeps the group's name,
# which is the pid it says as it begins.
begins() {
  local said
  said=$(grep -c ' begins, pid ' "$log" 2> /dev/null || true)
  setsid bash tool/follow-main.sh -- "$work/bin/push" &
  await "the follower saying that it begins" begun "$((${said:-0} + 1))"
  follower=$(sed -n 's/.* begins, pid \([0-9]*\),.*/\1/p' "$log" | tail -n 1)
}
begun() {
  local said
  said=$(grep -c ' begins, pid ' "$log" 2> /dev/null || true)
  [ "${said:-0}" -ge "$1" ]
}
# Reads the rows of the main $1 and the kind $2 into found, how many
# they are into count, and the second that the first, the second and the
# last of them say into first, second and last.
found=''
count=0
first=''
second=''
last=''
read_rows() {
  found=$(awk -F '\t' -v main="$1" -v kind="$2" '$1 == main && $8 == kind' "$rows")
  count=$(grep -c . <<< "$found" || true)
  first=$(sed -n 1p <<< "$found" | cut -f 5)
  second=$(sed -n 2p <<< "$found" | cut -f 5)
  last=$(tail -n 1 <<< "$found" | cut -f 5)
}
# Whether a row of the main $1 and the kind $2 says no second.
waits() {
  awk -F '\t' -v main="$1" -v kind="$2" '
    $1 == main && $8 == kind && $5 == 0 { found = 1 }
    END { exit !found }' "$rows" 2> /dev/null
}
# Whether $1 mains and kinds have a row, $2 of them one that says a second.
settled() {
  local counts
  counts=$(awk -F '\t' '
    { rows[$1 "\t" $8] = 1 }
    $5 > 0 { stand[$1 "\t" $8] = 1 }
    END { print length(rows), length(stand) }' "$rows" 2> /dev/null || true)
  [ "$counts" = "$1 $2" ]
}
# Whether the carry that landed last holds every row.
carried() {
  local newest
  newest=$(find hub -name 'puts-*.tsv' | sort | tail -n 1)
  [ -n "$newest" ] && cmp -s "$rows" "$newest"
}

begins
# m1's output and the older call's reach the cache only once their rows
# say they are waited for.
await "a row that waits for m1's path" waits "$m1" had
await "a row of m0 that waits for the older call's path" waits "$m0" had
read_rows "$m1" had
first_of_m1=$first
read_rows "$m0" had
first_of_m0=$(cut -f 5-6 <<< "$found")
# The older call's is listed as put when that call was made, before m0
# was handed on for. Eleven mains and kinds have rows by the end, and
# all say a second but m4's had, whose push was cut short, m1's wide,
# and until its paths are put m1's had and built.
hash=${waited##*/}
date -u -d "@$((now - 2000))" +%FT%TZ > "cache/${hash%%-*}.narinfo"
await "every row but m1's and the two that never stand saying its second" settled 11 7
# m1's two rows alone look now. Its 1st output is put, and by the fifth
# listing after, one of the two has made three: the first may have begun
# before the put, the second read it, and the third began only once the
# look that made the second had ended.
looks_before=$(wc -l < listings)
held_back=$(bin/out "$m1" 1)
hash=${held_back##*/}
date -u -d "@$((now + 500))" +%FT%TZ > "cache/${hash%%-*}.narinfo"
# How many mains and kinds have a row that says a second.
standing() {
  awk -F '\t' '$5 > 0 { stand[$1 "\t" $8] = 1 } END { print length(stand) }' "$rows"
}
looked_again() {
  local listings stand
  listings=$(wc -l < listings)
  stand=$(standing)
  [ "$listings" -ge $((looks_before + 5)) ] || [ "$stand" != 7 ]
}
await "a row of m1 looking again with one of its two paths listed" looked_again
stand=$(standing)
[ "$stand" = 7 ] || fail "a row said a second while a path it waits for wasn't listed"
# Its 9th is put later than its 1st, and the rows say the later second.
hash=${also##*/}
: > "cache/${hash%%-*}.narinfo"
await "every row but the two that never stand saying its second" settled 11 9
await "the commit that is no main being left" test -e "kept/done/$side"
await "the last carry holding every row" carried
stop

first_call=$(head -n 1 calls)
[ "$first_call" = "$m3 1024" ] ||
  fail "the newest main with a record wasn't handed on for first, with 1024 MiB as the largest"
grep -q "^$m1 " calls || fail "an older main with a record wasn't handed on for"
if grep -q "^$m2 " calls; then fail "a main with no record was handed on for"; fi
if ! grep -q 'no main' "kept/done/$side" || grep -q "^$side " calls; then
  fail "a commit that is no first-parent main wasn't left and said"
fi
if ! grep -q '^left' "kept/done/$old" || grep -q "^$old " calls; then
  fail "a main merged over three hours before its record was met wasn't left and said"
fi
mains=$(cut -f 1 "$rows" | sort -u | grep -c . || true)
[ "$mains" = 5 ] || fail "not each of the five mains handed on for has a row, but $mains"
largest=$(cut -d ' ' -f 2 calls | sort -u)
[ "$largest" = 1024 ] || fail "share-built wasn't asked with 1024 MiB as its largest at every call"

built_as="build --no-link --keep-going $work/store/$m3-a.drv^* $kernel.drv^out,dev"
grep -qxF "timeout --kill-after=10 5400 nix $built_as" through-calls ||
  fail "the newest main wasn't built through the program given, with ninety minutes for a kernel"
grep -qxF "$built_as" nix-calls ||
  fail "the build didn't ask for the check's derivation and the kernel's lacking outputs by name"
if grep -q 'debug\|qtbase' nix-calls; then fail "an output named debug was built for"; fi
if grep -q -- '-b\.drv' nix-calls; then fail "what no other check builds on was built"; fi
read_rows "$m3" built
paths=$(cut -f 6 <<< "$found")
calls_of=$(grep -c "^$m3 " calls || true)
if [ "$paths" != 1 ] || [ "$calls_of" != 2 ] ||
  ! grep -q 'built for 3 outputs lacking of 2 derivations, the build ended 0' <<< "$found"; then
  fail "the built main has no row saying what was built, handed on again: $found"
fi
read_rows "$m1" built
if grep -q "$m1" nix-calls || ! grep -q 'nothing to build' <<< "$found"; then
  fail "a main whose outputs all stand was built, or its row doesn't say nothing was: $found"
fi
read_rows "$m5" built
if [ "$count" != 0 ] || ! grep -q "main ${m5:0:12}: no build, merged 83 min" "$log"; then
  fail "a main merged over an hour before its record was met was built for, or it isn't said"
fi
calls_of=$(grep -c "^$m5 " calls || true)
read_rows "$m5" had
if [ "$calls_of" != 2 ] || grep -q 'another share-built' <<< "$found"; then
  fail "a call that found the store's hand-on lock held wasn't made again: $found"
fi
handed_at=$(cut -f 4 <<< "$found")
if [ "$count" != 1 ] || [ "$last" != "$handed_at" ]; then
  fail "a main merged over an hour before wasn't handed on for, or its row says its path" \
    "stood before the call that handed it on ended: $found"
fi

read_rows "$m3" had
if [ "$last" != "$later" ] || [ "$count" -gt 2 ]; then
  fail "the newest main's row doesn't say the second the listing gives its narinfo: $found"
fi
said="so no row can say a second until one succeeds: ERROR: the cache was not reached"
times=$(grep -c "$said" "$log" || true)
[ "$times" = 1 ] || fail "a listing that failed was said $times times, not once"
unordered=$(awk -F '\t' '$2 !~ /^[0-9]+$/ || $2 >= $4' "$rows")
[ -z "$unordered" ] ||
  fail "a row doesn't name its main's merge second before the second handed on: $unordered"
[ "$first_of_m1" = 0 ] ||
  fail "a path not yet in the cache didn't give a row with no second at once: $first_of_m1"
read_rows "$m1" had
if [ "$second" != "$later" ] || [ "$count" != 2 ]; then
  fail "the row wasn't written once more, and no third time, when its path stood: $found"
fi
[ "$first_of_m0" = $'0\t0' ] ||
  fail "a main with nothing new didn't wait for an older call's path: $first_of_m0"
read_rows "$m0" had
handed_at=$(sed -n 2p <<< "$found" | cut -f 4)
[ "$second" = "$handed_at" ] ||
  fail "a main with nothing new wasn't said to stand once the older call's path did, and no" \
    "sooner than it was handed on for: $found"
read_rows "$m4" had
[ "$count $first" = '1 0' ] ||
  fail "a push cut short didn't give one row with no second and no wait: $found"
cut -f 9 "$rows" | grep -qx '1 of 2' || fail "the store's share of the record isn't said"
calls_of=$(grep -c "^$m1 " calls || true)
if [ "$calls_of" != 2 ] || grep -q 'ended 123' "$rows" ||
  ! grep -q 'ended 123 at line 469; it is handed on for again' "$log"; then
  fail "a call that failed wasn't made again, or gave a row"
fi

read_rows "$m1" wide
said=$(cut -f 5,10 <<< "$found")
[ "$said" = $'0\twide rebuild: the merge moved modules/kernel/a-fix.patch' ] ||
  fail "a main whose merge moved a kernel patch has no wide row with no second: $found"
times=$(grep -c 'the merge moved' "$rows" || true)
[ "$times" = 1 ] || fail "a main whose merge moved another file has a wide row"
pushed=$(< push-calls)
[ "$pushed" = "$work/nixstore/$signed $work/nixstore/$module" ] ||
  fail "not only the kernel and the Qt module built and signed here were handed on, once: $pushed"
read_rows "$m3" wide
said=$(cut -f 1,5,6,10 <<< "$found")
handed_on='wide rebuild: handed on 2 outputs this store built: linux-7.3.6 qtbase-6.12.0'
[ "$said" = "$m3"$'\t'"$later"$'\t2\t'"$handed_on" ] ||
  fail "their wide row doesn't name the newest main and the second they stood: $found"
asked_of=$(sed 's|.*/||' asked-of | sort | tr '\n' ' ')
[ "$asked_of" = "$signed $fetched $large $unsigned $module " ] ||
  fail "the store wasn't asked once of each kernel and Qt module the cache doesn't list," \
    "as one pass in five minutes asks: $asked_of"
given=$(sort -u carry-calls)
[ "$given" = "$work/kept/rows/puts-builder-1.tsv" ] ||
  fail "the carry wasn't given the file of this machine's rows, but $given"

# newest-put reads the carries as they landed: the newest main put is the
# newest whose every row says a second, and the kernel and Qt module are
# a wide rebuild put after the merge that moved the patch.
line=$(bash "$beside/newest-put.sh" hub)
if [[ $line != "newest-put: newest main put ${m3:0:12}, merged "* ]] ||
  [[ $line != *"; wide rebuild put "*" (2 outputs: linux-7.3.6 qtbase-6.12.0)" ]]; then
  fail "newest-put doesn't read the follower's rows as it wrote them: $line"
fi

# A restart. m2's row was left waiting, and its path stands by now, put
# before the call that handed it on ended, as one an earlier call
# carried is. The newest main is handed on for again and falls to the
# other of two machines, and m4's hand-on was begun and not ended; the
# last carry is seconds old; no key is given, so what this store built is
# handed on whoever signed it; and the kernel handed on is listed no more.
left=$(bin/out "$m2" 0)
hash=${left##*/}
date -u -d "@$((now - 500))" +%FT%TZ > "cache/${hash%%-*}.narinfo"
printf '%s\n' "$left" > "kept/logs/$m2.1.all"
printf '%s\t%s\t%s\t%s\t0\t1\tbuilder-1\thad\t1 of 2\tshare-built: handed on 1\n' "$m2" \
  $((now - 600)) $((now - 100)) $((now - 50)) >> "$rows"
read_rows "$m3" had
before=$count
builds=$(grep -c . nix-calls || true)
rm "kept/done/$m3" kept/wide.last "cache/${signed%%-*}.narinfo"
echo 'begun 1' > "kept/done/$m4"
: > carry-calls
touch kept/carry.last
unset FOLLOW_MAIN_SIGNED_BY
export FOLLOW_MAIN_CARRY_EACH=300 FOLLOW_MAIN_OF=2
FOLLOW_MAIN_TURN=$(((16#${m3:0:7} + 1) % 2))
export FOLLOW_MAIN_TURN
# Whether the newest main has a row more than before, the push was
# called a second time and share-built a second time for m4.
again() {
  local had pushes calls
  had=$(awk -F '\t' -v main="$m3" '$1 == main && $8 == "had"' "$rows" | grep -c . || true)
  pushes=$(grep -c . push-calls || true)
  calls=$(grep -c "^$m4 " calls || true)
  [ "$had" -gt "$before" ] && [ "$pushes" = 2 ] && [ "$calls" = 2 ]
}
begins
await "the two mains handed on for again, and a second hand-on of what was built" again
await "the row left waiting saying its second" settled 12 10

# A second follower in the folder ends at once and says why; one that
# went on is stopped after a minute.
status=0
timeout 60 bash tool/follow-main.sh -- "$work/bin/push" || status=$?
[ "$status" = 0 ] || fail "a second follower in the folder ended $status, not 0"
grep -q "another follower holds this folder's lock" "$log" ||
  fail "a second follower in the folder didn't say that another holds it"
stop

read_rows "$m2" had
said=$(sed -n 2p <<< "$found" | cut -f 4-6)
if [ "$said" != "$((now - 50))"$'\t'"$((now - 50))"$'\t1' ] || [ "$count" != 2 ]; then
  fail "a row left waiting at a restart wasn't waited for again, once, or says it stood" \
    "before it was handed on: $found"
fi
[ ! -s carry-calls ] || fail "a carry was made inside five minutes of the last"
read_rows "$m3" built
times=$(grep -c . nix-calls || true)
if [ "$times" != "$builds" ] || [ "$count" != 1 ]; then
  fail "a main that falls to another machine was built for"
fi
pushed=$(tail -n 1 push-calls)
[ "$pushed" = "$work/nixstore/$unsigned" ] ||
  fail "given no key, what this store built wasn't handed on whoever signed it, or what was" \
    "handed on before went again: $pushed"

# A machine that only hands on builds for no main. The newest main is
# handed on for once more, and then m2, whose record lands only now.
rm "kept/done/$m3"
unset FOLLOW_MAIN_OF
export FOLLOW_MAIN_TURN=none
printf '{"check":"%s/%s-a.drv"}\n' "$work/store" "$m2" > "$records/$m2-x86_64-linux.json"
: > "store/$m2-a.drv"
# Whether m2 has a third row, after the one left waiting and its second.
third() {
  local had
  had=$(awk -F '\t' -v main="$m2" '$1 == main && $8 == "had"' "$rows" | grep -c . || true)
  [ "$had" = 3 ]
}
begins
await "the main whose record landed late being handed on for" third
stop
read_rows "$m3" built
times=$(grep -c . nix-calls || true)
calls_of=$(grep -c "^$m3 " calls || true)
if [ "$times" != "$builds" ] || [ "$count" != 1 ] || [ "$calls_of" != 4 ]; then
  fail "a machine that only hands on built for a main, or didn't hand on for it"
fi

# A machine whose nix signs nothing is followed on by none: it ends 0,
# says so, and clones nothing.
status=0
NIX_CONF_DIR=$work/unsigned FOLLOW_MAIN_FOLDER=$work/unsigned-kept \
  timeout 60 bash tool/follow-main.sh -- "$work/bin/push" || status=$?
[ "$status" = 0 ] || fail "the follower on a machine that signs nothing ended $status, not 0"
if ! grep -q 'signs nothing it builds' unsigned-kept/follow.log || [ -e unsigned-kept/core.git ]
then
  fail "the follower on a machine that signs nothing didn't say so, or cloned"
fi

# Asked wrongly it ends 64 and begins nothing: one that began all the
# same is stopped after a minute, and its 124 said.
status=0
timeout 60 bash tool/follow-main.sh "$work/bin/push" > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] || fail "the follower took a command with no -- before it, ending $status"
status=0
env --unset=FOLLOW_MAIN_LISTING timeout 60 bash tool/follow-main.sh -- "$work/bin/push" \
  > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] || fail "the follower began with no listing given, ending $status"
status=0
FOLLOW_MAIN_TURN=2 timeout 60 bash tool/follow-main.sh -- "$work/bin/push" \
  > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] || fail "the follower took a turn that is none of the machines', ending $status"

# The follower reads three things share-built's line says, in
# share-built's own words: a rewording there fails here.
for words in 'another share-built hands on or bounds' 'dropped until a later run' \
  'a step of its own ended'; do
  grep -qF "$words" "$beside/share-built.sh" ||
    fail "share-built.sh no longer says «$words», which the follower reads its line for"
done
