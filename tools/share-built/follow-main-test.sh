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
# for again; a listing that fails said once, and asked once in the age
# given however many rows wait; a second follower in the folder ending;
# a machine whose key goes handing on for no main and no kernel, said
# once, until nix says a key again, the row of the call it went under
# saying so, and a key in a file nix.conf includes read;
# and newest-put, beside it, reading the rows it wrote. It holds it too
# to what it does where something fails: a store that doesn't answer
# never read as a main that stands or has nothing to build; a main whose
# record lands while main can't be fetched kept, and handed on for once
# it can; a call that finds the store's lock held at every try giving
# one row with no second; a kernel the push refuses holding back no
# other; a row written between two carries carried once their time has
# passed; and a step of its own that fails ending it 1 and saying where.
#
# Long because each case reads what the runs before it left over the one
# made repository and its stand-ins, and a second file would make them
# over again to begin where the first ended.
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
# cuts to a tenth of a second and keeps the length asked for in the
# file sleeps; the test's own looks use the real one.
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

mkdir bin tool home store nixstore cache hub conf beneath lacked unheard
mkdir push-refuses key-goes says-nothing no-record
export HOME=$work/home FOLLOW_MAIN_TEST=$work
unset XDG_CACHE_HOME XDG_STATE_HOME
# Git reads no settings but the made repository's own, as in a check's
# build, where there are none: a machine's would sign each made commit.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
records=$HOME/.cache/changed-checks
state=$HOME/.local/state/share-built
mkdir -p "$records" "$state"
cp "$script" tool/follow-main.sh
# The machine's key is named in a file nix.conf includes, as a machine
# that keeps a key of its own names it: nix says it, nix.conf doesn't.
echo 'include signs.conf' > conf/nix.conf
echo 'secret-key-files = /a/key' > conf/signs.conf

# The path of a main's N-th output, as every stand-in spells it.
printf '#!%s\n' "$BASH" > bin/out
cat >> bin/out << 'EOF'
printf '/nix/store/%s%s-out-%s\n' "${1:0:31}" "$2" "${1:0:8}"
EOF
printf '#!%s\n' "$BASH" > bin/sleep
cat >> bin/sleep << EOF
echo "\$1" >> "\$FOLLOW_MAIN_TEST/sleeps"
exec $sleep 0.1
EOF

# share-built: hands on the main's N-th output at its N-th call and puts
# it in the cache at once, but for a main a file under held-back names,
# whose output the test puts. For a main under nothing it hands on
# nothing, for one under cut-short its push is cut short, and the first
# call for one under fails-first fails as one did under load. One under
# put-before has its output listed as put before the call, and the first
# call for one under held-once finds another run holding the store's
# hand-on lock, which hands on a path of its own meanwhile; every call
# for one under held-always finds it held. The push a cut-short line
# names is as long as a store's path makes one, so the words that say
# it was cut short lie past what a row keeps of the line. The call for
# one under key-goes, once, finds its push refused whole, as the switch
# that took the machine's key leaves nix's settings naming none. The
# first call for one under says-nothing is refused as one asked wrongly
# is, with no line, and the first for one under no-record finds its
# record gone.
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
if [ -e "$at/held-always/$main" ] || { [ -e "$at/held-once/$main" ] && [ "$calls" = 0 ]; }; then
  echo /nix/store/handed-on-by-the-run-that-holds-the-lock \
    >> "$HOME/.local/state/share-built/handed-on"
  echo "share-built: handed on nothing: another share-built hands on or bounds this store's" \
    "outputs now"
  exit 0
fi
if [ -e "$at/says-nothing/$main" ]; then
  rm "$at/says-nothing/$main"
  echo "share-built takes whole numbers above 0 as its SHARE_BUILT_ bounds" >&2
  exit 64
fi
if [ -e "$at/no-record/$main" ]; then
  rm "$at/no-record/$main"
  echo "share-built: handed on nothing: no record of ${main:0:12}'s x86_64-linux checks is" \
    "kept here ($at/home/.cache/changed-checks/$main-x86_64-linux.json)"
  exit 0
fi
if [ -e "$at/key-goes/$main" ]; then
  rm "$at/key-goes/$main"
  echo 'secret-key-files = ' > "$at/conf/signs.conf"
  echo "share-built: handed on 0 of ${main:0:12}'s 4 outputs this store built; the push ended" \
    "3, so the rest are dropped until a later run; closures asked in 0 s"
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
  long=$(printf '/a-folder-of-the-push%.0s' 1 2 3 4 5 6 7 8)
  echo "share-built: handed on 1 of ${main:0:12}'s 9 outputs this store built; $long didn't" \
    "end within 900 s, so the rest are dropped until a later run; closures asked in 0 s"
  exit 0
fi
echo "share-built: handed on 1 of ${main:0:12}'s outputs this store built; closures asked in 0 s"
EOF

# The store: a record's first derivation rests on its second; beneath a
# second lies what a file under beneath says; the first makes the main's
# 0th output, the second its 1st and a 9th, a kernel an out, a dev and a
# debug, any other an out and a debug; and an output is lacking where a
# file under lacked names it or it is a debug. It answers no ask of what
# derivations make while the file deaf stands, none of what the one
# derivation a file under unheard names makes, and none of whether an
# output a file there names is lacking, ending 123 as one did under load.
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
  if [ -e "$at/deaf" ] || { [ "$#" = 1 ] && [ -e "$at/unheard/${1##*/}" ]; }; then exit 123; fi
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
    if [ -e "$at/unheard/${path##*/}" ]; then exit 123; fi
  done
  for path in "$@"; do
    if [ -e "$at/lacked/${path##*/}" ] || [[ $path == *-debug ]]; then printf '%s\n' "$path"; fi
  done
  ;;
*) exit 2 ;;
esac
EOF
# nix: of a path in the made store, what its file says of its bytes and
# signatures; asked what it signs with, the keys the file nix.conf
# includes names, or nothing and a failure while the file nix-deaf
# stands; any other words are a build, kept as asked.
cat >> bin/nix << 'EOF'
set -euo pipefail
at=$FOLLOW_MAIN_TEST
if [ "$*" = 'config show secret-key-files' ]; then
  [ ! -e "$at/nix-deaf" ]
  sed -n 's/^secret-key-files = //p' "$at/conf/signs.conf"
  exit 0
fi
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
landed=$(find "$at/hub" -mindepth 1 -maxdepth 1 | wc -l)
printf -v landed '%s/hub/carry-%06d/rows' "$at" "$((landed + 1))"
mkdir -p "$landed"
cp "$1" "$landed/"
EOF
# The listing fails at its first two calls, and while the file
# listing-fails stands, as one does where the cache isn't reached, and
# else says every narinfo as put at the one time, but for one whose file
# says a time of its own, with two blanks between the name and the time.
cat >> bin/listing << 'EOF'
set -euo pipefail
at=$FOLLOW_MAIN_TEST
echo listed >> "$at/listings"
if [ "$(wc -l < "$at/listings")" -le 2 ] || [ -e "$at/listing-fails" ]; then
  echo "ERROR: the cache was not reached" >&2
  exit 1
fi
for narinfo in "$at"/cache/*.narinfo; do
  if [ -s "$narinfo" ]; then
    printf '%s  %s\n' "${narinfo##*/}" "$(< "$narinfo")"
  elif [ -e "$narinfo" ]; then
    printf '%s  %s\n' "${narinfo##*/}" "$(< "$at/stamp")"
  fi
done
EOF
# The push says what it was handed and puts each in the cache at once,
# or none of them where a file under push-refuses names one.
cat >> bin/push << 'EOF'
printf '%s\n' "$*" >> "$FOLLOW_MAIN_TEST/push-calls"
for path in "$@"; do
  if [ -e "$FOLLOW_MAIN_TEST/push-refuses/${path##*/}" ]; then
    echo "the cache refused ${path##*/}"
    exit 1
  fi
done
for path in "$@"; do
  hash=${path##*/}
  : > "$FOLLOW_MAIN_TEST/cache/${hash%%-*}.narinfo"
done
EOF
chmod +x bin/*
export PATH=$work/bin:$PATH

# The mains, oldest first: one merged over three hours ago, one over an
# hour ago, then five inside the hour, of which m1's merge moves a kernel
# patch and m3's a document; and two commits on a branch off m1. The one
# over an hour ago has ten minutes before the minutes said of it leave
# the eighties.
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
m5=$(commit $((now - 4830)) m5)
m0=$(commit $((now - 1500)) m0)
m4=$(commit $((now - 1200)) m4)
moves modules/kernel/a-fix.patch
m1=$(commit $((now - 900)) m1)
m2=$(commit $((now - 600)) m2)
moves docs/kernel.md
m3=$(commit $((now - 300)) m3)
git -C repo checkout --quiet -b side "$m1"
side=$(commit $((now - 100)) side)
young=$(commit $((now - 90)) young)
git -C repo checkout --quiet main

# Each record names two derivations, of which the store holds the first.
for main in "$old" "$m5" "$m0" "$m4" "$m1" "$m3" "$side" "$young"; do
  printf '{"check":"%s/%s-a.drv","other":"%s/%s-b.drv"}\n' "$work/store" "$main" \
    "$work/store" "$main" > "$records/$main-x86_64-linux.json"
  : > "store/$main-a.drv"
done
# The record of the first commit off main was met before main is
# fetched; the other's is newer than any fetch, as that of a main the
# clone is yet to fetch is.
touch -d "@$((now - 700))" "$records/$side-x86_64-linux.json"
touch -d "@$((now + 1000))" "$records/$young-x86_64-linux.json"
mkdir fails-first nothing cut-short held-back put-before held-once held-always
date -u -d "@$((now - 4000))" +%FT%TZ > "put-before/$m5"
: > "held-once/$m5"
: > "fails-first/$m1"
: > "held-back/$m1"
: > "nothing/$m0"
: > "cut-short/$m4"
# The store doesn't say what m0's own derivation makes when its build
# asks, nor whether m4's output is lacking.
: > "unheard/$m0-a.drv"
unsaid=$(bin/out "$m4" 0)
: > "unheard/${unsaid##*/}"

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
# The store lacks it, and no check builds on what makes it.
: > "lacked/${never##*/}"
# An older call handed on m1's 9th too, so m1's row waits for two paths.
also=$(bin/out "$m1" 9)
printf '%s\n' "$waited" "$never" "$also" > "$state/handed-on"
mkdir -p kept/logs
printf '%s\n' "$waited" "$also" > kept/logs/an-older-call.1.handed

export FOLLOW_MAIN_LISTING=$work/bin/listing FOLLOW_MAIN_FOLDER=$work/kept
# Named as a remote is, so the clone holds commits alone, as a machine's.
export FOLLOW_MAIN_FROM=file://$work/repo FOLLOW_MAIN_NAME=builder-1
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
# Puts the path $1 in the cache as put at the second $2, whole at once:
# a listing never reads it half written.
put() {
  local hash=${1##*/}
  date -u -d "@$2" +%FT%TZ > cache/putting
  mv cache/putting "cache/${hash%%-*}.narinfo"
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
# the built of m0 and m4, of which the store didn't say what it lacks,
# and until its paths are put m1's had and built.
put "$waited" $((now - 2000))
await "every row but m1's and the four that never stand saying its second" settled 11 5
# m1's two rows alone look now. Its 1st output is put, and by the fifth
# listing after, one of the two has made three: the first may have begun
# before the put, the second read it, and the third began only once the
# look that made the second had ended.
looks_before=$(wc -l < listings)
held_back=$(bin/out "$m1" 1)
put "$held_back" $((now + 500))
# How many mains and kinds have a row that says a second.
standing() {
  awk -F '\t' '$5 > 0 { stand[$1 "\t" $8] = 1 } END { print length(stand) }' "$rows"
}
looked_again() {
  local listings stand
  listings=$(wc -l < listings)
  stand=$(standing)
  [ "$listings" -ge $((looks_before + 5)) ] || [ "$stand" != 5 ]
}
await "a row of m1 looking again with one of its two paths listed" looked_again
stand=$(standing)
[ "$stand" = 5 ] || fail "a row said a second while a path it waits for wasn't listed"
# Its 9th is put later than its 1st, and the rows say the later second.
put "$also" "$later"
await "every row but the four that never stand saying its second" settled 11 7
await "the commit that is no main being left" test -e "kept/done/$side"
await "the last carry holding every row" carried
stop

carries=$(wc -l < carry-calls)
written=$(wc -l < "$rows")
[ "$carries" -le "$written" ] ||
  fail "the rows were carried $carries times, more often than the $written times they changed"
[ ! -e "kept/done/$young" ] ||
  fail "a commit whose record is newer than any fetch of main was left as no main"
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
for main in "$m0" "$m4"; do
  read_rows "$main" built
  if [ "$count $first" != '1 0' ] || ! grep -q 'no build: the store did not say' <<< "$found"
  then
    fail "a store that didn't say what a main lacks was read as lacking nothing: $found"
  fi
done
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
if [ "$count" != 0 ] || ! grep -q "main ${m5:0:12}: no build, merged 8[0-9] min" "$log"; then
  fail "a main merged over an hour before its record was met was built for, or it isn't said"
fi
calls_of=$(grep -c "^$m5 " calls || true)
read_rows "$m5" had
if [ "$calls_of" != 2 ] || grep -q 'another share-built' <<< "$found"; then
  fail "a call that found the store's hand-on lock held wasn't made again: $found"
fi
paths=$(cut -f 6 <<< "$found")
[ "$paths" = 1 ] ||
  fail "what the run that held the store's lock handed on was counted as the call's: $found"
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
if grep -q 'dropped until' <<< "$found"; then
  fail "the row kept the words that say a push was cut short, so it proves no line cut: $found"
fi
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
# A kernel built and signed here is one the push refuses, and goes to
# the push in one part with the kernel beside it.
left=$(bin/out "$m2" 0)
put "$left" $((now - 500))
printf '%s\n' "$left" > "kept/logs/$m2.1.all"
refused=$(letters e)-linux-7.3.7
echo "$ours" > "nixstore/$refused"
: > "push-refuses/$refused"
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
# called a second time with the part of two, and a third and a fourth
# with each of it alone, and share-built a second time for m4.
again() {
  local had pushes calls
  had=$(awk -F '\t' -v main="$m3" '$1 == main && $8 == "had"' "$rows" | grep -c . || true)
  pushes=$(grep -c . push-calls || true)
  calls=$(grep -c "^$m4 " calls || true)
  [ "$had" -gt "$before" ] && [ "$pushes" = 4 ] && [ "$calls" = 2 ]
}
begins
await "the two mains handed on for again, and a second hand-on of what was built" again
await "the row left waiting saying its second" settled 12 8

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
again_had=$(awk -F '\t' -v main="$m4" '$1 == main && $8 == "had" && $5 > 0' "$rows")
[ -z "$again_had" ] ||
  fail "a row whose push was cut short was waited for at a restart: $again_had"
read_rows "$m3" built
times=$(grep -c . nix-calls || true)
if [ "$times" != "$builds" ] || [ "$count" != 1 ]; then
  fail "a main that falls to another machine was built for"
fi
pushed=$(tail -n 1 push-calls)
[ "$pushed" = "$work/nixstore/$unsigned" ] ||
  fail "given no key, what this store built wasn't handed on whoever signed it, or what was" \
    "handed on before went again: $pushed"
if grep -qxF "$work/nixstore/$refused" kept/wide.handed ||
  ! grep -q 'wide rebuild: the push of 1 outputs (linux-7.3.7) failed: the cache refused' "$log"
then
  fail "a kernel the push refused held back the one beside it, was kept as handed on, or" \
    "isn't said"
fi

# A machine that only hands on builds for no main. The newest main is
# handed on for once more, and then m2, whose record lands only now.
# Meanwhile the store doesn't say what their derivations make, so their
# rows wait for every path handed on of late, of which the kernel isn't
# listed. The listing fails, and is asked once in an age longer than the
# test. The last carry is under two seconds old when the rows are
# written. And a newer main has merged, its record met minutes ago,
# where main can't be fetched from.
rm "kept/done/$m3"
unset FOLLOW_MAIN_OF
export FOLLOW_MAIN_TURN=none
printf '{"check":"%s/%s-a.drv"}\n' "$work/store" "$m2" > "$records/$m2-x86_64-linux.json"
: > "store/$m2-a.drv"
late=$(commit $((now - 50)) late)
printf '{"check":"%s/%s-a.drv"}\n' "$work/store" "$late" > "$records/$late-x86_64-linux.json"
: > "store/$late-a.drv"
touch -d "@$((now - 700))" "$records/$late-x86_64-linux.json"
: > "held-always/$late"
# The first call for the newest main finds its record gone, as where a
# whole keep has set it aside, and the first for m2 says no line.
: > "no-record/$m3"
: > "says-nothing/$m2"
mv repo repo.away
: > deaf
: > listing-fails
rm kept/listed.said
touch -d @1 kept/listed
listings_before=$(wc -l < listings)
export FOLLOW_MAIN_LIST_AGE=3000000 FOLLOW_MAIN_CARRY_EACH=2
touch kept/carry.last
# Whether m2 has a third row, after the one left waiting and its second.
third() {
  local had
  had=$(awk -F '\t' -v main="$m2" '$1 == main && $8 == "had"' "$rows" | grep -c . || true)
  [ "$had" = 3 ]
}
# Whether the main that merged last has a row.
last_main() {
  awk -F '\t' -v main="$late" '$1 == main { found = 1 } END { exit !found }' "$rows"
}
begins
await "the main whose record landed late being handed on for" third
# The loop has turned past both mains by the time it carries their rows.
await "rows written inside the time between two carries being carried after it" carried
[ ! -e "kept/done/$late" ] ||
  fail "a main whose record landed while main couldn't be fetched was left as no main"
times=$(grep -c 'the fetch of main failed' "$log" || true)
[ "$times" = 1 ] || fail "a run of fetches of main that failed was said $times times, not once"
read_rows "$late" had
[ "$count" = 0 ] || fail "a main this clone hasn't fetched was handed on for"
listings=$(wc -l < listings)
[ "$listings" = $((listings_before + 1)) ] ||
  fail "a listing that fails was asked $((listings - listings_before)) times in its age, not once"
read_rows "$m2" had
said=$(tail -n 1 <<< "$found" | cut -f 5-6)
if [ "$said" != $'0\t1' ] || ! grep -q "main ${m2:0:12}: the store didn't say" "$log"; then
  fail "a store that didn't say what a main's derivations make was read as a main that" \
    "stands, or it isn't said: $found"
fi
# Main can be fetched again, and the store answers. Every call for the
# main that merged last finds the store's hand-on lock held.
rm deaf
mv repo.away repo
await "the main that merged while main couldn't be fetched being handed on for" last_main
stop
read_rows "$late" had
calls_of=$(grep -c "^$late " calls || true)
if [ "$count $first" != '1 0' ] || [ "$calls_of" != 31 ] ||
  ! grep -q 'another share-built' <<< "$found" ||
  ! grep -q "main ${late:0:12}: another run held this store's hand-on lock" "$log"; then
  fail "a call that found the store's lock held at every one of its 31 tries didn't give" \
    "one row with no second, or it isn't said: $calls_of calls, $found"
fi
read_rows "$m3" built
times=$(grep -c . nix-calls || true)
calls_of=$(grep -c "^$m3 " calls || true)
if [ "$times" != "$builds" ] || [ "$count" != 1 ] || [ "$calls_of" != 5 ]; then
  fail "a machine that only hands on built for a main, or didn't hand on for it"
fi
grep -q "main ${m3:0:12}: share-built: handed on nothing: no record of .* handed on for again" \
  "$log" || fail "a call that found its main's record gone wasn't made again, or isn't said"
calls_of=$(grep -c "^$m2 " calls || true)
if [ "$calls_of" != 2 ] ||
  ! grep -q "main ${m2:0:12}: share-built said no line.* handed on for again" "$log"; then
  fail "a call that said no line was read as one that handed on: $calls_of calls for it"
fi

# The machine's key goes, as where a switch took it, while the newest
# main is handed on for once more: the row of that call says so first
# and nothing more is handed on, no main's and no kernel's, said once
# however many turns pass. Once a key is named again the main is handed
# on for and the kernels go, with no new follower begun: one output at
# a time, the one the push refuses and one built since.
later=$(letters h)-linux-7.3.8
echo "$ours" > "nixstore/$later"
export SHARE_BUILT_AT_ONCE=1
read_rows "$m3" had
rows_before=$count
pushes_before=$(grep -c . push-calls || true)
: > "key-goes/$m3"
rm "kept/done/$m3"
unsigned_said() {
  grep -q 'it hands on and builds for no main until it does' "$log"
}
# Whether the follower has waited ten of its minutes since the file of
# its waits was emptied.
waited() {
  local minutes
  minutes=$(grep -cx 60 sleeps || true)
  [ "$minutes" -ge 10 ]
}
# Whether m3 was handed on for a seventh time and has that call's row,
# both kernels were offered since the key went, and the follower said
# that it signs again.
taken_up() {
  local calls pushes had
  calls=$(grep -c "^$m3 " calls || true)
  pushes=$(grep -c . push-calls || true)
  had=$(awk -F '\t' -v main="$m3" '$1 == main && $8 == "had"' "$rows" | grep -c . || true)
  [ "$calls" = 7 ] && [ "$pushes" -ge $((pushes_before + 2)) ] &&
    [ "$had" = $((rows_before + 2)) ] &&
    grep -q 'signs what it builds again' "$log"
}
begins
await "the follower saying that this machine's nix signs nothing" unsigned_said
rm -f kept/wide.last
pushes_before=$(grep -c . push-calls || true)
# Ten turns of its wait for a key, each a minute as it asks for one, in
# which to do what it mustn't.
: > sleeps
await "the follower waiting a minute at each turn while no key is named" waited
kill -0 "$follower" 2> /dev/null || fail "the follower ended where the machine's key went"
times=$(grep -c 'it hands on and builds for no main until it does' "$log" || true)
calls_of=$(grep -c "^$m3 " calls || true)
pushes=$(grep -c . push-calls || true)
read_rows "$m3" had
said=$(tail -n 1 <<< "$found" | cut -f 5,10)
if [ "$times" != 1 ] || [ "$calls_of" != 6 ] || [ "$pushes" != "$pushes_before" ] ||
  [ -e "kept/done/$m3" ] || [ "$count" != $((rows_before + 1)) ] ||
  [[ $said != $'0\tdoes not sign: this machine'* ]]; then
  fail "a machine whose key went handed on for a main or a kernel, said so $times times," \
    "left the main as handed on for, or its row doesn't say so first: $calls_of calls, $said"
fi
# A key is named again, and nix can't be asked: it is read as none, and
# the follower waits on, for ten turns more.
: > nix-deaf
echo 'secret-key-files = /a/key' > conf/signs.conf
: > sleeps
await "the follower waiting on while nix doesn't say what it signs with" waited
calls_of=$(grep -c "^$m3 " calls || true)
if [ "$calls_of" != 6 ] || grep -q 'signs what it builds again' "$log"; then
  fail "a nix that didn't say what it signs with was read as one that signs"
fi
rm nix-deaf
await "the main and the kernels being handed on once a key is named again" taken_up
stop
read_rows "$m3" had
said=$(tail -n 1 <<< "$found" | cut -f 10)
if [ -e kept/not-signing ] || [[ $said == 'does not sign'* ]]; then
  fail "a machine that signs again still says that it doesn't: $said"
fi
pushes=$(grep -c . push-calls || true)
if [ "$pushes" != $((pushes_before + 2)) ] || ! grep -qxF "$work/nixstore/$later" kept/wide.handed
then
  fail "two kernels asked for one at a time went in $((pushes - pushes_before)) pushes, or" \
    "the one the push carries wasn't kept as handed on"
fi
unset SHARE_BUILT_AT_ONCE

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
status=0
FOLLOW_MAIN_TURN=00 timeout 60 bash tool/follow-main.sh -- "$work/bin/push" \
  > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] ||
  fail "the follower took a turn no main's number is ever spelt as, ending $status"
status=0
SHARE_BUILT_AT_ONCE=0 timeout 60 bash tool/follow-main.sh -- "$work/bin/push" \
  > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] || fail "the follower took no output at once as a count, ending $status"
status=0
SHARE_BUILT_WITHIN=0 timeout 60 bash tool/follow-main.sh -- "$work/bin/push" \
  > /dev/null 2>&1 || status=$?
[ "$status" = 64 ] || fail "the follower took no time for a main's pushes, ending $status"

# A step of its own that fails ends it 1 and is said with its line: the
# newest main's list of derivations can't be written in this folder.
# What it began beside itself is ended by its group, as a unit ends one.
mkdir -p "broken/logs/$late.named"
status=0
FOLLOW_MAIN_FOLDER=$work/broken timeout 60 setsid bash tool/follow-main.sh -- "$work/bin/push" \
  2> /dev/null || status=$?
group=$(sed -n 's/.* begins, pid \([0-9]*\),.*/\1/p' broken/follow.log)
kill -- "-$group" 2> /dev/null || true
if [ "$status" != 1 ] || ! grep -q 'a step of its own ended 1 at line [0-9]' broken/follow.log
then
  fail "a step of the follower's own that failed ended it $status, not 1, or isn't said"
fi

# The follower reads five things share-built's line says, in
# share-built's own words: a rewording there fails here.
for words in 'another share-built hands on or bounds' 'dropped until a later run' \
  'a step of its own ended' "the store didn't say what the closures" 'no record of'; do
  grep -qF "$words" "$beside/share-built.sh" ||
    fail "share-built.sh no longer says «$words», which the follower reads its line for"
done
