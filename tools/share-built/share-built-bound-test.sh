# shellcheck shell=bash
# share-built's test of its bound: over a stand-in store and a folder laid
# as nix packs a file cache, it lists and takes nothing where no command
# to take is given; hands that command each narinfo no main kept within
# its hours names, and one whose nar is gone whoever names it, and strikes
# from what was handed on each path whose narinfo the command took; hands
# it a nar no narinfo names only at a later run, once its seconds have
# passed, and never one a narinfo names again; asks the store of a main
# once; and takes nothing where no main was kept within its hours, none
# names anything of the folder, the command fails, the store can't be
# asked or another run holds what was handed on.
#
#   bash share-built-bound-test.sh SHARE-BUILT
set -euo pipefail
# What stands in the folder is compared as one sorted line.
export LC_ALL=C
script=$1
main=0123456789abcdef0123456789abcdef01234567
past=89abcdef0123456789abcdef0123456789abcdef

fail() {
  printf '%s\n' "$1" "share-built said:" >&2
  sed 's/^/  /' said errors >&2
  exit 1
}

# The stand-ins for nix-store and the command that takes, which read how
# the store stands from the folder SHARE_BUILT_TEST names. Each is run by
# the bash that runs this, since a check's build holds no /usr/bin/env.
# The store's fails as the real one does asked of a path it lacks; the
# command removes what it is handed, as rm does, and keeps their names.
mkdir bin
printf '#!%s\n' "$BASH" | tee bin/nix-store > bin/take
cat >> bin/nix-store << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
printf '%s\n' "$2" >> "$at/asked"
if [ -e "$at/store-fails" ]; then exit 1; fi
# Says what the derivation $1 refers to, and all that refers to in turn,
# a source among it as the store says one.
beneath() {
  local path
  [ -f "$1" ]
  printf '%s\n' "$1"
  if [ ! -e "$at/references/${1##*/}" ]; then return; fi
  while IFS= read -r path; do
    if [[ $path == *.drv ]]; then beneath "$path"; else printf '%s\n' "$path"; fi
  done < "$at/references/${1##*/}"
}
case "$1 ${2:-}" in
'--query --requisites')
  shift 2
  for path in "$@"; do beneath "$path"; done
  ;;
'--query --outputs')
  shift 2
  for path in "$@"; do
    [ -f "$path" ]
    printf '%s\n' "${path%.drv}-out"
  done
  ;;
*) exit 2 ;;
esac
EOF
cat >> bin/take << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
if [ -e "$at/take-fails" ]; then exit 3; fi
printf '%s\n' "$@" >> "$at/taken"
rm -f -- "$@"
EOF
chmod +x bin/nix-store bin/take
PATH=$PWD/bin:$PATH
store=$PWD/store
folder=$PWD/folder

# Packs the path $1 into the folder as the nar $2 of $3 MiB, its narinfo
# written at $4.
pack() {
  printf 'StorePath: %s\nURL: nar/%s.nar.xz\nCompression: xz\n' "$store/$1" "$2" \
    > "$folder/${1%%-*}.narinfo"
  truncate -s "$3M" "$folder/nar/$2.nar.xz"
  touch -d "$4" "$folder/${1%%-*}.narinfo"
}

# Lays the store, the records and the folder anew. A main kept now names
# a check that builds on a package, on a source and, through a derivation
# between, on a deeper package; a main kept thirteen hours ago names one
# more. The folder holds, packed, the package, the source and the deeper
# one; the older main's; one no main names; one no main names whose nar
# is the package's own; a narinfo of the check's, which the main names,
# whose nar is gone; a nar no narinfo names; and what nix lays beside
# them, which is no narinfo or nar.
lay() {
  rm -rf at state cache store folder
  mkdir -p at/references cache/changed-checks store folder/nar
  touch store/a-package.drv store/d-uses.drv store/g-deep.drv store/h-between.drv \
    store/y-past.drv
  printf '%s\n' "$store/a-package.drv" "$store/h-between.drv" "$store/e-source" \
    > at/references/d-uses.drv
  printf '%s\n' "$store/g-deep.drv" > at/references/h-between.drv
  printf '{"d":"%s","f":"%s"}\n' "$store/d-uses.drv" "$store/f-gone.drv" \
    > "cache/changed-checks/$main-x86_64-linux.json"
  printf '{"y":"%s"}\n' "$store/y-past.drv" > "cache/changed-checks/$past-x86_64-linux.json"
  touch -d '13 hours ago' "cache/changed-checks/$past-x86_64-linux.json"
  printf '{}\n' > cache/changed-checks/costs-x86_64-linux.json
  pack a-package-out a1 3 '2026-12-16 17:00Z'
  pack e-source e1 1 '2026-12-16 17:00Z'
  pack g-deep-out g1 1 '2026-12-16 17:00Z'
  pack y-past-out y1 3 '2026-12-16 18:02Z'
  pack x-old-out x1 2 '2026-12-16 15:59:44Z'
  pack z-shares-out a1 3 '2026-12-16 16:30Z'
  pack d-uses-out d1 1 '2026-12-16 16:30Z'
  rm folder/nar/d1.nar.xz
  truncate -s 1M folder/nar/o1.nar.xz
  printf 'StoreDir: %s\n' "$store" > folder/nix-cache-info
  touch folder/nar/.keep
  mkdir -p state/share-built
  printf '%s\n' "$store/x-old-out" "$store/a-package-out" > state/share-built/handed-on
}

# Runs share-built with the words given, keeping what it said, its exit,
# what the command that takes was handed and what stands in the folder.
run() {
  status=0
  SHARE_BUILT_TEST=$PWD/at XDG_CACHE_HOME=$PWD/cache XDG_STATE_HOME=$PWD/state \
    "$BASH" "$script" "$@" > said 2> errors || status=$?
  lines=$(wc -l < said)
  taken=''
  if [ -e at/taken ]; then taken=$(sed "s|^$folder/||" at/taken | sort | tr '\n' ' '); fi
  stands=$(cd "$folder" && find . -type f -printf '%P\n' | sort | tr '\n' ' ')
}

# Fails with the third word unless share-built exited $1 and said one
# line, which began with the second.
says() {
  [ "$status" = "$1" ] || fail "share-built exited $status, not $1: $3"
  [ "$lines" = 1 ] || fail "share-built said $lines lines, not one: $3"
  grep -q "^share-built: $2" said || fail "$3"
}

whole='a.narinfo d.narinfo e.narinfo g.narinfo nar/.keep nar/a1.nar.xz nar/e1.nar.xz '
whole+='nar/g1.nar.xz nar/o1.nar.xz nar/x1.nar.xz nar/y1.nar.xz nix-cache-info x.narinfo '
whole+='y.narinfo z.narinfo '
named='named within 12 h by a main of the 1 kept'

lay
run --bound "$folder"
says 0 "would take 4 narinfos and 3 nars of $folder, 6 MiB, written 15:59Z 16 Dec to \
18:02Z 16 Dec; 3 narinfos and 5 MiB would stay, $named$" \
  "share-built didn't list the four narinfos and three nars no main kept in twelve hours names"
[ "$stands" = "$whole" ] || fail "a run given no command to take changed the folder: $stands"
[ -z "$taken" ] || fail "a run given no command to take handed one something: $taken"
[ ! -s state/share-built/going ] || fail "a run given no command to take marked a nar to go"

touch at/store-fails
run --bound "$folder"
says 0 "would take 4 narinfos and 3 nars of $folder, 6 MiB" \
  "a main the store was asked of once was asked of it again at the next run"
rm at/store-fails

run --bound "$folder" -- take these
says 0 "took 4 narinfos and 0 nars of $folder, 0 MiB; 3 narinfos and 11 MiB stay, $named; \
1 nars no narinfo names go once 7200 s have passed$" \
  "share-built didn't say the four narinfos it took, and the nar that waits"
[ "$taken" = "d.narinfo these x.narinfo y.narinfo z.narinfo " ] ||
  fail "the command wasn't handed its own word, then the four narinfos and no nar: $taken"
handed=$(tr '\n' ' ' < state/share-built/handed-on)
[ "$handed" = "$store/a-package-out " ] ||
  fail "the path whose narinfo went wasn't struck from what was handed on, alone: $handed"

run --bound "$folder" -- take
says 0 "took 0 narinfos and 0 nars of $folder, 0 MiB; 3 narinfos and 11 MiB stay, $named; \
3 nars no narinfo names go once 7200 s have passed$" \
  "a nar went, or wasn't said to wait, at the run after its narinfo's"
wanted='a.narinfo e.narinfo g.narinfo nar/.keep nar/a1.nar.xz nar/e1.nar.xz nar/g1.nar.xz '
[ "$stands" = "${wanted}nar/o1.nar.xz nar/x1.nar.xz nar/y1.nar.xz nix-cache-info " ] ||
  fail "more than the four narinfos went before the nars' seconds had passed: $stands"

# The deeper package's narinfo names the older main's nar now, as a path
# packed again with the same bytes does, and its own nar is named by none.
pack g-deep-out y1 3 '2026-12-16 17:00Z'
# The second this run sets a nar no narinfo names to stand before it goes.
sleep 1
SHARE_BUILT_BOUND_NAR_AFTER=1 run --bound "$folder" -- take
says 0 "took 0 narinfos and 2 nars of $folder, 3 MiB; 3 narinfos and 8 MiB stay, $named; \
1 nars no narinfo names go once 1 s have passed$" \
  "the two nars no narinfo names weren't taken once their second had passed"
[ "$stands" = "a.narinfo e.narinfo g.narinfo nar/.keep nar/a1.nar.xz nar/e1.nar.xz \
nar/g1.nar.xz nar/y1.nar.xz nix-cache-info " ] ||
  fail "a nar a narinfo names again went, one only now unnamed did, or one due stayed: $stands"

lay
SHARE_BUILT_BOUND_HOURS=14 run --bound "$folder"
says 0 "would take 3 narinfos and 2 nars of $folder, 3 MiB, written 15:59Z 16 Dec to \
16:30Z 16 Dec; 4 narinfos and 8 MiB would stay, named within 14 h by a main of the 2 kept$" \
  "what a main kept thirteen hours ago names wasn't left where a run's hours are fourteen"

lay
touch at/take-fails
run --bound "$folder" -- take
says 0 "took 0 narinfos and 0 nars of $folder, 0 MiB; 7 narinfos and 11 MiB stay, $named; \
1 nars no narinfo names go once 7200 s have passed; take ended 3 for 4 files, which stay \
for a later run$" \
  "share-built didn't say the command failed and what stays"
[ "$stands" = "$whole" ] || fail "the folder changed though the command failed: $stands"
handed=$(tr '\n' ' ' < state/share-built/handed-on)
[ "$handed" = "$store/x-old-out $store/a-package-out " ] ||
  fail "a path was struck from what was handed on though its narinfo stands: $handed"
rm at/take-fails
run --bound "$folder" -- take
says 0 "took 4 narinfos and 0 nars of $folder, 0 MiB" \
  "the narinfos a failed command left weren't taken by the next run"

lay
touch -d '13 hours ago' "cache/changed-checks/$main-x86_64-linux.json"
run --bound "$folder" -- take
says 0 "took nothing: no main's checks were kept here in the last 12 h$" \
  "a store whose keeper has stopped was emptied rather than left"
[ "$stands" = "$whole" ] || fail "the folder changed though no main was kept: $stands"

lay
rm folder/[adeg].narinfo
run --bound "$folder" -- take
says 0 "took nothing: no main kept in the last 12 h names anything of $folder, which reads \
as another store's folder$" \
  "a folder no kept main names anything of was emptied rather than left"
[ -z "$taken" ] || fail "something was taken from a folder no kept main names: $taken"

lay
touch at/store-fails
run --bound "$folder" -- take
says 0 "took nothing: a step of its own ended [0-9]* at line [0-9]*$" \
  "share-built didn't say a step of its own failed"
[ "$stands" = "$whole" ] || fail "the folder changed though the store couldn't be asked: $stands"
rm at/store-fails

# This shell holds the lock a run that hands on holds, for as long as the
# run that bounds waits for it.
lay
exec 7> state/share-built/lock
flock 7
SHARE_BUILT_WITHIN=1 run --bound "$folder" -- take
exec 7>&-
says 0 "took nothing: another share-built hands this store's outputs on, and didn't end \
within 1 s$" \
  "share-built took while another run held what was handed on"
[ "$stands" = "$whole" ] || fail "the folder changed while another run held the lock: $stands"

lay
rm folder/*.narinfo
run --bound "$folder" -- take
says 0 "took nothing: $folder holds no narinfo$" \
  "share-built didn't say the folder holds no narinfo"

run --bound folder
[ "$status" = 64 ] || fail "share-built exited $status, not 64, for a folder not named from /"
run --bound "$PWD/none"
[ "$status" = 64 ] || fail "share-built exited $status, not 64, for a folder that doesn't stand"
run --bound "$folder" take
[ "$status" = 64 ] || fail "share-built exited $status, not 64, with no -- before the command"
run --bound "$folder" --
[ "$status" = 64 ] || fail "share-built exited $status, not 64, with no command after --"
SHARE_BUILT_BOUND_HOURS=25 run --bound "$folder"
[ "$status" = 64 ] || fail "share-built exited $status, not 64, asked to keep more than a day"
SHARE_BUILT_BOUND_NAR_AFTER=0 run --bound "$folder"
[ "$status" = 64 ] || fail "share-built exited $status, not 64, asked to take a nar at once"
