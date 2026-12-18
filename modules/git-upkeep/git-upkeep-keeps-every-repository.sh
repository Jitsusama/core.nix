# shellcheck shell=bash # The check runs it with $BASH.
# git-upkeep, over repositories git itself makes. It removes the empty
# maintenance lock a killed run left once it is six hours old and no
# process holds it, saying its day, after which git's own clean-up packs
# 15,000 loose objects it had left behind that lock, running no hook the
# repository names and hearing nothing the caller's environment says of
# another's objects. It leaves a lock a process holds, a young one and
# one that isn't empty, and says the repository waits behind it. It
# removes a part-written pack, index or reverse index a day old that
# nobody holds, with its bytes, and no other, nor one so named outside
# the pack folder. Anything on another disk than its probe's it
# leaves, says by its name's plain letters and fails over, looking
# only too, before its state folder is made as after and where that
# would lie past a link. It leaves untouched, lock and all, a repository
# whose own config turns git's clean-up off, one that borrows another's
# objects and one whose config names a command for git's gc, in a file
# it takes in for that repository alone too, or went unread; it leaves
# one find can't look through, at either look and after a second try,
# which a stop gets none of, and fails; and it never opens one whose
# folders are links, one a link is laid in after its first look, or a
# root reached through a link.
# It leaves one the disk has no room to repack and every repository
# under a root it is only to name, saying each by its name's plain
# letters. It finds a bare
# repository and one named by itself, passes over a worktree, a package
# folder, what was thrown away and a folder that is a link, and looks
# no deeper than it is told.
# It stops a root's listing at 5,000 folders and fails, and then rests
# until twenty hours have passed, by a mark that says what failed,
# laid once a folder at its name is moved aside, saying where the
# failed run's line is. A run that failed, over a root or in a
# repository, opens its line with «failed run:», and no other does; it
# is a warning where its output is the journal's. What git says is
# marked as git's. It clears a day-old file a killed
# run left, named as a run names its own, and nothing else. It goes on
# past a repository git fails in, and fails. It folds a large store's small packs with git's
# geometric repack, and one it was once stopped in under memory
# pressure with git's incremental repack. A shallow repository, one git
# doesn't say is whole or one with a shallow file git can't read, it
# has git only pack, by the tasks that take no object away, so that
# everything a cut hid is still there after it, where git's own
# clean-up and its geometric fold drop it all; and it counts them. It
# removes nothing where lsof
# can't see. It keeps
# its line, and what it remembers, where no link can lead it, one laid
# at its state folder's name as it runs too, and
# reads no more of what it remembers than 5,000 lines or their bytes.
# With --look it changes nothing, and refuses a state folder that is
# a link as a run does, named with a slash after it or not.
# It stops git at its time, on a TERM, which it passes on, to a find
# at work too, within its minute, with none of that time run down by
# a pause of the job, and once its
# memory pressure passes 1.00, and still writes its line when a stop
# ends what it runs beside git; and it refuses a wrong call. A program
# it is given with --unless is asked before git starts in a repository,
# and one that doesn't end 1, or not in its time, bars that repository
# and the rest: the run says so and ends 75, with no mark laid or
# lifted unless it failed as well. The last
# cases run a stand-in for git, which waits until it is stopped.
#
# Long because its cases share one repository of 15,000 loose objects,
# made once and copied for each, and the stand-ins for git.
#
# Usage: git-upkeep-keeps-every-repository.sh UPKEEP GIT [APART]
# APART is a folder that may lie on another disk than the temporary
# folder's, for the case that needs one.
set -euo pipefail

upkeep=$1
git=$2
# The program reads no root through a link, and a temporary folder is
# reached through one on a Mac.
here=$(mktemp -d)
here=$(realpath -- "${here}")
# Each run makes over a gigabyte of repositories, which a builder
# throws away and a run by hand that failed would leave.
trap 'chmod -R u+rwx -- "${here}" 2>/dev/null || true; rm -rf -- "${here}" || true' EXIT
state=${here}/state
export HOME=${here}/home
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=someone GIT_AUTHOR_EMAIL=someone@example.com
export GIT_COMMITTER_NAME=someone GIT_COMMITTER_EMAIL=someone@example.com
# The builder's disk needn't have the 10 GiB free a repack waits for at
# home; the case that is short of room says its own.
export UPKEEP_FREE_AT_LEAST=0
# Nor is the builder's own memory pressure this test's to be stopped
# by; the cases that are stopped by one say their own.
export UPKEEP_PRESSURE=${here}/no-pressure
echo "full avg10=0.00 avg60=0.00 avg300=0.00 total=0" >"${UPKEEP_PRESSURE}"
mkdir -p "${HOME}"
: >"${here}/said"

fail() {
	echo "FAILED: $*" >&2
	echo "git-upkeep said:" >&2
	cat "${here}/said" >&2
	exit 1
}

# Runs git-upkeep over the roots given, keeping what it said and how it
# ended.
status=0
run() {
	status=0
	"${upkeep}" "$@" >"${here}/said" 2>&1 || status=$?
}
ended() {
	[[ ${status} == "$1" ]] || fail "$2: it ended ${status}, not $1"
}
says() {
	grep -qF -- "$1" "${here}/said" || fail "$2: it didn't say '$1'"
}
says_not() {
	! grep -qF -- "$1" "${here}/said" || fail "$2: it said '$1'"
}
# A state folder of a case's own, for a run that fails: the mark it
# leaves would rest every run after it.
states=0
state_apart() {
	states=$((states + 1))
	state=${here}/state-${states}
}

# A repository's packs and loose objects, as the program counts them.
holding() {
	local -a packs=("$1"/objects/pack/*.pack) loose=("$1"/objects/[0-9a-f][0-9a-f]/*)
	echo "${#packs[@]} packs, ${#loose[@]} loose"
}
holds() {
	local now
	now=$(holding "$1")
	[[ ${now} == "$2" ]] || fail "$3: $1 holds ${now}, not $2"
}
shopt -s nullglob

# A repository of one commit whose 15,000 files are all loose objects,
# past git's bar of 6,700, made once and copied for each case. Its
# commit starts no clean-up of git's own.
template=${here}/template
mkdir -p "${template}"
"${git}" -C "${template}" init -q -b main
for number in {1..15000}; do
	echo "${number}" >"${template}/file-${number}"
done
"${git}" -C "${template}" add .
"${git}" -C "${template}" -c maintenance.auto=false -c gc.auto=0 commit -q -m "Fifteen thousand files"
# find and not rm with their names: fifteen thousand paths are more
# than a Mac hands one program.
find "${template}" -maxdepth 1 -name 'file-*' -delete
cluttered() {
	mkdir -p "${1%/*}"
	cp -r "${template}" "$1"
}
stale_lock() {
	touch -d '7 hours ago' "$1/.git/objects/maintenance.lock"
}
untouched="0 packs, 15002 loose"

# A stale lock goes, and git then packs what it had left behind it,
# though the repository names two hooks that would each stop git's gc
# and the caller's environment names another's objects. The line is
# kept in the state folder.
root=${here}/stale
kept=${root}/src/behind-a-lock
cluttered "${kept}"
stale_lock "${kept}"
cat >"${kept}/.git/hooks/pre-auto-gc" <<EOF
#!${BASH}
echo ran >"${here}/a-hook-ran"
exit 1
EOF
chmod +x "${kept}/.git/hooks/pre-auto-gc"
"${git}" -C "${kept}" config hook.planted.event pre-auto-gc
"${git}" -C "${kept}" config hook.planted.command "echo ran >${here}/a-config-hook-ran; exit 1"
holds "${kept}/.git" "${untouched}" "the case's own repository"
day=$(date -r "${kept}/.git/objects/maintenance.lock" +%F)
GIT_OBJECT_DIRECTORY=${here}/no-objects run "${git}" "${state}" --keep "${root}" 3
ended 0 "a repository behind a stale lock"
[[ ! -e ${kept}/.git/objects/maintenance.lock ]] || fail "the stale lock still stands"
holds "${kept}/.git" "1 packs, 0 loose" "behind a stale lock"
[[ ! -e ${here}/a-hook-ran ]] || fail "git ran the repository's pre-auto-gc hook"
[[ ! -e ${here}/a-config-hook-ran ]] || fail "git ran a hook the repository's config names"
says "stale locks removed: 1 (${kept}/.git's of ${day});" "the stale lock"
says "repacked: 1 (${kept}/.git from 0 packs and 15002 loose to 1 and 0)" "the repack"
says "past git's bars and not repacked: none;" "a repository git cleaned"
says "shallow and only packed: 0;" "a repository with its whole history"
lines=$(wc -l <"${state}/lines")
[[ ${lines} == 1 ]] || fail "the state folder holds ${lines} lines after one run, not 1"
grep -qF "repacked: 1 (" "${state}/lines" || fail "the state folder's line doesn't say what was repacked"
leftover=("${state}"/probe.*)
((${#leftover[@]} == 0)) || fail "the run left its probe in the state folder"

# A second run finds nothing to do there, and adds its line. The
# repository named by itself, no folders down, is found as well.
run "${git}" "${state}" --keep "${kept}" 0
ended 0 "a repository already clean"
says "repacked: 0 (none); needed nothing: 1;" "a repository already clean"
lines=$(wc -l <"${state}/lines")
[[ ${lines} == 2 ]] || fail "the state folder holds ${lines} lines after two runs, not 2"

# A lock a process holds open stays however old it looks, and so do a
# young one nobody holds and an old one that isn't empty; no repository
# of the three is touched, and each is named with why.
root=${here}/held
cluttered "${root}/held-open"
cluttered "${root}/young"
cluttered "${root}/written"
cluttered "${root}/nearly"
stale_lock "${root}/held-open"
: >"${root}/young/.git/objects/maintenance.lock"
# One an hour short of the six stays as the young one does.
: >"${root}/nearly/.git/objects/maintenance.lock"
touch -d '5 hours ago' "${root}/nearly/.git/objects/maintenance.lock"
echo "somebody's" >"${root}/written/.git/objects/maintenance.lock"
stale_lock "${root}/written"
# What the program is for: git's own clean-up, finding that file, does
# nothing and ends 0.
"${git}" --git-dir="${root}/young/.git" maintenance run --auto ||
	fail "git's own clean-up failed behind a lock, where it was to do nothing and end 0"
holds "${root}/young/.git" "${untouched}" "after git's own clean-up behind a lock"
# Held by a process that is neither this one nor the program's, and
# that reached the file by another name: a holder is told by the
# file's number, not by how it spells the path.
ln "${root}/held-open/.git/objects/maintenance.lock" "${here}/another-name"
sleep infinity 9<"${here}/another-name" &
holder=$!
run "${git}" "${state}" --keep "${root}" 3
kill "${holder}"
ended 0 "a lock that is held, a young one and a written one"
[[ -e ${root}/held-open/.git/objects/maintenance.lock ]] || fail "a lock a process held open was removed"
[[ -e ${root}/young/.git/objects/maintenance.lock ]] || fail "a lock under six hours old was removed"
[[ -e ${root}/nearly/.git/objects/maintenance.lock ]] || fail "a lock five hours old was removed"
[[ -e ${root}/written/.git/objects/maintenance.lock ]] || fail "a lock that isn't empty was removed"
holds "${root}/held-open/.git" "${untouched}" "behind a held lock"
says "stale locks removed: 0 (none);" "locks that stand"
says "behind a standing lock: 4;" "locks that stand"
says "${root}/held-open/.git with 0 packs and 15002 loose, since a maintenance lock stands in it" "a held lock"
says "${root}/young/.git with 0 packs and 15002 loose, since a maintenance lock stands in it" "a young lock"

# A part-written pack a day old that nobody holds goes, with its bytes,
# and so do its index and reverse index; a young one, one a process
# holds, a whole pack's files and a file so named anywhere but in the
# pack folder stay.
root=${here}/part-written
mkdir -p "${root}"
"${git}" init -q --bare "${root}/bare.git"
pack=${root}/bare.git/objects/pack
printf 'twelve bytes' >"${pack}/tmp_pack_old"
printf 'held' >"${pack}/tmp_pack_held"
printf 'young' >"${pack}/tmp_idx_young"
printf 'nearly' >"${pack}/tmp_pack_nearly"
touch -d '23 hours ago' "${pack}/tmp_pack_nearly"
printf 'index' >"${pack}/tmp_idx_old"
printf 'rev' >"${pack}/tmp_rev_old"
printf 'whole' >"${pack}/pack-old.pack"
printf 'no pack' >"${pack%/*}/tmp_pack_outside"
touch -d '25 hours ago' "${pack}/tmp_pack_old" "${pack}/tmp_pack_held" "${pack}/tmp_idx_old" "${pack}/tmp_rev_old" "${pack}/pack-old.pack" "${pack%/*}/tmp_pack_outside"
sleep infinity 9<"${pack}/tmp_pack_held" &
holder=$!
run "${git}" "${state}" --keep "${root}" 1
kill "${holder}"
ended 0 "part-written packs"
[[ ! -e ${pack}/tmp_pack_old && ! -e ${pack}/tmp_idx_old && ! -e ${pack}/tmp_rev_old ]] ||
	fail "a part-written pack, index or reverse index a day old still stands"
[[ -e ${pack}/tmp_pack_held && -e ${pack}/tmp_idx_young && -e ${pack}/tmp_pack_nearly && -e ${pack}/pack-old.pack && -e ${pack%/*}/tmp_pack_outside ]] ||
	fail "a part-written pack that was held or young, a whole pack, or a file so named outside the pack folder, was removed"
says "part-written pack files removed: 3 of 20 bytes;" "a part-written pack"
says "${root}: 1 repositories to keep" "a bare repository"

# A repository whose own config turns git's clean-up off is left, either
# way of saying so, with the stale lock in it, and named.
root=${here}/own-setting
cluttered "${root}/gc-auto"
cluttered "${root}/maintenance-auto"
"${git}" -C "${root}/gc-auto" config gc.auto 0
"${git}" -C "${root}/maintenance-auto" config maintenance.auto false
stale_lock "${root}/gc-auto"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "repositories that keep themselves"
holds "${root}/gc-auto/.git" "${untouched}" "with gc.auto 0"
holds "${root}/maintenance-auto/.git" "${untouched}" "with maintenance.auto false"
[[ -e ${root}/gc-auto/.git/objects/maintenance.lock ]] || fail "a lock in a repository that keeps itself was removed"
says "left to their own setting: 2;" "repositories that keep themselves"
says "${root}/gc-auto/.git with 0 packs and 15002 loose, since its own config turns git's clean-up off" "gc.auto 0"

# One that borrows another store's objects, and one whose config names
# a command for git's gc, are left with their stale locks and named
# with their packs and bytes.
root=${here}/reaching
cluttered "${here}/a-store/lent"
cluttered "${root}/borrowing"
cluttered "${root}/commanding"
cluttered "${root}/commanding-beside"
echo "${here}/a-store/lent/.git/objects" >"${root}/borrowing/.git/objects/info/alternates"
"${git}" -C "${root}/commanding" config gc.recentObjectsHook "echo ran >${here}/a-command-ran"
# The same named in the config git reads beside the first, for the main
# worktree.
"${git}" -C "${root}/commanding-beside" config extensions.worktreeConfig true
"${git}" -C "${root}/commanding-beside" config --worktree gc.recentObjectsHook "echo ran >${here}/a-command-ran"
# And named in a file that config takes in for this repository alone,
# which git reads only where it is told which repository it is in.
cluttered "${root}/commanding-where-it-is"
"${git}" -C "${root}/commanding-where-it-is" config extensions.worktreeConfig true
"${git}" -C "${root}/commanding-where-it-is" config --worktree \
	"includeIf.gitdir:${root}/commanding-where-it-is/.path" "${here}/a-command-apart"
printf '[gc]\n\trecentObjectsHook = echo ran >%s\n' "${here}/a-command-ran" >"${here}/a-command-apart"
stale_lock "${root}/borrowing"
stale_lock "${root}/commanding"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "repositories that reach past themselves"
holds "${root}/commanding-where-it-is/.git" "${untouched}" "naming a command for git's gc where its worktree's config takes it in for it alone"
holds "${root}/borrowing/.git" "${untouched}" "borrowing another's objects"
holds "${root}/commanding/.git" "${untouched}" "naming a command for git's gc"
holds "${root}/commanding-beside/.git" "${untouched}" "naming a command for git's gc in its worktree's config"
[[ -e ${root}/borrowing/.git/objects/maintenance.lock && -e ${root}/commanding/.git/objects/maintenance.lock ]] ||
	fail "a lock in a repository left untouched was removed"
[[ ! -e ${here}/a-command-ran ]] || fail "the command a repository's config names was run"
says "left untouched: 4 (" "repositories that reach past themselves"
says "${root}/borrowing/.git with 0 packs and " "a borrowing repository"
says " bytes, since it borrows another store's objects" "a borrowing repository"
says " bytes, since its own config names a command for git's gc to run" "a commanding repository"
says "repacked: 0 (none);" "repositories that reach past themselves"

# A repository whose objects or whose .git are a link into another
# store, and one that names a common folder, are never opened: the
# store they lead to keeps its stale lock and its clutter.
root=${here}/linked
stale_lock "${here}/a-store/lent"
"${git}" init -q "${root}/linked-objects"
rm -rf "${root}/linked-objects/.git/objects"
ln -s "${here}/a-store/lent/.git/objects" "${root}/linked-objects/.git/objects"
mkdir -p "${root}/linked-git"
ln -s "${here}/a-store/lent/.git" "${root}/linked-git/.git"
"${git}" init -q "${root}/common"
echo "${here}/a-store/lent/.git" >"${root}/common/.git/commondir"
# The two a command that writes only a clone's objects could lay: its
# packs a link, and one folder of its loose objects a link.
"${git}" init -q "${root}/linked-packs"
rm -rf "${root}/linked-packs/.git/objects/pack"
ln -s "${here}/a-store/lent/.git/objects/pack" "${root}/linked-packs/.git/objects/pack"
"${git}" init -q "${root}/linked-loose"
ln -s "${here}/a-store/lent/.git/objects/info" "${root}/linked-loose/.git/objects/17"
# And among its refs and logs, which such a command writes as well:
# its branches a link, and a link some folders down, which the listing
# takes for a plain repository and the look before git runs finds.
"${git}" init -q "${root}/linked-refs"
rm -rf "${root}/linked-refs/.git/refs/heads"
ln -s "${here}/a-store/lent/.git/refs/heads" "${root}/linked-refs/.git/refs/heads"
cluttered "${root}/linked-deep"
stale_lock "${root}/linked-deep"
mkdir -p "${root}/linked-deep/.git/refs/heads/a"
ln -s "${here}/a-store/lent/.git/refs/heads" "${root}/linked-deep/.git/refs/heads/a/b"
cluttered "${root}/linked-logs"
mkdir -p "${root}/linked-logs/.git/logs/refs"
ln -s "${here}/a-store/lent/.git/logs" "${root}/linked-logs/.git/logs/refs/elsewhere"
# And in the three stores git keeps beside them, and the folder it
# keeps for its worktrees.
for beside in reftable lfs rr-cache worktrees; do
	"${git}" init -q "${root}/linked-${beside}"
	mkdir -p "${root}/linked-${beside}/.git/${beside}/deeper"
	ln -s "${here}/a-store/lent/.git/info" "${root}/linked-${beside}/.git/${beside}/deeper/elsewhere"
done
# And a link named as a part-written pack a day old: its repository is
# passed over whole for it, so it stays with what it leads to.
"${git}" init -q --bare "${root}/linked-part.git"
printf 'elsewhere' >"${here}/linked-to"
ln -s "${here}/linked-to" "${root}/linked-part.git/objects/pack/tmp_pack_link"
touch -h -d '25 hours ago' "${root}/linked-part.git/objects/pack/tmp_pack_link"
touch -d '25 hours ago' "${here}/linked-to"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "repositories linked elsewhere"
says "${root}: 7 repositories to keep" "repositories linked elsewhere"
says "linked elsewhere and passed over: 13 (" "repositories linked elsewhere"
for beside in part.git reftable/.git lfs/.git rr-cache/.git worktrees/.git; do
	grep -qE "linked elsewhere and passed over: 13 \(.*${root}/linked-${beside}[;)]" "${here}/said" ||
		fail "a repository with a link in its ${beside%%[./]*} wasn't named as passed over"
done
[[ -L ${root}/linked-part.git/objects/pack/tmp_pack_link && -e ${here}/linked-to ]] || fail "a link named as a part-written pack, or what it leads to, was removed"
says "${root}/linked-deep/.git" "a repository with a link some folders down in its refs"
says "repacked: 0 (none); needed nothing: 0;" "repositories linked elsewhere"
[[ -e ${root}/linked-deep/.git/objects/maintenance.lock ]] || fail "a lock was removed in a repository with a link among its refs"
holds "${root}/linked-deep/.git" "${untouched}" "a repository with a link among its refs"
holds "${root}/linked-logs/.git" "${untouched}" "a repository with a link among its logs"
[[ -e ${here}/a-store/lent/.git/objects/maintenance.lock ]] || fail "a lock was removed through a link"
holds "${here}/a-store/lent/.git" "${untouched}" "a store reached only through links"

# One find can't read through, or not in its minute, is left with its
# lock and fails the run by that reason, not as linked.
state_apart
root=${here}/unlooked
cluttered "${root}/unreadable"
stale_lock "${root}/unreadable"
mkdir "${root}/unreadable/.git/objects/closed"
chmod a-rwx "${root}/unreadable/.git/objects/closed"
run "${git}" "${state}" --keep "${root}" 2
chmod u+rwx "${root}/unreadable/.git/objects/closed"
ended 1 "a repository find can't read through"
says "failed: 1 (${root}/unreadable/.git: find ended 1, so no link in it could be ruled out);" "a repository find can't read through"
says "linked elsewhere and passed over: 0 (none);" "a repository find can't read through"
[[ $(<"${state}/failed") == "failed in 1 (${root}/unreadable/.git: find ended 1, so no link in it could be ruled out)" ]] ||
	fail "the failure's mark doesn't name the repository find couldn't read through"
rm -f "${state}/failed"
printf '#!%s\nexec sleep infinity\n' "${BASH}" >"${here}/slow-find"
chmod +x "${here}/slow-find"
UPKEEP_LOOK_AT_MOST=1 UPKEEP_FIND=${here}/slow-find run "${git}" "${state}" --keep "${root}" 2
ended 1 "a repository find doesn't read through in its time"
says "/.git: find didn't end in 1 s, so no link in it could be ruled out" "a repository find doesn't read through in its time"
[[ -e ${root}/unreadable/.git/objects/maintenance.lock ]] || fail "a lock was removed in a repository find couldn't look through"
holds "${root}/unreadable/.git" "${untouched}" "a repository find couldn't look through"
# A find that counts its calls and fails those find-fails names. One
# that fails at the look just before git's clean-up, both its tries,
# fails the run as the first look's does; one that fails once is tried
# again, since a folder git removed under it may end it so.
real_find=$(command -v find)
cat >"${here}/counting-find" <<EOF
#!${BASH}
calls=\$(cat "${here}/find-calls" 2>/dev/null) || calls=0
calls=\$((calls + 1))
echo "\${calls}" >"${here}/find-calls"
case " \$(<"${here}/find-fails") " in
*" \${calls} "*) exit 2 ;;
*) ;;
esac
exec "${real_find}" "\$@"
EOF
chmod +x "${here}/counting-find"
rm -f "${state}/failed"
echo "2 3" >"${here}/find-fails"
UPKEEP_FIND=${here}/counting-find run "${git}" "${state}" --keep "${root}" 2
ended 1 "a find that fails at the look just before git"
says "failed: 1 (${root}/unreadable/.git: find ended 2, so no link in it could be ruled out);" "a find that fails at the look just before git"
holds "${root}/unreadable/.git" "${untouched}" "a repository find couldn't look through just before git"
rm -f "${state}/failed" "${here}/find-calls"
echo "1" >"${here}/find-fails"
UPKEEP_FIND=${here}/counting-find run "${git}" "${state}" --keep "${root}" 2
ended 0 "a find that fails once"
says "failed: 0 (none);" "a find that fails once"
holds "${root}/unreadable/.git" "1 packs, 0 loose" "a repository find failed in once"
# A link laid after the first look, here as git reads the config, is
# found by the look just before git's clean-up, which doesn't run, and
# fails the run: nothing but a command at work against it lays one then.
cat >"${here}/git-laying-a-link" <<EOF
#!${BASH}
case " \$* " in
*" config "*) ln -s "${here}/a-store/lent/.git/refs/heads" "${root}/laid/.git/refs/laid" ;;
*) ;;
esac
exec "${git}" "\$@"
EOF
chmod +x "${here}/git-laying-a-link"
cluttered "${root}/laid"
state=${here}/state
run "${here}/git-laying-a-link" "${state}" --keep "${root}/laid" 0
ended 1 "a link laid after the first look"
says "linked elsewhere and passed over: 1 (${root}/laid/.git);" "a link laid after the first look"
says "failed: 1 (${root}/laid/.git: a link was laid in it as this run came to it);" "a link laid after the first look"
rm -f "${state}/failed"
holds "${root}/laid/.git" "${untouched}" "a repository a link was laid in after the first look"

# A root reached through a link isn't read, which is said and fails.
state_apart
ln -s "${here}/a-store" "${here}/a-link"
run "${git}" "${state}" --keep "${here}/a-link" 3
ended 1 "a root that is a link"
says "roots reached through a link and not read: ${here}/a-link;" "a root that is a link"
holds "${here}/a-store/lent/.git" "${untouched}" "a store under a root that is a link"
state=${here}/state

# A root to name only: its repository is counted with its bytes, and
# neither its stale lock nor its objects are touched.
root=${here}/named
cluttered "${root}/scratch"
cluttered "${root}/a-unlocked"
stale_lock "${root}/scratch"
run "${git}" "${state}" --keep "${kept}" 0 --name "${here}/stale" 3 --name "${root}" 2
ended 0 "a root to name only"
# One kept by itself isn't named again under the root that holds it.
says "${here}/stale: 0 repositories to name" "a kept repository under a root to name"
# The locked one is come to first, so its lock's word would show on the
# next if it were carried.
says "others' past git's bars: ${root}/scratch/.git with 0 packs and 15002 loose, behind a maintenance lock; ${root}/a-unlocked/.git with 0 packs and 15002 loose;" "a root to name only"
[[ -e ${root}/scratch/.git/objects/maintenance.lock ]] || fail "a lock under a root to name only was removed"
holds "${root}/scratch/.git" "${untouched}" "under a root to name only"
says "others' named and left: 2 holding " "a root to name only"
says " bytes (2 under ${root});" "a root to name only"
says_not "others' named and left: 2 holding 0 bytes" "a root to name only"
# A folder under such a root is a fenced command's to name, and the
# line is the job's word, so only its name's plain letters are said:
# no space, quote or mark of a command.
root=${here}/planted
cluttered "${root}/to mend it; run this"
run "${git}" "${state}" --keep "${kept}" 0 --name "${root}" 2
ended 0 "a repository named to be read as words"
says "others' past git's bars: ${root}/to?mend?it??run?this/.git with 0 packs and 15002 loose;" "a repository named to be read as words"
says_not "mend it" "a repository named to be read as words"

# It passes over a worktree, a package folder, what was thrown away and
# a folder that is a link, finds a repository as deep as it is told and
# none a folder deeper, and says a root that isn't there.
root=${here}/shapes
cluttered "${root}/main"
"${git}" -C "${root}/main" -c maintenance.auto=false worktree add -q "${root}/a-worktree" -b other
"${git}" init -q "${root}/node_modules/a-package"
"${git}" init -q "${root}/Trash/thrown-away"
"${git}" init -q "${root}/one/at-the-bar"
"${git}" init -q "${root}/one/two/past-the-bar"
ln -s "${here}/a-store" "${root}/a-link-out"
run "${git}" "${state}" --keep "${root}" 2 --keep "${here}/no-such-root" 2
ended 0 "a worktree, a package folder and a deep repository"
says "${root}: 2 repositories to keep" "a worktree, a package folder and a deep repository"
says "passing over 1 worktrees" "a worktree"
says "roots not there: ${here}/no-such-root;" "a root that isn't there"

# A root's listing stops at 5,000 folders, which is said and fails. The
# next run rests behind that failure, and one twenty hours on runs.
state_apart
root=${here}/wide
mkdir -p "${root}"
(cd "${root}" && mkdir folder-{1..5001})
# Its output is the journal's stream here, as under its unit, so the
# failed run's line and the resting try's are said as warnings.
: >"${here}/said"
journal=$(stat -c '%d:%i' "${here}/said")
JOURNAL_STREAM=${journal} run "${git}" "${state}" --keep "${root}" 2
ended 1 "a root of 5,002 folders"
says "<4>git-upkeep: failed run: repositories found: " "a root of 5,002 folders, said to the journal"
says "roots cut short: ${root} at 5000 folders with 2 unread;" "a root of 5,002 folders"
says "git-upkeep: failed run: repositories found: " "a root of 5,002 folders"
[[ -f ${state}/failed && ! -L ${state}/failed && $(<"${state}/failed") == "failed in 0; a root cut short or reached through a link (none)" ]] ||
	fail "a run that failed with git failing nowhere didn't say what did in its mark"
JOURNAL_STREAM=${journal} run "${git}" "${state}" --keep "${here}/stale" 3
ended 75 "a run after one that failed"
says "<4>git-upkeep: the last run failed " "a run after one that failed, said to the journal"
says "so this one rests" "a run after one that failed"
says "said what failed in its line, which the journal holds where its unit ran it" "a run after one that failed"
says "or once ${state}/failed is removed" "a run after one that failed"
lines=$(wc -l <"${state}/lines")
[[ ${lines} == 1 ]] || fail "a run that rested left ${lines} lines in the state folder, not the failed run's 1"
touch -d '19 hours ago' "${state}/failed"
run "${git}" "${state}" --keep "${here}/stale" 3
ended 75 "a run nineteen hours after one that failed"
touch -d '21 hours ago' "${state}/failed"
run "${git}" "${state}" --keep "${here}/stale" 3
ended 0 "a run twenty hours after one that failed"
says "git-upkeep: repositories found: " "a run twenty hours after one that failed"
[[ ! -e ${state}/failed ]] || fail "a run that went well left the failure's mark"
# A mark dated ahead of the clock rests nothing. Nor does a run clear
# another's probe or new file, only one a day old that a killed run
# left: a plain file named as a run names its own, and neither a
# folder, a link nor a file of another name.
touch -d 'tomorrow' "${state}/failed"
: >"${state}/probe.anothr"
: >"${state}/small-steps.3.4"
old=(probe.killed lines.1.2 small-steps.5.6 failed.7.8)
stays=(lines.kept failed.9.log small-steps.1.2.3 lines.4.4 failed.5.5)
(cd "${state}" && touch "${old[@]}" "${stays[@]:0:3}" "${here}/led-to" && mkdir lines.4.4 && ln -s "${here}/led-to" failed.5.5 &&
	touch -h -d '25 hours ago' "${old[@]}" "${stays[@]}")
run "${git}" "${state}" --keep "${here}/stale" 3
ended 0 "a run behind a failure's mark dated tomorrow"
[[ -e ${state}/probe.anothr && -e ${state}/small-steps.3.4 ]] || fail "a run removed a probe or a new file under a day old, which is another run's"
for each in "${old[@]}"; do
	[[ ! -e ${state}/${each} ]] || fail "a run left ${each} a day old, which a killed run left"
done
for each in "${stays[@]}"; do
	[[ -e ${state}/${each} || -L ${state}/${each} ]] || fail "a run removed ${each}, which is no file a run of its own makes"
done
(cd "${state}" && rm -f probe.anothr small-steps.3.4 lines.kept failed.9.log small-steps.1.2.3 failed.5.5 && rmdir lines.4.4)
state=${here}/state

# The disk short of the room a repack waits for: nothing is repacked,
# and the repository is named with why.
root=${here}/no-room
cluttered "${root}/big"
UPKEEP_FREE_AT_LEAST=$((1 << 62)) run "${git}" "${state}" --keep "${root}" 2
ended 0 "a disk short of room"
holds "${root}/big/.git" "${untouched}" "on a disk short of room"
says "without room on the disk: 1;" "a disk short of room"
says "${root}/big/.git with 0 packs and 15002 loose, since its disk has " "a disk short of room"

# A program given to --unless is asked just before git starts in a
# repository and lets it only by ending 1. One that ends 0 bars that
# repository and the rest, which aren't asked about: the run says so,
# keeps its line, ends 75 and neither lays a failure's mark nor lifts
# the old one that lies there.
root=${here}/barred
cluttered "${root}/a-third"
cluttered "${root}/m-second"
cluttered "${root}/z-first"
cat >"${here}/free" <<EOF
#!${BASH}
echo asked >>"${here}/free-asked"
pwd >"${here}/free-stood"
exit 1
EOF
cat >"${here}/busy-at-the-second" <<EOF
#!${BASH}
echo asked >>"${here}/busy-asked"
asked=\$(wc -l <"${here}/busy-asked")
((asked < 2)) || exit 0
exit 1
EOF
printf '#!%s\nexit 3\n' "${BASH}" >"${here}/cant-tell"
printf '#!%s\nexec sleep infinity\n' "${BASH}" >"${here}/hung"
printf '#!%s\necho began >"%s"\nexec sleep infinity\n' "${BASH}" "${here}/bar-began" >"${here}/slow-bar"
chmod +x "${here}/free" "${here}/busy-at-the-second" "${here}/cant-tell" "${here}/hung" "${here}/slow-bar"
touch -d '21 hours ago' "${state}/failed"
run --unless "${here}/free" --unless "${here}/busy-at-the-second" "${git}" "${state}" --keep "${root}" 2
ended 75 "a bar met at the second repository"
# A bar is started from /, as git is, and not from the state folder.
[[ $(<"${here}/free-stood") == / ]] || fail "a bar was started from $(<"${here}/free-stood"), not from /"
holds "${root}/z-first/.git" "1 packs, 0 loose" "before a bar was met"
holds "${root}/m-second/.git" "${untouched}" "where a bar was met"
holds "${root}/a-third/.git" "${untouched}" "after a bar was met"
says "barred by busy-at-the-second after 1 of them;" "a bar met at the second repository"
says "${root}/m-second/.git with 0 packs and 15002 loose, since busy-at-the-second barred git from starting" "a bar met at the second repository"
says_not "failed run:" "a bar met at the second repository"
asked=$(wc -l <"${here}/free-asked")
[[ ${asked} == 2 ]] || fail "the first of two bars was asked ${asked} times over two repositories git came to, not twice"
asked=$(wc -l <"${here}/busy-asked")
[[ ${asked} == 2 ]] || fail "the bar that was met was asked ${asked} times, not twice, so the rest were asked about"
[[ -e ${state}/failed ]] || fail "a run a bar ended lifted a failure's mark, as only one that went well may"
rm -f "${state}/failed"
tail -n 1 "${state}/lines" | grep -qF "barred by busy-at-the-second after 1 of them;" || fail "a run a bar ended kept no line saying so"

# One that can't tell bars as one that says so does, and so does one
# that doesn't answer in its time.
run --unless "${here}/cant-tell" "${git}" "${state}" --keep "${root}" 2
ended 75 "a bar that can't tell"
says "barred by cant-tell, which ended 3 after 0 of them;" "a bar that can't tell"
UPKEEP_BAR_AT_MOST=1 run --unless "${here}/hung" "${git}" "${state}" --keep "${root}" 2
ended 75 "a bar that doesn't answer"
says "barred by hung, which didn't answer in 1 s after 0 of them;" "a bar that doesn't answer"
holds "${root}/m-second/.git" "${untouched}" "behind a bar that doesn't answer"
[[ ! -e ${state}/failed ]] || fail "a run a bar ended laid a failure's mark"

# A look starts no git, so it asks none.
rm -f "${here}/free-asked"
run --look --unless "${here}/free" "${git}" "${state}" --keep "${root}" 2
ended 0 "a look given a bar"
[[ ! -e ${here}/free-asked ]] || fail "a look asked a bar, though it starts no git"

# A stop while a bar is asked ends the program asked, and is said as
# the stop it is, not as a bar.
"${upkeep}" --unless "${here}/slow-bar" "${git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 &
program=$!
for _ in {1..600}; do
	[[ ! -e ${here}/bar-began ]] || break
	sleep 0.1
done
[[ -e ${here}/bar-began ]] || fail "the bar hadn't been asked a minute after the program started"
kill -TERM "${program}"
status=0
wait "${program}" || status=$?
ended 143 "a TERM while a bar is asked"
says "stopped by TERM after 1 of them;" "a TERM while a bar is asked"
says_not "barred by" "a TERM while a bar is asked"

# A run a bar ended that failed in a repository before it fails, says
# both and lays its mark.
state_apart
echo '[broken' >>"${root}/z-first/.git/config"
rm -f "${here}/busy-asked"
run --unless "${here}/busy-at-the-second" "${git}" "${state}" --keep "${root}" 2
ended 1 "a bar met after a repository git failed in"
says "git-upkeep: failed run: repositories found: 3 in " "a bar met after a repository git failed in"
says "barred by busy-at-the-second after 1 of them;" "a bar met after a repository git failed in"
grep -qF "failed in 1 (${root}/z-first/.git: git ended " "${state}/failed" || fail "a run a bar ended laid no mark for the repository git failed in before it"
state=${here}/state

# git failing in one repository fails the run, which still keeps the
# next: the listing hands the last name over first, so the broken one
# comes before the sound one.
state_apart
root=${here}/one-fails
cluttered "${root}/a-sound"
cluttered "${root}/z-broken"
echo '[broken' >>"${root}/z-broken/.git/config"
# A journal stream a shell carried on to a terminal is not this output.
JOURNAL_STREAM=1:1 run "${git}" "${state}" --keep "${root}" 2
ended 1 "a repository git fails in"
says "failed: 1 (${root}/z-broken/.git: git ended " "a repository git fails in"
says "git-upkeep: failed run: repositories found: " "a repository git fails in"
says_not "<4>" "a repository git fails in, said to no journal"
# What git said of it is marked as git's, as every line is the job's.
says "git-upkeep: git said: " "a repository git fails in"
! grep -qv '^git-upkeep: ' "${here}/said" || fail "a line of the run's isn't marked as the job's: $(grep -v '^git-upkeep: ' "${here}/said" || true)"
grep -qF "failed in 1 (${root}/z-broken/.git: git ended " "${state}/failed" || fail "the failure's mark doesn't name the repository git failed in"
holds "${root}/a-sound/.git" "1 packs, 0 loose" "after a repository git fails in"
state=${here}/state

# A store too large for git's gc to rewrite whole gets its geometric
# fold, which packs the loose objects too; the pressure it reads is
# under the bar and stops nothing.
root=${here}/large
cluttered "${root}/store"
echo "some avg10=3.00 avg60=0.00 avg300=0.00 total=1" >"${here}/pressure"
echo "full avg10=1.00 avg60=0.00 avg300=0.00 total=1" >>"${here}/pressure"
UPKEEP_WHOLE_AT_MOST=1000 UPKEEP_PRESSURE=${here}/pressure run "${git}" "${state}" --keep "${root}" 2
ended 0 "a large store"
holds "${root}/store/.git" "1 packs, 0 loose" "a large store"
# git 2.51's gc writes no index over the packs; the geometric fold does,
# and on git 2.56 a plain run is that fold too, so there the run's own
# words below are what tell the task was named.
[[ -e ${root}/store/.git/objects/pack/multi-pack-index ]] || fail "a large store was packed by something other than git's geometric fold"
says "so only its small packs are folded" "a large store"
says "to 1 and 0, folding its small packs only)" "a large store"
says "reads its own memory pressure in ${here}/pressure" "a large store"
says "stopped under memory pressure: 0 (none);" "a large store"

# One remembered as stopped under memory pressure gets git's own
# incremental repack, which packs its loose objects and leaves them for
# the next run to drop.
state_apart
root=${here}/stepped
cluttered "${root}/store"
mkdir -p "${state}"
echo "${root}/store/.git" >"${state}/small-steps"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "a store on the small step"
holds "${root}/store/.git" "1 packs, 15002 loose" "a store on the small step"
says "to 1 and 15002, on the small step)" "a store on the small step"
says "on the small step: 1 (${root}/store/.git);" "a store on the small step"
# No more than 5,000 lines of that file are read, whatever they name,
# here one path over and over; nor more bytes than those could hold,
# though bash counts no NUL it reads; and it is never read through a
# link.
{
	printf '/nowhere\n%.0s' {1..5000}
	echo "${root}/store/.git"
} >"${state}/small-steps"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "a store named past the lines read"
says "on the small step: 0 (none);" "a store named past the lines read"
# A terabyte of nothing and no line, which no machine reads through
# in a minute.
: >"${state}/small-steps"
truncate -s 1T "${state}/small-steps"
status=0
timeout 60 "${upkeep}" "${git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 || status=$?
ended 0 "a list of the remembered that is a terabyte of nothing"
# Nor are the kept lines read through where they are one: the run
# keeps its own line and what the file's end held, which is nothing.
: >"${state}/small-steps"
truncate -s 1T "${state}/lines"
status=0
timeout 60 "${upkeep}" "${git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 || status=$?
ended 0 "kept lines that are a terabyte of nothing"
lines=$(wc -l <"${state}/lines")
size=$(stat -c %s "${state}/lines")
[[ ${lines} == 1 && ${size} -lt 65536 ]] || fail "a run after a terabyte of nothing kept ${lines} lines of ${size} bytes, not its own alone"
echo "${root}/store/.git" >"${here}/steps-elsewhere"
ln -sf "${here}/steps-elsewhere" "${state}/small-steps"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "a store named through a link"
says "on the small step: 0 (none);" "a store named through a link"
state=${here}/state

# A shallow repository is only packed, by the two tasks of git's that
# take no object away, and counted. The clone here is one of 40 commits
# cut to 5 as a typed `git fetch --depth` cut one, which hides 105
# objects, with the pack that holds them 15 days old and 52 small packs
# beside it: there git's own clean-up drops all 105, by its gc or by
# its fold of every pack into one, which the large store's road is as
# well. After the run each is still in the store, and with the shallow
# file taken away the clone reads whole with no remote to ask.
origin=${here}/shallow-origin
"${git}" init -q -b main "${origin}"
for number in {1..40}; do
	seq "${number}" $((number + 400)) >"${origin}/file"
	"${git}" -C "${origin}" add .
	"${git}" -C "${origin}" -c maintenance.auto=false -c gc.auto=0 commit -q -m "Commit ${number}"
done
cut=${here}/shallow/cut
mkdir -p "${cut%/*}"
"${git}" -c maintenance.auto=false -c gc.auto=0 clone -q "file://${origin}" "${cut}"
"${git}" -C "${cut}" cat-file --batch-all-objects --batch-check='%(objectname)' | sort >"${here}/shallow-all"
"${git}" -C "${cut}" -c maintenance.auto=false -c gc.auto=0 fetch -q --depth 5 origin main
"${git}" -C "${cut}" rev-list --objects --all --reflog | cut -d' ' -f1 | sort >"${here}/shallow-reached"
comm -23 "${here}/shallow-all" "${here}/shallow-reached" >"${here}/shallow-hidden"
hidden=$(wc -l <"${here}/shallow-hidden")
held=$(wc -l <"${here}/shallow-all")
[[ ${hidden} == 105 ]] || fail "the cut hid ${hidden} objects of the clone's ${held}, not 105"
# The one pack the clone came with, which holds everything the cut hid.
came_with=("${cut}"/.git/objects/pack/pack-*.pack)
((${#came_with[@]} == 1)) || fail "the cut clone holds ${#came_with[@]} packs before any work in it, not the 1 it came with"
hides=${came_with[0]##*/}
hides=${hides%.pack}
for number in {1..52}; do
	seq "${number}" $((number + 300)) >"${cut}/more-${number}"
	"${git}" -C "${cut}" add .
	"${git}" -C "${cut}" -c maintenance.auto=false -c gc.auto=0 commit -q -m "More ${number}"
	"${git}" -C "${cut}" -c maintenance.auto=false -c gc.auto=0 repack -q -d
done
# How many of the objects the cut hid a store still holds.
hidden_left() {
	"${git}" --git-dir="$1" cat-file --batch-check='%(objectname) %(objecttype)' <"${here}/shallow-hidden" |
		grep -vc ' missing$' || true
}
# A copy of the cut clone, with the pack that holds what is hidden aged
# last, since a copy and every write of an object it holds make it
# young again.
cut_clone() {
	mkdir -p "${1%/*}"
	cp -r "${cut}" "$1"
	touch -d '15 days ago' "$1"/.git/objects/pack/"${hides}".*
}
# The run left every hidden object, and the clone whole without its
# shallow file.
kept_whole() {
	local left
	left=$(hidden_left "$1/.git")
	[[ ${left} == "${hidden}" ]] || fail "$2: ${left} of the ${hidden} objects its cut hid are left"
	rm -f "$1/.git/shallow"
	"${git}" -C "$1" rev-list --objects --all >/dev/null 2>&1 ||
		fail "$2: with its shallow file taken away it no longer reads whole"
}
root=${here}/shallow-kept
cut_clone "${root}/cut"
# What this proves the program against: git's own clean-up there, as
# the program runs it in a repository with its whole history.
cut_clone "${here}/shallow-gits-own/cut"
"${git}" --git-dir="${here}/shallow-gits-own/cut/.git" maintenance run --auto >/dev/null 2>&1 ||
	fail "git's own clean-up failed in a shallow clone"
left=$(hidden_left "${here}/shallow-gits-own/cut/.git")
[[ ${left} == 0 ]] || fail "git's own clean-up left ${left} of the ${hidden} objects a cut hid, so this case proves nothing"
# A look counts it and changes nothing.
run --look "${git}" "${state}" --keep "${root}" 2
ended 0 "a look at a shallow repository"
says "shallow and only packed: 1;" "a look at a shallow repository"
holds "${root}/cut/.git" "53 packs, 0 loose" "a shallow repository after a look"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "a shallow repository"
says "shallow and only packed: 1;" "a shallow repository"
says "repacked: 1 (${root}/cut/.git from 53 packs and 0 loose to " "a shallow repository"
says ", only packed since it is shallow)" "a shallow repository"
kept_whole "${root}/cut" "a shallow repository"
# One too large for git's gc to rewrite whole gets no geometric fold.
root=${here}/shallow-large
cut_clone "${root}/cut"
UPKEEP_WHOLE_AT_MOST=1000 run "${git}" "${state}" --keep "${root}" 2
ended 0 "a large shallow repository"
says "shallow and only packed: 1;" "a large shallow repository"
says_not "so only its small packs are folded" "a large shallow repository"
kept_whole "${root}/cut" "a large shallow repository"
# One on the small step is counted as shallow too, and loses nothing.
state_apart
root=${here}/shallow-stepped
cut_clone "${root}/cut"
mkdir -p "${state}"
echo "${root}/cut/.git" >"${state}/small-steps"
run "${git}" "${state}" --keep "${root}" 2
ended 0 "a shallow repository on the small step"
says "on the small step: 1 (${root}/cut/.git); shallow and only packed: 1;" "a shallow repository on the small step"
kept_whole "${root}/cut" "a shallow repository on the small step"
state=${here}/state
# One git doesn't say is whole counts as shallow, whether git fails at
# the asking or doesn't answer in its time, and so does one with a
# shallow file git can't read, of which git says it is whole. Each is
# given the two tasks alone, which pack the loose objects and leave
# them for the next run to drop.
cat >"${here}/git-unsure-of-depth" <<EOF
#!${BASH}
case " \$* " in
*" rev-parse "*)
	[[ ! -e "${here}/depth-hangs" ]] || exec sleep infinity
	exit 128
	;;
*" maintenance "*) echo "\$*" >>"${here}/depth-given" ;;
*) ;;
esac
exec "${git}" "\$@"
EOF
chmod +x "${here}/git-unsure-of-depth"
root=${here}/unsure-of-depth
cluttered "${root}/unsaid"
run "${here}/git-unsure-of-depth" "${state}" --keep "${root}" 2
ended 0 "a repository git fails to say the depth of"
says "shallow and only packed: 1;" "a repository git fails to say the depth of"
holds "${root}/unsaid/.git" "1 packs, 15002 loose" "a repository git fails to say the depth of"
: >"${here}/depth-hangs"
root=${here}/unsure-of-depth-in-time
cluttered "${root}/unanswered"
UPKEEP_CONFIG_AT_MOST=1 run "${here}/git-unsure-of-depth" "${state}" --keep "${root}" 2
ended 0 "a repository git doesn't say the depth of in its time"
says "shallow and only packed: 1;" "a repository git doesn't say the depth of in its time"
holds "${root}/unanswered/.git" "1 packs, 15002 loose" "a repository git doesn't say the depth of in its time"
given=$(grep -cF -- "maintenance run --auto --task=loose-objects --task=incremental-repack" "${here}/depth-given" || true)
calls=$(wc -l <"${here}/depth-given")
[[ ${given} == 2 && ${calls} == 2 ]] ||
	fail "git was given other than its two packing tasks in a repository it didn't say the depth of: $(<"${here}/depth-given")"
root=${here}/closed-shallow-file
cluttered "${root}/closed"
: >"${root}/closed/.git/shallow"
chmod a-rwx "${root}/closed/.git/shallow"
run "${git}" "${state}" --keep "${root}" 2
chmod u+rw "${root}/closed/.git/shallow"
ended 0 "a repository with a shallow file git can't read"
says "shallow and only packed: 1;" "a repository with a shallow file git can't read"
holds "${root}/closed/.git" "1 packs, 15002 loose" "a repository with a shallow file git can't read"

# A part-written pack that can't be removed is said and fails the run,
# which still keeps the repository after it.
state_apart
root=${here}/stuck
cluttered "${root}/a-after"
"${git}" init -q --bare "${root}/z-stuck.git"
printf 'stuck' >"${root}/z-stuck.git/objects/pack/tmp_pack_old"
touch -d '25 hours ago' "${root}/z-stuck.git/objects/pack/tmp_pack_old"
chmod a-w "${root}/z-stuck.git/objects/pack"
run "${git}" "${state}" --keep "${root}" 2
chmod u+w "${root}/z-stuck.git/objects/pack"
ended 1 "a part-written pack that can't be removed"
says "couldn't remove a part-written pack file of 5 bytes" "a part-written pack that can't be removed"
holds "${root}/a-after/.git" "1 packs, 0 loose" "after a repository whose part-written pack can't be removed"
[[ $(<"${state}/failed") == "failed in 0; a lock, pack file or note it couldn't remove or write (none)" ]] ||
	fail "a run that couldn't remove a part-written pack marked '$(<"${state}/failed")'"
state=${here}/state

# Where lsof can't name a file the program itself holds open, nothing
# is removed, and the run fails.
state_apart
root=${here}/blind
cluttered "${root}/behind-a-lock"
stale_lock "${root}/behind-a-lock"
printf '#!%s\nexit 1\n' "${BASH}" >"${here}/blind-lsof"
chmod +x "${here}/blind-lsof"
UPKEEP_LSOF=${here}/blind-lsof run "${git}" "${state}" --keep "${root}" 2
ended 1 "an lsof that sees nothing"
[[ -e ${root}/behind-a-lock/.git/objects/maintenance.lock ]] || fail "a lock was removed on a blind lsof's word"
says "lsof can't name a file this program holds open" "an lsof that sees nothing"
says "behind a standing lock: 1;" "an lsof that sees nothing"
[[ $(<"${state}/failed") == "failed in 0; lsof blind (none)" ]] || fail "a run behind a blind lsof marked '$(<"${state}/failed")'"
# An lsof that doesn't end is blind the same way once its time is up,
# and no later; a look holds every file by it and fails as well.
printf '#!%s\nexec sleep infinity\n' "${BASH}" >"${here}/hung-lsof"
chmod +x "${here}/hung-lsof"
rm -f "${state}/failed"
status=0
UPKEEP_LSOF_AT_MOST=1 UPKEEP_LSOF=${here}/hung-lsof timeout 60 "${upkeep}" "${git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 || status=$?
ended 1 "an lsof that doesn't end"
[[ -e ${root}/behind-a-lock/.git/objects/maintenance.lock ]] || fail "a lock was removed behind an lsof that didn't end"
says "lsof didn't end in 1 s, so no lock or part-written pack is removed" "an lsof that doesn't end"
says "behind a standing lock: 1;" "an lsof that doesn't end"
[[ $(<"${state}/failed") == "failed in 0; lsof blind (none)" ]] || fail "a run behind an lsof that didn't end marked '$(<"${state}/failed")'"
rm -f "${state}/failed"
status=0
UPKEEP_LSOF_AT_MOST=1 UPKEEP_LSOF=${here}/hung-lsof timeout 60 "${upkeep}" --look "${git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 || status=$?
ended 1 "a look behind an lsof that doesn't end"
says "lsof didn't end in 1 s, so every lock and part-written pack counts as held" "a look behind an lsof that doesn't end"
says_not "would remove its stale maintenance lock" "a look behind an lsof that doesn't end"
state=${here}/state

# The line is kept where no link can lead it: a state folder that is a
# link fails the run before anything is removed, and a link left where
# the lines go is replaced, not read or written through.
state_apart
root=${here}/led
cluttered "${root}/behind-a-lock"
stale_lock "${root}/behind-a-lock"
mkdir -p "${here}/elsewhere"
ln -s "${here}/elsewhere" "${state}"
run "${git}" "${state}" --keep "${root}" 2
ended 1 "a state folder that is a link"
says "git-upkeep: failed run: " "a state folder that is a link"
[[ -e ${root}/behind-a-lock/.git/objects/maintenance.lock ]] || fail "a lock was removed with nowhere to keep the line"
written=("${here}/elsewhere"/*)
((${#written[@]} == 0)) || fail "a state folder that is a link was written through"
# Named with a slash after it, the link is still one.
run "${git}" "${state}/" --keep "${root}" 2
ended 1 "a state folder that is a link, named with a slash after it"
says "is a link or can't be written" "a state folder that is a link, named with a slash after it"
written=("${here}/elsewhere"/*)
((${#written[@]} == 0)) || fail "a state folder that is a link, named with a slash after it, was written through"
# A look refuses it as the run it stands in for would.
run --look "${git}" "${state}" --keep "${root}" 2
ended 1 "a look with a state folder that is a link"
says "is a link, where a run would keep nothing" "a look with a state folder that is a link"
says_not "repositories found" "a look with a state folder that is a link"
# A link laid at the state folder's name once the run is in it leads
# nothing away: the run, which fails over a root cut short, keeps its
# line and lays its mark in the folder it went into.
state_apart
cat >"${here}/swapping-find" <<EOF
#!${BASH}
[[ -L ${state} ]] || { mv "${state}" "${here}/moved-state" && ln -s "${here}/elsewhere" "${state}"; }
exec "${real_find}" "\$@"
EOF
chmod +x "${here}/swapping-find"
UPKEEP_FIND=${here}/swapping-find run "${git}" "${state}" --keep "${root}" 2 --keep "${here}/wide" 2
ended 1 "a link laid at the state folder's name as the run goes"
[[ -L ${state} ]] || fail "the find that lays a link at the state folder's name wasn't run"
written=("${here}/elsewhere"/*)
((${#written[@]} == 0)) || fail "a link laid at the state folder's name was written through"
lines=$(wc -l <"${here}/moved-state/lines") || lines=0
[[ ${lines} == 1 ]] || fail "the run kept ${lines} lines in the folder it went into, not 1"
marked=$(cat "${here}/moved-state/failed" 2>/dev/null) || marked="no mark"
[[ ${marked} == "failed in 0; a root cut short or reached through a link (none)" ]] || fail "the run marked '${marked}' in the folder it went into"
left=("${here}/moved-state"/*)
[[ ${#left[@]} == 2 ]] || fail "the run left ${left[*]} in the folder it went into, not its lines and its mark alone"
rm -f "${state}"
state_apart
mkdir -p "${state}"
echo "not for the lines" >"${here}/somebody-elses"
ln -s "${here}/somebody-elses" "${state}/lines"
run "${git}" "${state}" --keep "${here}/stale" 3
ended 0 "a link where the lines go"
[[ -f ${state}/lines && ! -L ${state}/lines ]] || fail "the lines are still a link"
! grep -qF "not for the lines" "${state}/lines" || fail "the lines hold what the link led to"
[[ $(<"${here}/somebody-elses") == "not for the lines" ]] || fail "the lines were written through a link"
# Nor is the line moved into a folder a link there leads to.
rm -f "${state}/lines"
ln -s "${here}/elsewhere" "${state}/lines"
run "${git}" "${state}" --keep "${here}/stale" 3
ended 0 "a link to a folder where the lines go"
[[ -f ${state}/lines && ! -L ${state}/lines ]] || fail "the lines are still a link to a folder"
written=("${here}/elsewhere"/*)
((${#written[@]} == 0)) || fail "the line was moved into the folder a link led to"
state=${here}/state

# A folder where the failure's mark goes can bear no mark, and a run
# with none to rest behind would fail at every try: it is moved aside
# with what it holds, the run says so, fails and lays its mark, and
# the next rests.
state_apart
mkdir -p "${state}/failed"
echo kept >"${state}/failed/within"
run "${git}" "${state}" --keep "${here}/stale" 3
ended 1 "a folder where the failure's mark goes"
says "git-upkeep: failed run: moved what lay at" "a folder where the failure's mark goes"
marked=$(cat "${state}/failed" 2>/dev/null) || marked="no mark"
[[ ${marked} == "failed in 0; a line or mark it couldn't keep (none)" ]] || fail "a run that met a folder at its mark's name marked '${marked}'"
aside=("${state}"/failed.aside.*)
[[ ${#aside[@]} == 1 && $(<"${aside[0]}/within") == kept ]] || fail "the folder at the mark's name wasn't moved aside whole"
run "${git}" "${state}" --keep "${here}/stale" 3
ended 75 "the run after one that met a folder at its mark's name"
state=${here}/state

# A lock on another disk than the state folder's, where the probe
# proves nothing of lsof, counts as held. The builder's shared memory
# is such a disk on Linux. A Mac has none, and its store is a volume of
# its own: so there it is APART, a folder in the store, where the Mac
# builds outside the store's volume, and its temporary folder where it
# builds inside it. Where none is another disk than this test's, the
# case fails.
mine=$(stat -c %d "${here}")
other_disk=
for disk in /dev/shm "${3:-}" /private/tmp; do
	[[ -n ${disk} && -d ${disk} && -w ${disk} ]] || continue
	its=$(stat -c %d -- "${disk}" 2>/dev/null) || continue
	[[ ${its} != "${mine}" ]] || continue
	other_disk=${disk}
	break
done
if [[ -n ${other_disk} ]]; then
	apart=$(mktemp -d "${other_disk}/git-upkeep-apart.XXXXXX")
	trap 'chmod -R u+rwx -- "${here}" 2>/dev/null || true; rm -rf -- "${here}" "${apart}" || true' EXIT
	state=${apart}/state
	root=${here}/another-disk
	cluttered "${root}/behind-a-lock"
	stale_lock "${root}/behind-a-lock"
	run "${git}" "${state}" --keep "${root}" 2
	marked=$(cat "${state}/failed" 2>/dev/null) || marked="no mark"
	run --look "${git}" "${state}" --keep "${root}" 2
	ended 1 "a look at a lock on another disk than the state folder's"
	says_not "would remove its stale maintenance lock" "a look at a lock on another disk than the state folder's"
	# A look before the job has run there, with no state folder yet,
	# holds the lock to the disk the folder would be made on.
	rm -rf "${state}"
	run --look "${git}" "${state}" --keep "${root}" 2
	ended 1 "a look, with no state folder yet, at a lock on another disk than it would lie on"
	says_not "would remove its stale maintenance lock" "a look, with no state folder yet, at a lock on another disk than it would lie on"
	[[ -e ${root}/behind-a-lock/.git/objects/maintenance.lock ]] || fail "a lock on another disk than the probe's was removed"
	says "lies on another disk than this run's probe" "a lock on another disk than the probe's"
	says "behind a standing lock: 1;" "a lock on another disk than the probe's"
	says "under six hours old or on a disk lsof isn't proven on" "a lock on another disk than the probe's"
	[[ ${marked} == "failed in 0; a file on another disk than its probe's (none)" ]] || fail "a run that held a lock on another disk marked '${marked}'"
	# A state folder not yet made is looked for through a link above
	# it, on the disk the link leads to.
	ln -s "${apart}" "${here}/led-apart"
	run --look "${git}" "${here}/led-apart/not/yet" --keep "${root}" 2
	ended 1 "a look whose state folder would lie past a link to another disk"
	says "lies on another disk than this run's probe" "a look whose state folder would lie past a link to another disk"
	# The file is named on that line by a path's plain letters alone,
	# since a fenced command can choose a clone's name.
	root=${here}/another-disk-named
	cluttered "${root}/it's \"mine\"; now"
	stale_lock "${root}/it's \"mine\"; now"
	run "${git}" "${state}" --keep "${root}" 2
	ended 1 "a lock on another disk in a repository whose name holds marks"
	says "${root}/it?s??mine???now/.git/objects/maintenance.lock lies on another disk" "a lock on another disk in a repository whose name holds marks"
	named=$(grep -F " lies on another disk" "${here}/said") || named=
	named=${named%% lies on another disk*}
	[[ -n ${named} && ${named} != *[\'\"\;]* ]] || fail "the line of a file on another disk names it as '${named}', marks and all"
	rm -rf "${apart}"
	state=${here}/state
else
	fail "no second disk to hold a state folder on, so the lock on another disk went untried"
fi

# With --look it changes nothing, writes no line, and says what it would.
root=${here}/looked
cluttered "${root}/behind-a-lock"
stale_lock "${root}/behind-a-lock"
printf 'left' >"${root}/behind-a-lock/.git/objects/pack/tmp_pack_old"
touch -d '25 hours ago' "${root}/behind-a-lock/.git/objects/pack/tmp_pack_old"
before=$(wc -l <"${state}/lines")
run --look "${git}" "${state}" --keep "${root}" 2
ended 0 "a look"
[[ -e ${root}/behind-a-lock/.git/objects/maintenance.lock ]] || fail "a look removed a stale lock"
[[ -e ${root}/behind-a-lock/.git/objects/pack/tmp_pack_old ]] || fail "a look removed a part-written pack"
holds "${root}/behind-a-lock/.git" "${untouched}" "after a look"
says "would remove its stale maintenance lock" "a look"
says "git-upkeep: only looked: repositories found: 1 " "a look"
says "part-written pack files removed: 1 of 4 bytes;" "a look"
after=$(wc -l <"${state}/lines")
[[ ${after} == "${before}" ]] || fail "a look wrote a line to the state folder"

# A stand-in for git that keeps no setting of its own and whose
# maintenance runs until it is stopped, noting each time it began and
# that it heard TERM. It says its memory pressure is past the bar once
# it has begun, and under it again five seconds after it is stopped:
# the sleep is those five seconds, in which the program must wait for
# the pressure to fall before it starts git in the next repository.
# One that began since has the turn, and its pressure isn't lowered;
# nor is any while the file slow-stays lies there.
slow_git=${here}/slow-git
cat >"${slow_git}" <<EOF
#!${BASH}
case " \$* " in
*" maintenance "*)
	trap 'echo heard >>"${here}/git-heard"; (sleep 5; [[ -e "${here}/slow-stays" || \$(<"${here}/slow-turn") != \$\$ ]] || echo "full avg10=0.00" >"${here}/slow-pressure") & exit 143' TERM
	echo \$\$ >"${here}/slow-turn"
	echo "\$*" >>"${here}/git-began"
	echo "full avg10=2.26" >"${here}/slow-pressure"
	sleep infinity &
	wait
	;;
*" rev-parse "*) echo false ;;
*) exit 1 ;;
esac
EOF
chmod +x "${slow_git}"
began() {
	wc -l <"${here}/git-began"
}

# git past its time in a repository is stopped by TERM, and the run
# fails saying so.
state_apart
root=${here}/slow
cluttered "${root}/slow"
rm -f "${here}/git-heard"
UPKEEP_EACH_AT_MOST=3 run "${slow_git}" "${state}" --keep "${root}" 2
ended 1 "git past its time"
[[ -e ${here}/git-heard ]] || fail "git past its time heard no TERM"
says "failed: 1 (${root}/slow/.git: git was stopped at 3 s)" "git past its time"
state=${here}/state

# A pause of the job runs down none of the time find, git's read of a
# config or git's clean-up is given: the program stands still for
# longer than each one's seconds, as when night-shift freezes it, and
# each, which ends once it may, was stopped for none of them.
patient_git=${here}/patient-git
cat >"${patient_git}" <<EOF
#!${BASH}
awaits() {
	echo began >>"${here}/patient-at-\$1"
	until [[ -e "${here}/patient-past-\$1" ]]; do
		sleep 0.1
	done
}
case " \$* " in
*" maintenance "*)
	awaits git
	# What a clone's names could have git say, which is marked as
	# git's, and a mark a terminal would obey, which is spelled out.
	echo "git-upkeep: repositories found: 99 in a line git said"
	printf 'a line \\033[2K a terminal would clear\\n'
	;;
*" config "*)
	awaits read
	exit 1
	;;
*" rev-parse "*) echo false ;;
*) exit 1 ;;
esac
EOF
cat >"${here}/patient-find" <<EOF
#!${BASH}
echo began >>"${here}/patient-at-look"
until [[ -e "${here}/patient-past-look" ]]; do
	sleep 0.1
done
exec "${real_find}" "\$@"
EOF
chmod +x "${patient_git}" "${here}/patient-find"
# Stops the program, once the stand-in named has begun, for so many
# seconds, and then lets the stand-in end.
stopped_at() {
	for _ in {1..600}; do
		[[ ! -e ${here}/patient-at-$1 ]] || break
		sleep 0.1
	done
	[[ -e ${here}/patient-at-$1 ]] || fail "the $1 hadn't begun a minute after the program came to it"
	kill -STOP -- "-${group}"
	# The program stands stopped two seconds longer than the time it
	# gives what it waits for here, which a clock would have run down.
	sleep "$2"
	kill -CONT -- "-${group}"
	touch "${here}/patient-past-$1"
}
state_apart
cluttered "${here}/paused/paused"
UPKEEP_LOOK_AT_MOST=3 UPKEEP_CONFIG_AT_MOST=3 UPKEEP_EACH_AT_MOST=5 UPKEEP_LOOKS_EVERY=1 UPKEEP_FIND=${here}/patient-find \
	timeout 300 "${upkeep}" "${patient_git}" "${state}" --keep "${here}/paused" 2 >"${here}/said" 2>&1 &
group=$!
stopped_at look 5
stopped_at read 5
stopped_at git 7
status=0
wait "${group}" || status=$?
ended 0 "a pause longer than the time find, a config's read and git are given"
says "failed: 0 (none);" "a pause longer than the time find, a config's read and git are given"
says "git-upkeep: git said: git-upkeep: repositories found: 99 in a line git said" "a line git said that reads as the job's"
! grep -q '^git-upkeep: repositories found: 99' "${here}/said" || fail "a line git said was said as the job's own"
says "git-upkeep: git said: a line ?[2K a terminal would clear" "a line git said that holds a terminal's mark"
# What git said comes before the run's own line, which ends it.
last=$(tail -n 1 "${here}/said")
[[ ${last} == "git-upkeep: repositories found: "* ]] || fail "the run's own line isn't its last, after what git said"
state=${here}/state

# git is stopped in a repository once the program's own memory pressure
# passes 1.00, the repository is named, the next is tried once the
# pressure has fallen, and the run doesn't fail.
cluttered "${root}/slower"
rm -f "${here}/git-heard" "${here}/git-began"
echo "full avg10=0.00" >"${here}/slow-pressure"
# One remembered that is a folder no longer is dropped at the next
# write.
echo "${here}/gone/.git" >"${state}/small-steps"
UPKEEP_LOOKS_EVERY=1 UPKEEP_PRESSURE=${here}/slow-pressure run "${slow_git}" "${state}" --keep "${root}" 2
ended 0 "git under memory pressure"
count=$(began)
[[ ${count} == 2 ]] || fail "git began ${count} times in two repositories under memory pressure, not 2"
says "stopped under memory pressure: 2 (${root}/slower/.git; ${root}/slow/.git);" "git under memory pressure"
says "since git was stopped once this job's memory pressure passed 1.00" "git under memory pressure"
says "failed: 0 (none);" "git under memory pressure"
says "on the small step: 0 (none);" "git under memory pressure for the first time"
says "${root}/slow/.git: waited " "the repository after one stopped under memory pressure"
remembered=$(LC_ALL=C sort "${state}/small-steps")
[[ ${remembered} == "${root}/slow/.git"$'\n'"${root}/slower/.git" ]] ||
	fail "the repositories remembered are ${remembered//$'\n'/ and }, not the two git was stopped in"
! grep -qF -- "--task=" "${here}/git-began" || fail "git was given a task of its clean-up before it was ever stopped"
# git is run from the root folder and named its repository, each time.
! grep -qv '^-C / --git-dir=' "${here}/git-began" || fail "git was run other than from / with its repository named: $(grep -v '^-C / --git-dir=' "${here}/git-began" || true)"

# A repository git was so stopped in is remembered, and from the next
# run on gets git's incremental repack, never its gc, and is named.
rm -f "${here}/git-heard" "${here}/git-began"
UPKEEP_LOOKS_EVERY=1 UPKEEP_PRESSURE=${here}/slow-pressure run "${slow_git}" "${state}" --keep "${root}" 2
ended 0 "git on the small step"
count=$(grep -cF -- "maintenance run --auto --task=loose-objects --task=incremental-repack" "${here}/git-began" || true)
[[ ${count} == 2 ]] || fail "git was given its incremental repack ${count} times in two repositories it had been stopped in, not 2"
says "on the small step: 2 (${root}/slower/.git; ${root}/slow/.git);" "git on the small step"

# Where the pressure hasn't fallen after the reads a repository waits
# for it, git isn't started there at all, and the repository isn't
# remembered for a stop that was never its own.
state_apart
rm -f "${here}/git-began"
echo "full avg10=2.26" >"${here}/high-pressure"
UPKEEP_LOOKS_EVERY=1 UPKEEP_SETTLES_IN=2 UPKEEP_PRESSURE=${here}/high-pressure run "${slow_git}" "${state}" --keep "${root}" 2
ended 0 "memory pressure that doesn't fall"
[[ ! -e ${here}/git-began ]] || fail "git was started under memory pressure that hadn't fallen"
[[ ! -e ${state}/small-steps ]] || fail "a repository git was never started in was put on the small step"
says "not started under it: 2;" "memory pressure that doesn't fall"
says "since this job's memory pressure hadn't fallen after 2 reads" "memory pressure that doesn't fall"
# Nor is the next repository blamed for the last one's stop: git is
# stopped in the first, the pressure stays up, and the second is
# neither started nor remembered. What is remembered is kept as a
# file's name, though a link to a folder lay there.
state_apart
mkdir -p "${state}"
ln -s "${here}/elsewhere" "${state}/small-steps"
rm -f "${here}/git-began"
echo "full avg10=0.00" >"${here}/slow-pressure"
: >"${here}/slow-stays"
UPKEEP_LOOKS_EVERY=1 UPKEEP_SETTLES_IN=2 UPKEEP_PRESSURE=${here}/slow-pressure run "${slow_git}" "${state}" --keep "${root}" 2
rm -f "${here}/slow-stays"
ended 0 "memory pressure one repository leaves for the next"
written=("${here}/elsewhere"/*)
[[ -f ${state}/small-steps && ! -L ${state}/small-steps && ${#written[@]} == 0 ]] || fail "what is remembered was written through a link to a folder"
count=$(began)
[[ ${count} == 1 ]] || fail "git began ${count} times where the first repository's pressure hadn't fallen, not once"
says "stopped under memory pressure: 1 (${root}/slower/.git);" "memory pressure one repository leaves for the next"
says "not started under it: 1;" "memory pressure one repository leaves for the next"
[[ $(<"${state}/small-steps") == "${root}/slower/.git" ]] || fail "a repository git was never started in was remembered for the last one's stop"
state=${here}/state

# A TERM to the program is passed on to git at once, no git is started
# in the next repository, the line is still written, and the program
# ends by that TERM.
rm -f "${here}/git-heard" "${here}/git-began"
# An old failure's mark, which rests nothing now and which a stopped
# run is to leave where it lies.
touch -d '21 hours ago' "${state}/failed"
UPKEEP_EACH_AT_MOST=300 "${upkeep}" "${slow_git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 &
program=$!
for _ in {1..600}; do
	[[ ! -e ${here}/git-began ]] || break
	sleep 0.1
done
[[ -e ${here}/git-began ]] || fail "git hadn't begun a minute after the program started"
kill -TERM "${program}"
stopped_at=${SECONDS}
status=0
wait "${program}" || status=$?
ended 143 "a TERM to the program"
((SECONDS - stopped_at < 60)) || fail "the program took $((SECONDS - stopped_at)) s to end on a TERM, so git's own limit ended it"
[[ -e ${here}/git-heard ]] || fail "a TERM to the program didn't reach git"
count=$(began)
[[ ${count} == 1 ]] || fail "git began ${count} times around a TERM, not once"
says "stopped by TERM after 1 of them;" "a TERM to the program"
says "failed: 0 (none);" "a TERM to the program"
[[ -e ${state}/failed ]] || fail "a run stopped from outside lifted a failure's mark, as only one that went well may"
rm -f "${state}/failed"
# No stand-in runs after this one, and the one just stopped is to
# write nothing into a folder this test is done with.
echo over >"${here}/slow-turn"

# A repository whose config git doesn't read in its time is left
# untouched, since what it says of git's clean-up went unseen, though
# git had written half an entry when it was stopped.
cat >"${here}/git-slow-to-read" <<EOF
#!${BASH}
case " \$* " in
*" config "*)
	printf 'core.bare\nfal'
	exec sleep infinity
	;;
*) exec "${git}" "\$@" ;;
esac
EOF
chmod +x "${here}/git-slow-to-read"
root=${here}/unread
cluttered "${root}/slow-to-read"
stale_lock "${root}/slow-to-read"
UPKEEP_CONFIG_AT_MOST=1 run "${here}/git-slow-to-read" "${state}" --keep "${root}" 2
ended 0 "a config git doesn't read in its time"
says "${root}/slow-to-read/.git with 0 packs, since git didn't read its config in 1 s" "a config git doesn't read in its time"
[[ -e ${root}/slow-to-read/.git/objects/maintenance.lock ]] || fail "a lock was removed in a repository whose config went unread"
holds "${root}/slow-to-read/.git" "${untouched}" "a repository whose config went unread"

# A stop of the whole unit, as systemd's is, ends lsof under the program
# while it asks about a lock: the lock stays, the line is still written
# and nothing is blamed on lsof. timeout makes one process group of the
# program and all it starts, and the TERM is sent to that group.
state_apart
root=${here}/stopped-asking
cluttered "${root}/behind-a-lock"
stale_lock "${root}/behind-a-lock"
cat >"${here}/slow-lsof" <<EOF
#!${BASH}
echo began >"${here}/lsof-began"
sleep infinity
EOF
chmod +x "${here}/slow-lsof"
UPKEEP_LSOF=${here}/slow-lsof timeout 300 "${upkeep}" "${git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 &
group=$!
for _ in {1..600}; do
	[[ ! -e ${here}/lsof-began ]] || break
	sleep 0.1
done
[[ -e ${here}/lsof-began ]] || fail "lsof hadn't been asked a minute after the program started"
kill -TERM -- "-${group}"
status=0
wait "${group}" || status=$?
ended 143 "a TERM to the program and all it runs"
[[ -e ${root}/behind-a-lock/.git/objects/maintenance.lock ]] || fail "a lock was removed on the word of an lsof a stop had ended"
says "stopped by TERM after 1 of them;" "a TERM to the program and all it runs"
says_not "lsof can't name" "a TERM to the program and all it runs"
grep -qF "stopped by TERM" "${state}/lines" || fail "a run stopped while it asked lsof kept no line"
# The same stop ends find as it looks for a link: find isn't started
# again, as one that failed of its own is, and nothing is blamed on it.
cat >"${here}/waiting-find" <<EOF
#!${BASH}
# It says it heard a second after it did, so a program that didn't
# wait for find's own end is done before it has.
trap 'sleep 1; echo heard >"${here}/find-heard"; exit 143' TERM
echo began >>"${here}/find-began"
sleep infinity &
wait
EOF
chmod +x "${here}/waiting-find"
UPKEEP_FIND=${here}/waiting-find timeout 300 "${upkeep}" "${git}" "${state}" --keep "${root}" 2 >"${here}/said" 2>&1 &
group=$!
for _ in {1..600}; do
	[[ ! -e ${here}/find-began ]] || break
	sleep 0.1
done
[[ -e ${here}/find-began ]] || fail "find hadn't been started a minute after the program was"
kill -TERM -- "-${group}"
stopped_at=${SECONDS}
status=0
wait "${group}" || status=$?
ended 143 "a TERM to the program as find looks for a link"
((SECONDS - stopped_at < 60)) || fail "the program took $((SECONDS - stopped_at)) s to end on a TERM, so find's own minute ended it"
# The program waits for find's end, so find has said it heard by now;
# a find the stop missed says so only as its minute ends.
[[ -e ${here}/find-heard ]] || fail "a TERM to the program didn't reach the find it waited for"
count=$(wc -l <"${here}/find-began")
[[ ${count} == 1 ]] || fail "find was started ${count} times around a TERM, not once"
says "failed: 0 (none);" "a TERM to the program as find looks for a link"
state=${here}/state

# A wrong call is refused before anything is read, and a git that isn't
# there is said.
run "${git}"
ended 64 "no state folder and no root"
run "${git}" "${state}"
ended 64 "no root"
run "${git}" "${state}" --keep relative 2
ended 64 "a root that is no whole path"
run "${git}" state --keep "${here}" 2
ended 64 "a state folder that is no whole path"
run git "${state}" --keep "${here}" 2
ended 64 "a git that is no whole path"
run "${git}" "${state}" --keep "${here}" deep
ended 64 "a depth that is no count"
run "${git}" "${state}" --drop "${here}" 2
ended 64 "a word that is neither --keep nor --name"
UPKEEP_SETTLES_IN=soon run "${git}" "${state}" --keep "${here}" 2
ended 64 "a setting that is no count"
says "UPKEEP_SETTLES_IN is a whole number, not 'soon'" "a setting that is no count"
run "${here}/no-git" "${state}" --keep "${here}" 2
ended 66 "a git that isn't there"
run --unless
ended 64 "an --unless with no program"
run --unless free "${git}" "${state}" --keep "${here}" 2
ended 64 "a bar that is no whole path"
run --unless "${here}/no-bar" "${git}" "${state}" --keep "${here}" 2
ended 66 "a bar that isn't there"
run --help
ended 0 "--help"
says "Usage: git-upkeep [--look] [--unless PROGRAM]..." "--help"
