# shellcheck shell=bash
# share-built's test of its bound: over what its runs that hand on kept
# of each main's names and a folder laid as nix packs a file cache, it
# lists and takes nothing where no command to take is given; hands that
# command each narinfo no main handed on for within its hours names, and
# one whose nar is gone whoever names it, and strikes from what was
# handed on each path whose narinfo the command took; hands it a nar no
# narinfo names only at a later run, once its seconds have passed, and
# never one a narinfo names again; asks the store nothing; and takes
# nothing where names have been kept for less than its hours or never,
# no main was first handed on for within them, as none is where a keeper
# has stopped and a gate hands on for an old base, none names anything
# of the folder, the command fails, what it or a run that hands on keeps
# can't be read or another run holds what was handed on.
#
#   bash share-built-bound-test.sh SHARE-BUILT
set -euo pipefail
# What stands in the folder is compared as one sorted line.
export LC_ALL=C
script=$1
main=0123456789abcdef0123456789abcdef01234567
past=89abcdef0123456789abcdef0123456789abcdef
# shellcheck source=tools/share-built/share-built-test-kit.sh
source "$(dirname "${BASH_SOURCE[0]}")/share-built-test-kit.sh"

# The stand-ins for the store's two commands and the command that takes.
# Each is run by the bash that runs this, since a check's build holds no
# /usr/bin/env. The store's keep that they were asked and fail, since a
# run that bounds asks the store nothing: it collects a derivation within
# minutes of a main naming it. The command removes what it is handed, as
# rm does, and keeps their names.
mkdir bin
printf '#!%s\n' "$BASH" | tee bin/nix-store bin/nix > bin/take
tee -a bin/nix-store >> bin/nix << 'EOF'
printf '%s\n' "$*" >> "$SHARE_BUILT_TEST/asked"
exit 1
EOF
cat >> bin/take << 'EOF'
set -euo pipefail
at=$SHARE_BUILT_TEST
if [ -e "$at/take-fails" ]; then exit 3; fi
printf '%s\n' "$@" >> "$at/taken"
rm -f -- "$@"
EOF
chmod +x bin/nix-store bin/nix bin/take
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

# Lays what the runs that hand on kept, and the folder, anew. They have
# kept names for twenty-five hours, more than any run's. A run for a
# main, now, its first, named a package, a source, a deeper package and
# a tool, as what each path's name opens with; a run for another main,
# thirteen hours ago, named one more. The folder holds, packed, the
# package, the source and the deeper one; the older main's; one no main
# names; one no main names whose nar is the package's own; a narinfo of
# the tool's, which the main names, whose nar is gone; a nar no narinfo
# names; and what nix lays beside them, which is no narinfo or nar. No
# run before it asked the store.
lay() {
  local now
  [ ! -e at/asked ] || fail "a run that bounds asked the store, as the file at/asked holds"
  rm -rf at state store folder
  mkdir -p at state/share-built store folder/nar
  now=$(date +%s)
  printf '%s\n' "$now a" "$now d" "$now e" "$now g" "$((now - 46800)) y" \
    > state/share-built/named
  printf '%s\n' "$now $main $now" "$((now - 46800)) $past $((now - 46800))" \
    > state/share-built/named-for
  printf '%s\n' "$((now - 90000))" > state/share-built/named-since
  pack a-package-out a1 3 '2026-12-16 17:00Z'
  pack e-source e1 1 '2026-12-16 17:00Z'
  pack g-deep-out g1 1 '2026-12-16 17:00Z'
  pack y-past-out y1 3 '2026-12-16 18:02Z'
  pack x-old-out x1 2 '2026-12-16 15:59:44Z'
  pack z-shares-out a1 3 '2026-12-16 16:30Z'
  pack d-tool-out d1 1 '2026-12-16 16:30Z'
  rm folder/nar/d1.nar.xz
  truncate -s 1M folder/nar/o1.nar.xz
  printf 'StoreDir: %s\n' "$store" > folder/nix-cache-info
  touch folder/nar/.keep
  printf '%s\n' "$store/x-old-out" "$store/a-package-out" > state/share-built/handed-on
}

# Runs share-built with the words given, keeping what it said, its exit,
# what the command that takes was handed and what stands in the folder.
run() {
  status=0
  SHARE_BUILT_TEST=$PWD/at XDG_CACHE_HOME=$PWD/none XDG_STATE_HOME=$PWD/state \
    "$BASH" "$script" "$@" > said 2> errors || status=$?
  taken=''
  if [ -e at/taken ]; then taken=$(sed "s|^$folder/||" at/taken | sort | tr '\n' ' '); fi
  stands=$(cd "$folder" && find . -type f -printf '%P\n' | sort | tr '\n' ' ')
}

whole='a.narinfo d.narinfo e.narinfo g.narinfo nar/.keep nar/a1.nar.xz nar/e1.nar.xz '
whole+='nar/g1.nar.xz nar/o1.nar.xz nar/x1.nar.xz nar/y1.nar.xz nix-cache-info x.narinfo '
whole+='y.narinfo z.narinfo '
named='named within 12 h by a main of the 1 this handed on for'

lay
run --bound "$folder"
says 0 "would take 4 narinfos and 3 nars of $folder, 6 MiB, written 15:59Z 16 Dec to \
18:02Z 16 Dec; 3 narinfos and 5 MiB would stay, $named$" \
  "share-built didn't list the four narinfos and three nars no main of twelve hours names"
[ "$stands" = "$whole" ] || fail "a run given no command to take changed the folder: $stands"
[ -z "$taken" ] || fail "a run given no command to take handed one something: $taken"
[ ! -s state/share-built/going ] || fail "a run given no command to take marked a nar to go"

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
16:30Z 16 Dec; 4 narinfos and 8 MiB would stay, named within 14 h by a main of the 2 this \
handed on for$" \
  "what a main of thirteen hours ago names wasn't left where a run's hours are fourteen"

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

# The runs that hand on began to keep names two hours ago, as they do
# when this first lands on a machine or its state folder was lost: what
# a main named three hours ago is kept nowhere, so a run of twelve hours
# would take it, and a run of one hour reads all it needs.
lay
began=$(date +%s)
printf '%s\n' "$((began - 7200))" > state/share-built/named-since
run --bound "$folder" -- take
when='[0-2][0-9]:[0-5][0-9]Z [0-9]* [A-Z][a-z][a-z]'
says 0 "took nothing: what a main names is kept here only since $when, under 12 h ago; a \
run from $when reads 12 h of it$" \
  "share-built took by names kept for two hours of its twelve"
[ "$stands" = "$whole" ] || fail "the folder changed though names span too few hours: $stands"
run --bound "$folder"
says 0 "took nothing: what a main names is kept here only since $when, under 12 h ago" \
  "share-built listed by names kept for two hours of its twelve"
SHARE_BUILT_BOUND_HOURS=1 run --bound "$folder"
says 0 "would take 4 narinfos and 3 nars of $folder, 6 MiB, .*, named within 1 h by a main \
of the 1 this handed on for$" \
  "a run of one hour didn't list over names kept for two"

# No run that hands on has said since when it keeps names, as none has
# on a machine whose runs are of before they kept any.
lay
rm state/share-built/named-since
run --bound "$folder" -- take
says 0 "took nothing: no run that hands on has kept here what a main names$" \
  "share-built took where no run says since when names are kept"
[ "$stands" = "$whole" ] || fail "the folder changed though no names are kept: $stands"

lay
sed -i "s/^[0-9]* $main .*\$/1 $main 1/" state/share-built/named-for
run --bound "$folder" -- take
says 0 "took nothing: this first handed on for no main in the last 12 h$" \
  "a store whose keeper has stopped was emptied rather than left"
[ "$stands" = "$whole" ] || fail "the folder changed though no main was handed on for: $stands"

# The keeper has stopped, and a gate handed on just now for its base, a
# main this first handed on for long ago.
lay
sed -i "s/^\([0-9]*\) $main .*\$/\1 $main 1/" state/share-built/named-for
run --bound "$folder" -- take
says 0 "took nothing: this first handed on for no main in the last 12 h$" \
  "a gate that handed on for an old base had a stopped keeper's store taken from"
[ "$stands" = "$whole" ] || fail "the folder changed though no main was new: $stands"

# A line a run of before first times kept holds the last alone, which
# reads as the first as well.
lay
sed -i "s/^\([0-9]*\) $main .*\$/\1 $main/" state/share-built/named-for
run --bound "$folder"
says 0 "would take 4 narinfos and 3 nars of $folder, 6 MiB" \
  "a main kept with its last time alone wasn't read as handed on for then"

lay
rm folder/[adeg].narinfo
run --bound "$folder" -- take
says 0 "took nothing: no main handed on for in the last 12 h names anything of $folder, \
which reads as another store's folder$" \
  "a folder no main names anything of was emptied rather than left"
[ -z "$taken" ] || fail "something was taken from a folder no main names: $taken"

# What stands to go can't be read where a folder lies in its place.
lay
mkdir state/share-built/going
run --bound "$folder" -- take
says 0 "took nothing: a step of its own ended [0-9]* at line [0-9]*$" \
  "share-built didn't say a step of its own failed"
[ "$stands" = "$whole" ] || fail "the folder changed though a step had failed: $stands"

# Nor can what the runs that hand on kept, each in its turn.
for kept in named named-for named-since; do
  lay
  rm "state/share-built/$kept"
  mkdir "state/share-built/$kept"
  run --bound "$folder" -- take
  says 0 "took nothing: " "share-built didn't say it took nothing where $kept can't be read"
  [ "$stands" = "$whole" ] || fail "the folder changed though $kept can't be read: $stands"
done

# This shell holds the lock a run that hands on holds, for as long as the
# run that bounds waits for it.
lay
exec 7> state/share-built/lock
flock 7
SHARE_BUILT_WITHIN=1 run --bound "$folder" -- take
exec 7>&-
says 0 "took nothing: another share-built hands on or bounds this store's outputs, and \
didn't end within 1 s$" \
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
# Laying once more says whether the last of them asked the store.
lay
