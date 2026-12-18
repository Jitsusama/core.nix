# shellcheck shell=bash # writeShellApplication gives it bash.
# git's own clean-up for every repository under the roots it is given,
# one at a time, with a line a run saying what it found and did.
#
# Long because a look at a machine, before the job is installed there,
# carries it as this one file and runs it with --look, and because its
# listing, its removing and its runs of git share one stop and one line.
#
# Nothing kept them. git starts its clean-up by itself after a commit or
# a fetch, as `git maintenance run --auto --detach`, which takes the lock
# objects/maintenance.lock. A run killed outright leaves that lock, an
# empty file, and git never clears it: every later run finds it, does
# nothing, says nothing and ends 0. On 16 December 2026 six repositories
# on one laptop each held one, dated the day their clutter began, and
# one had grown to 1,101 packs and 463,910 loose objects
# behind a lock of 9 November.
#
# So this removes a lock that is empty, over six hours old and that no
# process holds open, saying whose it was and its day, then runs `git
# maintenance run --auto` itself, in the foreground, so git alone
# decides whether a repository needs anything. On git 2.56, which
# core's pin gives it, that is git's geometric strategy: it folds
# nothing while under about 6,700 objects lie loose and no two packs
# would fold into one, and otherwise packs the loose objects and folds
# the small packs, leaving a pack be while it outweighs those it would
# be folded with. Once none does it folds every pack into one, and
# that whole fold drops what nothing reaches once it is two weeks old,
# by the day of the pack that held it, and nothing sooner. It never
# runs git's prune, so a loose object nothing reaches stays however
# old. On git 2.51 the same command is git's gc, past 6,700 loose
# objects or 50 packs, which drops the same and prunes the old loose
# ones too; those two figures are the bars this job names a
# repository past, on either git. A part-written pack, or its index
# or reverse index (objects/pack/tmp_pack_*, tmp_idx_* and tmp_rev_*),
# over a day old that no process holds open goes too, since a stopped
# fetch or repack leaves them and git drops them only when its prune
# next runs, which only its gc starts.
#
# The repositories are found by listing the roots it is given, each to
# its own depth and never past 5,000 folders, stopping at a repository
# and at a worktree, so it never walks a checkout; the disk's owner
# asked that it never walk a home whole. A root given to --name holds
# somebody's scratch, theirs to drop: its repositories are counted with
# their bytes and nothing in them is touched.
#
# Five kinds of repository under a kept root are left as they are, with
# nothing in them removed: one whose own config sets gc.auto to 0 or
# maintenance.auto to false, since whoever wrote that keeps it, as dev
# does its clones; one that borrows another store's objects, since its
# gc maps the store it borrows, 5 GB of one against this job's 2G on 16
# December; one whose config names a command git's gc
# would run; one whose config git doesn't read in ten seconds; and one
# with a link at its .git or anywhere among its objects, refs or logs,
# or that names a common folder, since what git would clean is
# another's.
#
# A store over 1 GiB, half the 2G the unit may hold before it is
# slowed, is given that fold's task alone, which git 2.51 lacks: it
# packs the loose objects and folds the small packs into one, leaving
# the large pack be only while it outweighs them. Once it doesn't, the
# task folds every pack into one, a rewrite of the whole store that
# drops as said above. On git 2.56 a plain run folds the same way, so
# naming the task there only leaves git's other tasks out. While git runs,
# this reads its own cgroup's memory pressure and, once «full avg10»
# passes 1.00, stops git in that repository, names it and gives it
# git's incremental repack from the next run on: the machine's figure
# counts this job's, and others on the machine read that one and give
# way. A repack writes the new pack before it deletes the old, so none
# starts with under 10 GiB free, or less than twice the objects of a
# repository past git's bars.
#
# A shallow repository, one whose history a shallow file cuts, gets
# neither: git only packs its loose objects and folds its small packs
# by the index over them (its loose-objects and incremental-repack
# tasks), which take no object away. What lies past the cut is hidden
# from every walk git makes, so its clean-up takes it for reached by
# nothing and drops it at two weeks, counted from the day of the pack
# that held it. Measured on 18 December 2026 with git 2.56.0: a clone
# of 40 commits cut to 5 by `git fetch --depth 5` hid 105 objects, and
# with their pack 15 days old and 52 small packs beside it `git
# maintenance run --auto` left 0 of the 105, as its gc did and its
# geometric fold named alone; the two tasks given here left 105 of 105
# in each of eight cases. A clone cut by mistake, as one was that day,
# would so lose what the cut hid for good on its machine, to be had
# again only from its remote, and one cut on purpose loses nothing by
# the gentler fold. git is asked whether a repository is shallow in
# the time it gets to read a config, and one it doesn't say «false»
# of, or that holds a file named shallow git couldn't read, counts as
# shallow.
#
# git runs with its hooks off, hearing no GIT_ variable of the caller's
# but those naming the account's config files, reaching for no remote,
# on two threads with 256 MiB of delta window each, and is stopped by
# TERM at twenty minutes a repository. It still reads the repository's
# own config, so whoever names the roots keeps one whole only where
# nothing less trusted than the account can make a folder under it,
# and names a repository by itself, at a depth of 0, anywhere else
# (home.nix says how a machine tells which are which). A root that is a link, or
# reached through one, isn't read and fails the run: a fence keeps the
# folder at a name, not what a link there leads to.
#
# A run that failed of its own leaves a mark in STATE, and for twenty
# hours after it a run does nothing and ends 75, so what fails every
# time fails one unit a night and not one at every try. A run stopped
# from outside leaves none. A folder at the mark's name, which no
# mark can be laid over, is moved aside for one, and that run fails.
# A run that failed opens its line with «failed run:», so a machine
# with no unit to read as failed says it where its nights are read.
#
# A machine with something git mustn't start beside, as a call or a
# build, names a program for each with --unless, which is asked just
# before git starts in a repository and lets it only by ending 1, as
# a-call-is-on does where no call is on. One that ends otherwise, or
# not in a minute, bars that repository and the rest of the run, which
# says so in its line and ends 75 for a later try, laying no mark and
# lifting none, as a run stopped from outside does.
#
# Usage: git-upkeep [--look] [--unless PROGRAM]... GIT STATE
#                   (--keep|--name) ROOT DEPTH...
# Exits 0 once every repository was kept, needed nothing or was left
# and named, 1 when git failed in one or find couldn't look through
# it, a root was cut short or reached through a link, a lock or pack
# couldn't be removed or lies on another disk than STATE, STATE can't
# be written or lsof can't say what is held, 64 when called wrongly, 66
# when GIT or a PROGRAM isn't a program and 75 while it rests after a
# failure or once a PROGRAM barred it;
# --help says so, as the command convention asks, before it reads
# anything. GIT, STATE and each PROGRAM are whole paths, since a run
# goes into STATE.
# Only its test sets the UPKEEP_ variables, each said where it is read.
# may-start.sh says what a night's run waits for first.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep keeps the git repositories under the roots named.

Usage: git-upkeep [--look] [--unless PROGRAM]...
                  GIT STATE
                  (--keep|--name) ROOT DEPTH...

Under each ROOT, to DEPTH folders down, it finds every
repository. In one under --keep it removes a stale
maintenance lock and part-written packs a day old, then
runs GIT's own clean-up, `git maintenance run --auto`,
unless the repository's own config turns that off or it
borrows another's objects. In a shallow one git only
packs, dropping nothing. One under --name is counted
with its bytes and left alone. It ends on one line of
what it found and did, kept in STATE, which opens with
"failed run:" where it failed. With --look it changes
nothing and says what it would do. Each PROGRAM is asked
before git starts in a repository, and lets it only by
ending 1: otherwise that repository and the rest wait
for a later run. GIT, STATE and each PROGRAM are whole
paths.

Exits:
  0   every repository was kept, needed nothing or was
      left and named
  1   git or find failed in one, a root passed 5,000
      folders, a lock or pack lies on another disk
      than STATE, or lsof couldn't say what is held
  64  it was called wrongly
  66  GIT or a PROGRAM isn't a program
  75  the last run failed under twenty hours ago, or
      a PROGRAM barred git from starting
HELP
	exit 0
fi

wrongly() {
	echo "git-upkeep: $*; git-upkeep --help says more" >&2
	exit 64
}

look=
if (($# >= 1)) && [[ $1 == --look ]]; then
	look=yes
	shift
fi
# The programs asked before git starts in a repository.
unless=()
while (($# >= 1)) && [[ $1 == --unless ]]; do
	(($# >= 2)) || wrongly "--unless takes a PROGRAM"
	[[ $2 == /* ]] || wrongly "a PROGRAM is a whole path, not ${2@Q}"
	unless+=("$2")
	shift 2
done
(($# >= 2)) || wrongly "give it GIT, STATE and the roots"
git=$1
state=$2
shift 2
# A name that ends in a slash is read through a link there, which the
# look for one would then miss.
while [[ ${state} == ?*/ ]]; do
	state=${state%/}
done
# A run goes into STATE, so neither is named from where it started.
[[ ${git} == /* ]] || wrongly "GIT is a whole path, not ${git@Q}"
[[ ${state} == /* ]] || wrongly "STATE is a whole path, not ${state@Q}"
# Each root with its depth and whether its repositories are kept.
roots=()
depths=()
kinds=()
while (($# > 0)); do
	[[ $1 == --keep || $1 == --name ]] || wrongly "a root is given as --keep or --name ROOT DEPTH, not ${1@Q}"
	(($# >= 3)) || wrongly "$1 takes a ROOT and a DEPTH"
	[[ $2 == /* ]] || wrongly "a root is a whole path, not ${2@Q}"
	[[ $3 =~ ^[0-9]+$ ]] || wrongly "a depth is a count of folders, not ${3@Q}"
	kinds+=("${1#--}")
	roots+=("${2%/}")
	depths+=("$((10#$3))")
	shift 3
done
((${#roots[@]} > 0)) || wrongly "give it a root to look under"
whole='^[0-9]+$'
# The bytes free a repack waits for, the seconds git gets in one
# repository, the bytes of objects past which a store is given git's
# geometric fold alone, the
# seconds between two reads of the memory pressure, and the lsof and
# the find asked.
free_at_least=${UPKEEP_FREE_AT_LEAST:-$((10 * 1024 * 1024 * 1024))}
each_at_most=${UPKEEP_EACH_AT_MOST:-1200}
whole_at_most=${UPKEEP_WHOLE_AT_MOST:-$((1024 * 1024 * 1024))}
looks_every=${UPKEEP_LOOKS_EVERY:-5}
lsof=${UPKEEP_LSOF:-lsof}
find=${UPKEEP_FIND:-find}
# The seconds git gets to read one config, find to look through one
# repository for a link, lsof to say who holds a file and a program
# given to --unless to answer, and how many reads of the memory
# pressure a repository waits for it to fall.
config_at_most=${UPKEEP_CONFIG_AT_MOST:-10}
look_at_most=${UPKEEP_LOOK_AT_MOST:-60}
lsof_at_most=${UPKEEP_LSOF_AT_MOST:-60}
bar_at_most=${UPKEEP_BAR_AT_MOST:-60}
settles_in=${UPKEEP_SETTLES_IN:-24}
for setting in free_at_least each_at_most whole_at_most looks_every config_at_most look_at_most lsof_at_most bar_at_most settles_in; do
	[[ ${!setting} =~ ${whole} ]] || wrongly "UPKEEP_${setting^^} is a whole number, not ${!setting@Q}"
done
if [[ ! -x ${git} ]]; then
	echo "git-upkeep: ${git} isn't a program, so nothing was kept" >&2
	exit 66
fi
for bar in "${unless[@]}"; do
	[[ ! -x ${bar} ]] || continue
	echo "git-upkeep: ${bar} isn't a program, so nothing was kept" >&2
	exit 66
done

# A lock git's maintenance may still hold is younger than this, since no
# run of it lasts six hours; a part-written pack a fetch may still be
# writing is younger than a day.
lock_stale_after=$((6 * 60 * 60))
pack_stale_after=$((24 * 60 * 60))
# How long after a failure of its own a run does nothing.
rests_after_failing=$((20 * 60 * 60))
# The bars a repository is named past: git 2.51's own, where its gc
# repacks. git 2.56 folds past as many loose objects, and wherever two
# packs would fold into one.
loose_bar=6700
packs_bar=50
# The memory pressure, in hundredths of a percent of ten seconds, past
# which git is stopped in a repository.
pressure_bar=100
# The most folders one root may hold before its listing stops.
folders_at_most=5000
# Folders that hold no repository of Joel's: builds, stores and caches
# of packages, and what was thrown away, which would each cost a root
# thousands of its folders.
declare -A passed_by=(
	[node_modules]=1 [target]=1 [.direnv]=1 [result]=1 [__pycache__]=1
	[.venv]=1 [.Trash]=1 [Trash]=1 [.npm]=1 [.cargo]=1 [.rustup]=1
)

shopt -s nullglob dotglob

say() {
	echo "git-upkeep: $*"
}
# Where the journal takes what this says, a failed run's line and a
# resting try's are said as warnings: the unit reads well again after
# the next try's 75, so a health check that follows the journal hears
# of a failed night by these alone: night-shift says a try that ended
# 75 as a wait. JOURNAL_STREAM names the stream by its device and
# inode, and a shell a unit started carries it on to a terminal, so it
# counts only where this output is that stream. The output is asked
# about by a second number for it, since the first is the asking's own
# inside it, and as stat's input, since by its name under /dev/fd a
# Mac answers with another disk's number.
warns=
if [[ -n ${JOURNAL_STREAM:-} ]]; then
	exec {out_fd}>&1
	out=$(stat -c '%d:%i' - <&"${out_fd}" 2>/dev/null) || out=
	exec {out_fd}>&-
	[[ ${out} != "${JOURNAL_STREAM}" ]] || warns='<4>'
fi
warn() {
	echo "${warns}git-upkeep: $*"
}

# git hears nothing the caller's environment says of a repository, its
# objects or its settings, only which config files the account reads;
# it reaches for no remote and asks nobody anything.
for name in "${!GIT_@}"; do
	[[ ${name} == GIT_CONFIG_GLOBAL || ${name} == GIT_CONFIG_SYSTEM || ${name} == GIT_CONFIG_NOSYSTEM ]] || unset "${name}"
done
export GIT_NO_LAZY_FETCH=1 GIT_TERMINAL_PROMPT=0 GIT_ALLOW_PROTOCOL=none

# The file this program's own cgroup says its memory pressure in, or
# the one UPKEEP_PRESSURE names; nothing where there is none to read.
pressure=${UPKEEP_PRESSURE:-}
if [[ -z ${pressure} && -r /proc/self/cgroup ]]; then
	while IFS=: read -r _ controllers path; do
		[[ -z ${controllers} && -r /sys/fs/cgroup${path}/memory.pressure ]] || continue
		pressure=/sys/fs/cgroup${path}/memory.pressure
	done </proc/self/cgroup
fi

# STATE as this run holds it. A run makes the folder and goes into it,
# so each file of its own is reached from the folder it entered and
# never again by STATE's name, where an agent's fenced command could
# lay a link while the run goes on. A STATE that is a link, or that
# can't be written, keeps nothing and fails the run before it removes
# anything; a look, which makes nothing and reads by the name, refuses
# the link as the run it stands in for would.
folder=${state}
if [[ -z ${look} ]]; then
	if [[ -L ${state} ]] || ! mkdir -p -- "${state}" 2>/dev/null || [[ ! -w ${state} ]] ||
		! cd -P -- "${state}" 2>/dev/null || [[ -L ${state} || ! . -ef ${state} ]]; then
		warn "failed run: ${state@Q} is a link or can't be written, so nothing was kept"
		exit 1
	fi
	folder=.
elif [[ -L ${state} ]]; then
	say "${state@Q} is a link, where a run would keep nothing, so nothing was looked at"
	exit 1
fi

# A run rests for twenty hours after one that failed of its own.
if [[ -z ${look} && -f ${folder}/failed && ! -L ${folder}/failed ]]; then
	failed_at=$(stat -c %Y -- "${folder}/failed" 2>/dev/null) || failed_at=0
	now=$(date +%s)
	# A mark dated ahead of the clock rests nothing.
	if ((now >= failed_at && now - failed_at < rests_after_failing)); then
		warn "the last run failed $(((now - failed_at) / 60)) minutes ago and said what failed in its line, which the journal holds where its unit ran it, so this one rests; it runs again twenty hours after it, or once ${state}/failed is removed"
		exit 75
	fi
fi

# STATE lies where an agent's fenced command can write, so no file in
# it is written or read by a name alone. A new one is made by this
# shell under a name nothing bears yet, link or file, and written where
# it was opened, whatever is laid at the name afterwards: new names it
# and new_fd is where it is written. bash's noclobber refuses a name
# that bears a file or a link to none, and opens through a link to a
# pipe or a device, so nothing may lie at the name when it is opened
# and what was opened must be a plain file. A pipe laid at the name
# between that look and the open would hold the run until its unit's
# time ends it.
new='' new_fd=''
opens_new() {
	set -o noclobber
	for _ in 1 2 3; do
		new=${folder}/$1.$$.${RANDOM}
		[[ ! -e ${new} && ! -L ${new} ]] || continue
		{ command exec {new_fd}>"${new}"; } 2>/dev/null || continue
		if [[ -f /dev/fd/${new_fd} ]]; then
			set +o noclobber
			return 0
		fi
		exec {new_fd}>&-
	done
	set +o noclobber
	new='' new_fd=''
	return 1
}
# One there already is read only where it is a file and no link, and
# is still what its name bears once it is open: old_fd is where. The
# open file is asked for its disk and number itself, as stat's input,
# and not by its name under /dev/fd, where a Mac answers with the
# file's number and another disk's, so no file there read as its own.
old_fd=''
opens_old() {
	local named opened
	old_fd=''
	[[ -f $1 && ! -L $1 ]] || return 1
	if ! { command exec {old_fd}<"$1"; } 2>/dev/null; then
		old_fd=''
		return 1
	fi
	opened=$(stat -c '%d:%i' - <&"${old_fd}" 2>/dev/null) || opened=
	named=$(stat -c '%d:%i' -- "$1" 2>/dev/null) || named=
	if [[ -L $1 || -z ${opened} || ${named} != "${opened}" ]]; then
		exec {old_fd}<&-
		old_fd=''
		return 1
	fi
}

# What the listing found, and what each step did, for the last line.
kept=() named=() cut=() absent=() through_links=() named_said=()
repacked=() over=() failed=() untouched=() pressed=() locks_said=()
small_steps=() linked_said=()
declare -A seen=()
folders=0 worktrees=0 linked=0 left=0 behind_a_lock=0 without_room=0 held_back=0
quiet=0 packs_gone=0 packs_gone_bytes=0 problems=0 shallow=0

# The repositories git was once stopped in under memory pressure, a
# path a line in STATE/small-steps. Each gets git's incremental repack
# from then on, which never rewrites the largest pack, so none is tried
# whole twice or left unfolded for good. No more than
# 5,000 lines are read, each to the 4,096 bytes a path may run to and
# all within the bytes that many would hold, since bash counts no NUL
# byte it reads; and one that is a folder no longer is dropped when
# the file is next written.
declare -A small_step=()
if opens_old "${folder}/small-steps"; then
	stepped_read=0
	while ((stepped_read < 5000)) && IFS= read -r -n 4096 stepped; do
		stepped_read=$((stepped_read + 1))
		[[ -z ${stepped} ]] || small_step[${stepped}]=1
	done < <(head -c "$((5000 * 4097))" <&"${old_fd}" | tr -d '\0' || true)
	exec {old_fd}<&-
fi

# What a folder is, in shape: a repository, with found naming its git
# folder, a worktree, one linked elsewhere, or a plain folder.
shape='' found=''
shape_of() {
	local path=$1 inside
	shape=folder
	found=
	if [[ -f ${path}/.git ]]; then
		shape=worktree
	elif [[ -e ${path}/HEAD && -d ${path}/objects && -d ${path}/refs ]]; then
		found=${path}
	elif [[ -e ${path}/.git/HEAD && -d ${path}/.git/objects && -d ${path}/.git/refs ]]; then
		found=${path}/.git
	fi
	[[ -n ${found} ]] || return 0
	shape=repository
	# A link at the folder, at its objects or refs or one name under
	# either, or a common folder named, leads git's clean-up elsewhere.
	for inside in "${found}" "${found}"/objects "${found}"/refs "${found}"/objects/* "${found}"/refs/*; do
		[[ ! -L ${inside} ]] || shape=linked
	done
	[[ ! -e ${found}/commondir ]] || shape=linked
}

# Lists one root to its depth and notes each repository under the kind
# it was asked for, saying how many folders the root cost.
list_root() {
	local root=$1 depth=$2 kind=$3
	local -a paths=("${root}") levels=(0)
	local path level entry real looked=0 repositories=0
	if [[ ! -d ${root} ]]; then
		absent+=("${root}")
		return 0
	fi
	real=$(realpath -- "${root}" 2>/dev/null) || real=
	if [[ ${real} != "${root}" ]]; then
		through_links+=("${root}")
		return 0
	fi
	while ((${#paths[@]} > 0)); do
		path=${paths[-1]}
		level=${levels[-1]}
		unset 'paths[-1]' 'levels[-1]'
		if ((looked >= folders_at_most)); then
			cut+=("${root} at ${folders_at_most} folders with $((${#paths[@]} + 1)) unread")
			break
		fi
		looked=$((looked + 1))
		shape_of "${path}"
		case ${shape} in
		worktree)
			worktrees=$((worktrees + 1))
			continue
			;;
		linked)
			linked=$((linked + 1))
			[[ ${kind} != keep ]] || linked_said+=("${path//[[:cntrl:]]/?}")
			continue
			;;
		repository)
			if [[ -z ${seen[${found}]:-} ]]; then
				seen[${found}]=1
				repositories=$((repositories + 1))
				if [[ ${kind} == keep ]]; then
					kept+=("${found}")
				else
					named+=("${found}")
				fi
			fi
			continue
			;;
		*) ;;
		esac
		((level < depth)) || continue
		for entry in "${path}"/*/; do
			entry=${entry%/}
			[[ ! -L ${entry} && -z ${passed_by[${entry##*/}]:-} ]] || continue
			paths+=("${entry}")
			levels+=("$((level + 1))")
		done
	done
	folders=$((folders + looked))
	if [[ ${kind} == name ]] && ((repositories > 0)); then
		named_said+=("${repositories} under ${root}")
	fi
	say "${root}: ${repositories} repositories to ${kind} in ${looked} folders, ${depth} down"
}

# Whether a file was last written more than so many seconds ago. One it
# can't read the time of is no older than anything.
older_than() {
	local written now
	written=$(stat -c %Y -- "$1" 2>/dev/null) || return 1
	now=$(date +%s) || return 1
	((now - written > $2))
}

# Whether any process holds a file open, as lsof says. Each time, lsof
# is asked in the same breath about a file this program holds open
# itself, the probe, and where its answer doesn't hold that one, it is
# blind: the file counts as held, nothing is removed on its word and the
# run fails. So it is where lsof doesn't end in a minute of this
# program's own waits (in_its_time says how they are counted), since
# one that hangs would otherwise hold each try until night-shift
# stopped it, a night that failed and never said so. timeout is there
# to kill an lsof that TERM doesn't end, and leaves it in this
# program's own group, where a stop of the job reaches it at once:
# the program's trap waits for lsof's answer, so nothing else would
# pass the stop on. Files are told by their inode numbers, as lsof
# itself matches them, so a holder that reached the file by another
# path is seen too. The probe proves lsof only on the disk it lies on, so a
# file on another counts as held, which is said and fails the run,
# since what the job is for then never happens there. A run that only
# looks holds no probe, since it writes nothing: it holds a file to
# the disk STATE lies on, where a run's probe would, and takes lsof's
# word as it comes.
probe='' probe_inode='' probe_device='' lsof_blind='' off_disk=0
# What isn't one of a path's plain letters. A name a fenced command
# can choose is said with each such letter as a question mark, since
# the line is read as this job's word: the name can still be one
# chosen to be read, but no space, quote or mark of a command comes
# through.
not_plain='[^A-Za-z0-9/._+@-]'
held_open() {
	local file=$1 answer inode device status=0
	device=$(stat -c %d -- "${file}" 2>/dev/null) || return 0
	if [[ -n ${probe_device} && ${device} != "${probe_device}" ]]; then
		((off_disk > 0)) || problems=$((problems + 1))
		off_disk=$((off_disk + 1))
		say "${file//${not_plain}/?} lies on another disk than this run's probe, where lsof is unproven, so it counts as held"
		return 0
	fi
	[[ -z ${lsof_blind} ]] || return 0
	if [[ -n ${look} ]]; then
		answer=$(in_its_time "${lsof_at_most}" timeout --foreground --kill-after=5 1d "${lsof}" -t -- "${file}" 2>/dev/null) || status=$?
		if ((status == 124)); then
			lsof_blind=yes
			problems=$((problems + 1))
			say "lsof didn't end in ${lsof_at_most} s, so every lock and part-written pack counts as held"
			return 0
		fi
		[[ -n ${answer} ]]
		return
	fi
	inode=$(stat -c %i -- "${file}" 2>/dev/null) || return 0
	answer=
	[[ -z ${probe_inode} ]] ||
		answer=$(in_its_time "${lsof_at_most}" timeout --foreground --kill-after=5 1d "${lsof}" -F pi -- "${file}" "${probe}" 2>/dev/null) || status=$?
	# A stop ends lsof too, and what it then says proves nothing.
	[[ -z ${stopping} ]] || return 0
	if ((status == 124)); then
		lsof_blind=yes
		problems=$((problems + 1))
		say "lsof didn't end in ${lsof_at_most} s, so no lock or part-written pack is removed"
		return 0
	fi
	if [[ $'\n'${answer}$'\n' != *$'\n'"i${probe_inode:-none}"$'\n'* ]]; then
		lsof_blind=yes
		problems=$((problems + 1))
		say "lsof can't name a file this program holds open, so no lock or part-written pack is removed"
		return 0
	fi
	[[ $'\n'${answer}$'\n' == *$'\n'"i${inode}"$'\n'* ]]
}

# Removes the lock a killed maintenance run left, and the packs, with
# their indexes and reverse indexes, a stopped fetch or repack left
# part-written, each by its name in the pack folder alone. lock_stands
# says whether a
# lock is left that git would stop behind; a look counts the one it
# would remove as gone.
lock_stands=
clear_leftovers() {
	local dir=$1 name=$2 lock=$1/objects/maintenance.lock pack bytes day
	lock_stands=
	[[ ! -e ${lock} && ! -L ${lock} ]] || lock_stands=yes
	if [[ -f ${lock} && ! -L ${lock} && ! -s ${lock} ]] && older_than "${lock}" "${lock_stale_after}" && ! held_open "${lock}"; then
		day=$(date -r "${lock}" +%F 2>/dev/null) || day="a day it couldn't read"
		if [[ -n ${look} ]]; then
			say "${name}: would remove its stale maintenance lock of ${day}"
		elif rm -f -- "${lock}" 2>/dev/null; then
			say "${name}: removed its stale maintenance lock of ${day}"
		else
			say "${name}: couldn't remove its stale maintenance lock of ${day}"
			problems=$((problems + 1))
			return 0
		fi
		locks_said+=("${name}'s of ${day}")
		lock_stands=
	fi
	for pack in "${dir}"/objects/pack/tmp_pack_* "${dir}"/objects/pack/tmp_idx_* "${dir}"/objects/pack/tmp_rev_*; do
		[[ -f ${pack} && ! -L ${pack} ]] || continue
		older_than "${pack}" "${pack_stale_after}" || continue
		! held_open "${pack}" || continue
		bytes=$(stat -c %s -- "${pack}" 2>/dev/null) || continue
		if [[ -z ${look} ]] && ! rm -f -- "${pack}" 2>/dev/null; then
			say "${name}: couldn't remove a part-written pack file of ${bytes} bytes"
			problems=$((problems + 1))
			continue
		fi
		packs_gone=$((packs_gone + 1))
		packs_gone_bytes=$((packs_gone_bytes + bytes))
	done
}

# A repository's packs and loose objects, as two counts.
held_packs=0 held_loose=0
holds() {
	local -a packs=("$1"/objects/pack/*.pack) loose=("$1"/objects/[0-9a-f][0-9a-f]/*)
	held_packs=${#packs[@]}
	held_loose=${#loose[@]}
}

# What df says of the disk a path is on, in bytes: its avail or its
# used. Nothing where df can't say.
disk_says() {
	df --output="$1" -B1 -- "$2" 2>/dev/null | tail -n 1 | tr -d ' ' || true
}

# The bytes a folder holds, or nothing where du can't say.
bytes_in() {
	du -sb -- "$1" 2>/dev/null | cut -f1 || true
}

# Runs a command for so many seconds at most and ends as it did, or
# 124 where its time ran out. The seconds are counted in this
# program's own one-second waits and not by the clock, as git's are
# and for the reason maintain gives: a job frozen for one Joel waits
# on counts nothing, where a clock would end the command as it thawed.
# The command is the worker a stop is passed on to, and the wait is
# taken up again until bash has its end or no longer knows it.
in_its_time() {
	local most=$1 status=0 ended sleeper waited=0 late=''
	shift
	"$@" &
	worker=$!
	# A stop that came before the worker had a name is passed on now.
	[[ -z ${stopping} ]] || kill -TERM "${worker}" 2>/dev/null || true
	while :; do
		sleep 1 >/dev/null 2>&1 &
		sleeper=$!
		ended=
		status=0
		wait -n -p ended "${worker}" "${sleeper}" 2>/dev/null || status=$?
		# A wait a stop broke off leaves no name at all.
		ended=${ended:-}
		kill "${sleeper}" 2>/dev/null || true
		wait "${sleeper}" 2>/dev/null || true
		[[ ${ended} != "${worker}" ]] || break
		if [[ -z ${ended} ]] && ! kill -0 "${worker}" 2>/dev/null; then
			break
		fi
		[[ ${ended} != "${sleeper}" ]] || waited=$((waited + 1))
		if [[ -z ${late} ]] && ((waited >= most)); then
			late=yes
			kill -TERM "${worker}" 2>/dev/null || true
		fi
	done
	worker=
	[[ -z ${late} ]] || status=124
	return "${status}"
}

# What the repository's own config says of git's clean-up: own_setting
# where it turns it off, own_command where it names a command git's gc
# would run. One git can't read says neither, and git's clean-up then
# fails in it and says why. One git doesn't read in ten seconds is
# unread, and nothing is done in a repository whose settings went
# unseen: the mark of that opens with an entry's end, so it stands
# apart from an entry git was stopped half way through.
own_setting='' own_command='' own_unread=''
unread() {
	(($1 != 124)) || printf '\0upkeep.unread\nyes\0'
}
reads_its_config() {
	local entry key value auto='' triggered=''
	own_setting=
	own_command=
	own_unread=
	while IFS= read -r -d '' entry; do
		key=${entry%%$'\n'*}
		value=${entry#*$'\n'}
		case ${key} in
		gc.auto) auto=${value} ;;
		maintenance.auto) triggered=${value,,} ;;
		gc.recentobjectshook) own_command=yes ;;
		upkeep.unread) own_unread=yes ;;
		*) ;;
		esac
	done < <(
		# Its config, and the one git reads beside it for the main
		# worktree where the first says so, each given ten seconds
		# of this program's own. git is named its repository for
		# both, so an include that holds only for this repository is
		# read as git's clean-up would read it, and is run from the
		# root folder, since the one a run stands in is a fenced
		# command's to write.
		in_its_time "${config_at_most}" timeout --kill-after=5 1d \
			"${git}" -C / --git-dir="$1" config --local --includes --list -z 2>/dev/null || unread $? || true
		[[ ! -e $1/config.worktree ]] ||
			in_its_time "${config_at_most}" timeout --kill-after=5 1d \
				"${git}" -C / --git-dir="$1" config --file "$1/config.worktree" --includes --list -z 2>/dev/null || unread $? || true
	)
	if [[ ${auto} =~ ^0+$ || ${triggered} == false || ${triggered} == no || ${triggered} == off || ${triggered} =~ ^0+$ ]]; then
		own_setting=yes
	fi
}

# Whether a repository borrows another store's objects.
borrows() {
	[[ -s $1/objects/info/alternates || -L $1/objects/info/alternates ]]
}

# Whether a repository is shallow, its history cut where a file named
# shallow says: is_shallow says so. git is asked, in the time it gets
# to read a config, and a repository it doesn't say «false» of in that
# time counts as shallow, as does one where a file so named stands
# though git said «false», since git says that of one it can't open.
# timeout leaves git in this program's own group, as it does lsof and
# for the same reason. A stop ends git too, and what it then says
# proves nothing.
is_shallow=
reads_its_depth() {
	local said status=0
	is_shallow=yes
	said=$(in_its_time "${config_at_most}" timeout --foreground --kill-after=5 1d \
		"${git}" -C / --git-dir="$1" rev-parse --is-shallow-repository 2>/dev/null) || status=$?
	if ((status == 0)) && [[ ${said} == false && ! -e $1/shallow && ! -L $1/shallow ]]; then
		is_shallow=
	fi
}

# Whether a link lies anywhere among what an agent's fenced command
# may write in a clone: its objects, refs, logs and the stores beside
# them, and the folders git keeps there for its worktrees, since a
# session writes its own worktree's and git's gc expires the logs in
# each. git's clean-up writes through one wherever it leads. It is
# asked just before git runs, since one can be laid after the listing,
# and one found only then fails the run, since nothing but a command
# at work against it lays one there in that time; one laid while git
# runs is seen by nothing here, so a kept root is no place for a
# session set on that. Where find can't
# read through them, or not in a minute, nothing is known of them, and
# unlooked says which: the repository is passed over as one that holds
# a link is, but as a failure of the run, since it would otherwise go
# unkept each night unseen. A file that goes as find walks is no such
# failure, and a find that fails short of its minute is tried once
# more, since a folder git removes under it may end it so, though not
# once the run is told to stop, which ends find the same way. find is
# waited for as git is (maintain says how), its minute counted in this
# program's own waits, so a stop of this program reaches it at once,
# where one read through a pipe would hold the program its whole
# minute; what it found is said by how its shell
# ends, 65 for a link, which neither find nor timeout ends with, and
# that shell outlasts a stop until find has
# ended, so the wait's end is find's.
unlooked=
looks_for_a_link="trap : TERM; found=\$(\"\$@\") || exit; [[ -z \${found} ]] || exit 65"
holds_a_link() {
	local at status=0
	local -a where=()
	unlooked=
	for at in objects refs logs reftable lfs rr-cache worktrees; do
		[[ ! -e $1/${at} && ! -L $1/${at} ]] || where+=("$1/${at}")
	done
	((${#where[@]} > 0)) || return 1
	for _ in 1 2; do
		status=0
		in_its_time "${look_at_most}" timeout --kill-after=10 1d \
			"${BASH}" -c "${looks_for_a_link}" find-a-link \
			"${find}" "${where[@]}" -ignore_readdir_race -type l -print -quit >/dev/null 2>&1 || status=$?
		((status != 0 && status != 65 && status != 124)) && [[ -z ${stopping} ]] || break
	done
	if ((status == 124)); then
		unlooked="find didn't end in ${look_at_most} s, so no link in it could be ruled out"
	elif ((status != 0 && status != 65)); then
		unlooked="find ended ${status}, so no link in it could be ruled out"
	fi
	((status == 65)) || [[ -n ${unlooked} ]]
}

# Why the disk has no room to repack a repository, or nothing where it
# has, given the bytes its objects hold where it is past git's bars.
no_room=
no_room_for() {
	local dir=$1 objects=$2 free
	no_room=
	free=$(disk_says avail "${dir}") || free=
	if [[ ! ${free} =~ ${whole} ]]; then
		no_room="df couldn't say how much room its disk has"
	elif ((free < free_at_least)); then
		no_room="its disk has ${free} bytes free, under the ${free_at_least} a repack waits for"
	elif [[ -n ${objects} ]] && ((free < 2 * objects)); then
		no_room="its disk has ${free} bytes free, under twice its objects' ${objects}"
	fi
}

# Whether this program's own cgroup waited on memory, all of it stalled,
# for more than 1% of the last ten seconds.
under_pressure() {
	local kind avg10 _
	[[ -n ${pressure} && -r ${pressure} ]] || return 1
	while read -r kind avg10 _; do
		[[ ${kind} == full && ${avg10} =~ ^avg10=([0-9]+)\.([0-9][0-9])$ ]] || continue
		if ((10#${BASH_REMATCH[1]}${BASH_REMATCH[2]} > pressure_bar)); then
			return 0
		fi
		return 1
	done <"${pressure}"
	return 1
}

# Whether git may not start in a repository now: each program given to
# --unless is asked, in the order given, and the first that doesn't end
# 1 bars it, whether it says so by ending 0, can't tell or doesn't
# answer in its minute, counted as lsof's is. barred says which, and
# the run starts git nowhere after it. What a program says goes out as
# it says it, beside this run's lines, and it is started from /, as
# git is, and not from the state folder this run stands in. A stop
# ends the program asked too, and what it then says bars nothing: the
# stop is said instead.
barred=
asks_the_bars() {
	local bar name status
	for bar in "${unless[@]}"; do
		name=${bar##*/}
		name=${name//${not_plain}/?}
		status=0
		in_its_time "${bar_at_most}" env --chdir=/ timeout --foreground --kill-after=5 1d "${bar}" || status=$?
		[[ -z ${stopping} ]] || return 0
		case ${status} in
		1) continue ;;
		0) barred=${name} ;;
		124) barred="${name}, which didn't answer in ${bar_at_most} s" ;;
		*) barred="${name}, which ended ${status}" ;;
		esac
		return 0
	done
	return 1
}

# Waits so many seconds, or less where a stop comes.
pause() {
	sleep "$1" >/dev/null 2>&1 &
	wait "$!" 2>/dev/null || true
}

# What git says reaches the journal through this one reader, each line
# marked as git's and with no control character: a clone's refs and
# objects are a fenced command's to name, git says those names, and no
# line of git's may read as this job's own. It outlasts a stop, so git
# never writes to a reader that has gone.
says_for_git() {
	local said
	trap '' TERM INT
	while IFS= read -r said || [[ -n ${said} ]]; do
		echo "git-upkeep: git said: ${said//[[:cntrl:]]/?}"
	done
}
exec {git_says}> >(says_for_git || true)
git_sayer=$!

# git's clean-up in one repository, with every hook it could run turned
# off, waited for so a stop of this program reaches it: timeout moves
# itself and git into a group of their own, so the trap tells the
# worker, the wait is taken up again, and git, hearing TERM, clears its
# own locks. Between two reads of the memory pressure it waits for git
# or for five seconds, whichever ends first, and stops git under
# pressure as a stop from outside would. hard_pressed says that it did.
#
# git's time in a repository is counted in those waits and not by the
# clock: night-shift freezes a job while one Joel waits on has the
# turn, a clock runs on through that, and git would be stopped as it
# thawed for time it never had. A frozen program counts nothing, so
# timeout is given a day it never reaches, and is there to carry a stop
# to git's whole group and to kill what thirty seconds of it don't end,
# under the minute a unit's stop allows.
worker='' stopping='' hard_pressed=''
pass_on() {
	stopping=$1
	[[ -z ${worker} ]] || kill -TERM "${worker}" 2>/dev/null || true
}
trap 'pass_on TERM' TERM
trap 'pass_on INT' INT
maintain() {
	local dir=$1 status=0 ended sleeper waited=0 timed=''
	shift
	hard_pressed=
	timeout --signal=TERM --kill-after=30 1d \
		"${git}" -C / --git-dir="${dir}" \
		-c core.hooksPath=/dev/null -c hook.pre-auto-gc.enabled=false \
		-c hook.reference-transaction.enabled=false -c core.fsmonitor=false \
		-c pack.threads=2 -c pack.windowMemory=256m \
		maintenance run --auto "$@" >&"${git_says}" 2>&1 &
	worker=$!
	# A stop that came before the worker had a name is passed on now.
	[[ -z ${stopping} ]] || kill -TERM "${worker}" 2>/dev/null || true
	while :; do
		sleep "${looks_every}" >/dev/null 2>&1 &
		sleeper=$!
		ended=
		status=0
		wait -n -p ended "${worker}" "${sleeper}" 2>/dev/null || status=$?
		# A wait a stop broke off leaves no name at all.
		ended=${ended:-}
		kill "${sleeper}" 2>/dev/null || true
		wait "${sleeper}" 2>/dev/null || true
		[[ ${ended} != "${worker}" ]] || break
		if [[ -z ${ended} && -z ${stopping} ]]; then
			# Neither ended and no stop came: bash no longer knows the
			# worker, so it is stopped and there is nothing to wait for.
			kill -TERM "${worker}" 2>/dev/null || true
			status=70
			break
		fi
		[[ ${ended} != "${sleeper}" ]] || waited=$((waited + looks_every))
		if [[ -z ${stopping} && -z ${timed} && -z ${hard_pressed} ]] && ((waited >= each_at_most)); then
			timed=yes
			kill -TERM "${worker}" 2>/dev/null || true
		fi
		if [[ -z ${stopping} && -z ${timed} && -z ${hard_pressed} ]] && under_pressure; then
			hard_pressed=yes
			kill -TERM "${worker}" 2>/dev/null || true
		fi
	done
	worker=
	# One stopped at its time ends as timeout's own stop would.
	[[ -z ${timed} ]] || status=124
	return "${status}"
}

# One repository: left where it keeps itself or reaches into another,
# and otherwise its leftovers cleared, then git's clean-up unless the
# disk has no room, and what that changed.
keep() {
	local dir=$1 name=${1//[[:cntrl:]]/?} packs loose bytes='' past_bars='' why='' fold='' status=0 waited=0
	local only_packs=''
	local -a tasks=()
	holds "${dir}"
	packs=${held_packs}
	loose=${held_loose}
	if ((packs > packs_bar || loose > loose_bar)); then
		past_bars=yes
	fi
	if holds_a_link "${dir}"; then
		# A stop ends find too, and what it then says proves nothing.
		[[ -z ${stopping} ]] || return 0
		if [[ -n ${unlooked} ]]; then
			failed+=("${name}: ${unlooked}")
			return 0
		fi
		linked=$((linked + 1))
		linked_said+=("${name}")
		return 0
	fi
	if borrows "${dir}"; then
		bytes=$(bytes_in "${dir}/objects") || bytes=
		untouched+=("${name} with ${packs} packs and ${bytes:-unknown} bytes, since it borrows another store's objects")
		return 0
	fi
	reads_its_config "${dir}"
	if [[ -n ${own_unread} ]]; then
		untouched+=("${name} with ${packs} packs, since git didn't read its config in ${config_at_most} s")
		return 0
	fi
	if [[ -n ${own_command} ]]; then
		bytes=$(bytes_in "${dir}/objects") || bytes=
		untouched+=("${name} with ${packs} packs and ${bytes:-unknown} bytes, since its own config names a command for git's gc to run")
		return 0
	fi
	if [[ -n ${own_setting} ]]; then
		left=$((left + 1))
		why="its own config turns git's clean-up off"
	else
		clear_leftovers "${dir}" "${name}"
		bytes=$(bytes_in "${dir}/objects") || bytes=
		[[ ${bytes} =~ ${whole} ]] || bytes=
		no_room_for "${dir}" "${past_bars:+${bytes:-0}}"
		if [[ -n ${past_bars} && -z ${bytes} ]]; then
			no_room="du couldn't say how much its objects hold"
		fi
		reads_its_depth "${dir}"
		# A stop ends git's answer too, and nothing is counted by it.
		if [[ -n ${is_shallow} && -z ${stopping} ]]; then
			only_packs=yes
			shallow=$((shallow + 1))
		fi
		if [[ -n ${small_step[${dir}]:-} ]]; then
			tasks=(--task=loose-objects --task=incremental-repack)
			fold=", on the small step"
			small_steps+=("${name}")
		elif [[ -n ${only_packs} ]]; then
			# The small step's tasks, which take no object away: git's
			# gc and its geometric fold both drop what the cut hides.
			tasks=(--task=loose-objects --task=incremental-repack)
			fold=", only packed since it is shallow"
		elif [[ -n ${bytes} ]] && ((bytes > whole_at_most)); then
			tasks=(--task=geometric-repack)
			fold=", folding its small packs only"
			say "${name}: its objects hold ${bytes} bytes, over the ${whole_at_most} git's gc may rewrite whole here, so only its small packs are folded"
		fi
	fi
	if [[ -n ${why} ]]; then
		:
	elif [[ -n ${lock_stands} ]]; then
		# git would find the lock, do nothing and say nothing.
		behind_a_lock=$((behind_a_lock + 1))
		why="a maintenance lock stands in it, held open, under six hours old or on a disk lsof isn't proven on"
	elif [[ -n ${no_room} ]]; then
		without_room=$((without_room + 1))
		why=${no_room}
	elif [[ -n ${look} ]]; then
		why="this run only looked"
	elif [[ -n ${stopping} ]]; then
		why="the run was stopped by ${stopping}"
	else
		# The last repository's pressure is let fall first, so this one
		# isn't stopped for it.
		while ((waited < settles_in)) && [[ -z ${stopping} ]] && under_pressure; do
			pause "${looks_every}"
			waited=$((waited + 1))
		done
		((waited == 0)) || say "${name}: waited ${waited} reads for this job's memory pressure to fall"
		if [[ -n ${stopping} ]]; then
			:
		elif under_pressure; then
			# git would be stopped at once, and the repository put on
			# the small step for pressure that was never its own.
			held_back=$((held_back + 1))
			why="this job's memory pressure hadn't fallen after ${waited} reads"
		elif asks_the_bars; then
			# A stop while a bar was asked bars nothing, and is said below.
			[[ -z ${barred} ]] || why="${barred} barred git from starting"
		elif holds_a_link "${dir}"; then
			# Looked for again, since the reads and waits above took
			# time in which one could be laid.
			if [[ -n ${stopping} ]]; then
				:
			elif [[ -n ${unlooked} ]]; then
				why=${unlooked}
				failed+=("${name}: ${why}")
			else
				linked=$((linked + 1))
				linked_said+=("${name}")
				why="a link was laid in it as this run came to it"
				failed+=("${name}: ${why}")
			fi
		else
			maintain "${dir}" "${tasks[@]}" || status=$?
		fi
		if [[ -n ${why} ]]; then
			:
		elif [[ -n ${stopping} ]]; then
			# No failure of git's: the run was told to stop, and says so.
			why="the run was stopped by ${stopping}"
		elif [[ -n ${hard_pressed} ]]; then
			why="git was stopped once this job's memory pressure passed 1.00"
			pressed+=("${name}")
			remembers "${dir}"
		elif ((status == 124)); then
			why="git was stopped at ${each_at_most} s"
			failed+=("${name}: ${why}")
		elif ((status != 0)); then
			why="git ended ${status}"
			failed+=("${name}: ${why}")
		fi
	fi
	holds "${dir}"
	if [[ ${held_packs} != "${packs}" || ${held_loose} != "${loose}" ]]; then
		repacked+=("${name} from ${packs} packs and ${loose} loose to ${held_packs} and ${held_loose}${fold}")
		packs=${held_packs}
		loose=${held_loose}
	elif [[ -z ${why} ]]; then
		quiet=$((quiet + 1))
		why="git judged it needed none"
	fi
	if ((packs > packs_bar || loose > loose_bar)); then
		[[ -n ${why} ]] || why=${only_packs:+it is shallow, so git only packed it}
		[[ -n ${why} ]] || why="git's clean-up left it so"
		over+=("${name} with ${packs} packs and ${loose} loose, since ${why}")
	fi
}

# Notes a repository git was stopped in under memory pressure, for
# every run after this one. A path that holds a line's end can't be
# kept a line, and one that can't be written is a problem of the run.
remembers() {
	local stepped written=yes
	[[ $1 != *[[:cntrl:]]* ]] || return 0
	small_step[$1]=1
	if opens_new small-steps; then
		for stepped in "${!small_step[@]}"; do
			[[ ! -d ${stepped} ]] || printf '%s\n' "${stepped}" >&"${new_fd}" || written=
		done
		exec {new_fd}>&-
		if [[ -n ${written} ]] && mv -fT -- "${new}" "${folder}/small-steps" 2>/dev/null; then
			return 0
		fi
		rm -f -- "${new}" 2>/dev/null || true
	fi
	say "couldn't note in ${state@Q} that git was stopped in ${1@Q}"
	problems=$((problems + 1))
}

# The bytes a disk has used, in MiB, for the line's before and after.
used=
reads_used() {
	local bytes
	bytes=$(disk_says used "$1") || bytes=
	if [[ ${bytes} =~ ${whole} ]]; then
		used="$((bytes / 1024 / 1024)) MiB"
	else
		used="an unknown amount"
	fi
}

# A list as the line says it: its items, or none.
listed=
lists() {
	if (($# == 0)); then
		listed=none
	else
		printf -v listed '%s; ' "$@"
		listed=${listed%; }
	fi
}

# Where the line is kept, and the probe lsof is asked about beside each
# file: a file of this run's own in STATE, held open to its end.
probe_fd=
remove_probe() {
	[[ -z ${probe} ]] || rm -f -- "${probe}" 2>/dev/null || true
	[[ -z ${probe_fd} ]] || exec {probe_fd}<&-
	probe='' probe_fd=''
}
if [[ -z ${look} ]]; then
	# A probe a day old is one a killed run left, not another run's,
	# and so is a file a run opened new and never moved into place,
	# which bears its name, the run's number and one more.
	for old in "${folder}"/probe.?????? "${folder}"/lines.* "${folder}"/small-steps.* "${folder}"/failed.*; do
		[[ -f ${old} && ! -L ${old} ]] || continue
		[[ ${old##*/} =~ ^(probe\.[A-Za-z0-9]{6}|(lines|small-steps|failed)\.[0-9]+\.[0-9]+)$ ]] || continue
		! older_than "${old}" "${pack_stale_after}" || rm -f -- "${old}" 2>/dev/null || true
	done
	trap remove_probe EXIT
	if probe=$(mktemp -- "${folder}/probe.XXXXXX" 2>/dev/null) && probe_inode=$(stat -c %i -- "${probe}" 2>/dev/null) && probe_device=$(stat -c %d -- "${probe}" 2>/dev/null); then
		exec {probe_fd}<"${probe}"
	else
		probe='' probe_inode='' probe_device=''
	fi
else
	# Where STATE isn't made yet, the nearest folder above it that is,
	# by the path with its links followed, since STATE would be made
	# where they lead.
	at=$(realpath -m -- "${state}" 2>/dev/null) || at=${state}
	while [[ ! -e ${at} && ${at} == /?* ]]; do
		at=${at%/*}
		[[ -n ${at} ]] || at=/
	done
	probe_device=$(stat -c %d -- "${at}" 2>/dev/null) || probe_device=
fi

if [[ -n ${pressure} ]]; then
	say "reads its own memory pressure in ${pressure}"
else
	say "has no memory pressure of its own to read here, so git is stopped for none"
fi

began=${SECONDS}
for at in "${!roots[@]}"; do
	list_root "${roots[at]}" "${depths[at]}" "${kinds[at]}"
done
finding=$((SECONDS - began))
say "found ${#kept[@]} repositories to keep and ${#named[@]} to name in ${finding} s, in ${folders} folders under ${#roots[@]} roots, passing over ${worktrees} worktrees and ${linked} linked elsewhere"
if ((${#cut[@]} > 0 || ${#through_links[@]} > 0)); then
	problems=$((problems + 1))
fi

reads_used "${roots[0]}"
used_before=${used}
done_with=0
for dir in "${kept[@]}"; do
	[[ -z ${stopping} ]] || break
	keep "${dir}"
	# A bar holds for the rest of the run too: what barred git here
	# is asked again by the next try, not at each repository left.
	[[ -z ${barred} ]] || break
	done_with=$((done_with + 1))
done
reads_used "${roots[0]}"
used_after=${used}

# Each named root's repositories, counted with the bytes they hold,
# and named where one is past git's bars, for whoever keeps it; a
# stopped run counts what it had time for.
named_bytes=0
named_over=()
for dir in "${named[@]}"; do
	[[ -z ${stopping} ]] || break
	holds "${dir}"
	if ((held_packs > packs_bar || held_loose > loose_bar)); then
		lock=
		[[ ! -e ${dir}/objects/maintenance.lock ]] || lock=", behind a maintenance lock"
		# Its folders' names are a fenced command's to choose, so only
		# their plain letters are said.
		named_over+=("${dir//${not_plain}/?} with ${held_packs} packs and ${held_loose} loose${lock}")
	fi
	bytes=$(bytes_in "${dir}") || bytes=
	[[ ${bytes} =~ ${whole} ]] || continue
	named_bytes=$((named_bytes + bytes))
done

# A run that failed says so in its line's first word, for whoever reads
# a night by its line alone, as on a machine with no unit to read as
# failed; a line or mark it then can't keep is said in a line after it
# that opens the same way.
would=${look:+only looked: }
((${#failed[@]} == 0 && problems == 0)) || would="failed run: ${would}"
stopped=${stopping:+stopped by ${stopping} after ${done_with} of them; }
stopped+=${barred:+barred by ${barred} after ${done_with} of them; }
line="${would}repositories found: ${#kept[@]} in ${finding} s under ${#roots[@]} roots; ${stopped}"
lists "${repacked[@]}"
line+="repacked: ${#repacked[@]} (${listed}); needed nothing: ${quiet}; "
lists "${untouched[@]}"
line+="left to their own setting: ${left}; left untouched: ${#untouched[@]} (${listed}); "
lists "${linked_said[@]}"
line+="linked elsewhere and passed over: ${linked} (${listed}); behind a standing lock: ${behind_a_lock}; "
lists "${pressed[@]}"
line+="without room on the disk: ${without_room}; stopped under memory pressure: ${#pressed[@]} (${listed}); "
line+="not started under it: ${held_back}; "
lists "${small_steps[@]}"
line+="on the small step: ${#small_steps[@]} (${listed}); shallow and only packed: ${shallow}; "
lists "${failed[@]}"
line+="failed: ${#failed[@]} (${listed}); "
lists "${locks_said[@]}"
line+="stale locks removed: ${#locks_said[@]} (${listed}); "
line+="part-written pack files removed: ${packs_gone} of ${packs_gone_bytes} bytes; "
lists "${over[@]}"
line+="past git's bars and not repacked: ${listed}; "
lists "${named_said[@]}"
line+="others' named and left: ${#named[@]} holding ${named_bytes} bytes (${listed}); "
lists "${named_over[@]}"
line+="others' past git's bars: ${listed}; "
lists "${cut[@]}"
line+="roots cut short: ${listed}; "
lists "${through_links[@]}"
line+="roots reached through a link and not read: ${listed}; "
lists "${absent[@]}"
line+="roots not there: ${listed}; "
line+="disk used: ${used_before} before, ${used_after} after"
line=${line//[[:cntrl:]]/?}
# git's last words are let through before the run's own line.
exec {git_says}>&-
sleep "${looks_every}" >/dev/null 2>&1 &
sleeper=$!
wait -n "${git_sayer}" "${sleeper}" 2>/dev/null || true
kill "${sleeper}" 2>/dev/null || true
wait "${sleeper}" 2>/dev/null || true
if ((${#failed[@]} == 0 && problems == 0)); then
	say "${line}"
else
	warn "${line}"
fi

ended=0
if ((${#failed[@]} > 0 || problems > 0)); then
	ended=1
fi
# How many of the problems the mark names each by its own words, and
# whether the line or the mark itself couldn't be kept.
said_apart=0
((${#cut[@]} == 0 && ${#through_links[@]} == 0)) || said_apart=$((said_apart + 1))
[[ -z ${lsof_blind} ]] || said_apart=$((said_apart + 1))
((off_disk == 0)) || said_apart=$((said_apart + 1))
unkept=
if [[ -z ${look} ]]; then
	# The last sixty runs' lines, each with its day, for whoever reads how
	# the nights went without the journal: written apart and moved into
	# place as a file's name and never into a folder, so a link left
	# where the lines go is replaced, not followed.
	now=$(date '+%F %T') || now="at a time it couldn't read"
	if opens_new lines; then
		{
			if opens_old "${folder}/lines"; then
				# No more of it than sixty long lines could fill, so a
				# file a fenced command made a terabyte is read at
				# its end alone.
				tail -c "$((60 * 65536))" <&"${old_fd}" 2>/dev/null | tr -d '\0' | tail -n 59 || true
				exec {old_fd}<&-
			fi
			echo "${now} ${line}"
		} >&"${new_fd}"
		exec {new_fd}>&-
		if ! mv -fT -- "${new}" "${folder}/lines" 2>/dev/null; then
			rm -f -- "${new}" 2>/dev/null || true
			warn "failed run: couldn't keep the line in ${state@Q}"
			ended=1 unkept=yes
		fi
	else
		warn "failed run: couldn't keep the line in ${state@Q}"
		ended=1 unkept=yes
	fi
	# The mark a failed run rests behind, which holds what failed in
	# a line, for a health check to say a failed night by until a
	# good one lifts it; a run stopped from outside neither lays it
	# nor lifts it, and nor does one a bar ended that failed in
	# nothing, since it kept too little to say the last failure is
	# over.
	if [[ -z ${stopping} ]] && { [[ -z ${barred} ]] || ((ended != 0)); }; then
		rm -f -- "${folder}/failed" 2>/dev/null || true
		if [[ -e ${folder}/failed || -L ${folder}/failed ]]; then
			# A folder there, or a file that won't go: no mark can be
			# laid over it, and a run with none to rest behind fails at
			# every try of the night. It is moved aside, whole, so this
			# run's mark can be laid, and the run fails either way.
			aside=failed.aside.$$.${RANDOM}
			if [[ ! -e ${folder}/${aside} && ! -L ${folder}/${aside} ]] && mv -nT -- "${folder}/failed" "${folder}/${aside}" 2>/dev/null && [[ ! -e ${folder}/failed && ! -L ${folder}/failed ]]; then
				warn "failed run: moved what lay at ${state@Q}/failed, where a failed night is marked, aside to ${aside} beside it, so this run fails"
			else
				warn "failed run: couldn't remove what lies at ${state@Q}/failed, where a failed night is marked, so this run fails"
			fi
			ended=1 unkept=yes
		fi
		if ((ended != 0)) && opens_new failed; then
			# How many repositories it failed in, then what else
			# failed, in words a health check can know one by one, and
			# last the repositories, which may run past what one reads.
			lists "${failed[@]}"
			what="failed in ${#failed[@]}"
			((${#cut[@]} == 0 && ${#through_links[@]} == 0)) || what+="; a root cut short or reached through a link"
			[[ -z ${lsof_blind} ]] || what+="; lsof blind"
			((off_disk == 0)) || what+="; a file on another disk than its probe's"
			((problems == said_apart)) || what+="; a lock, pack file or note it couldn't remove or write"
			[[ -z ${unkept} ]] || what+="; a line or mark it couldn't keep"
			what+=" (${listed})"
			echo "${what//[[:cntrl:]]/?}" >&"${new_fd}" || true
			exec {new_fd}>&-
			mv -fT -- "${new}" "${folder}/failed" 2>/dev/null || rm -f -- "${new}" 2>/dev/null || true
		fi
	fi
fi

if [[ -n ${stopping} ]]; then
	remove_probe
	trap - EXIT "${stopping}"
	kill "-${stopping}" "$$"
fi
((ended == 0)) || exit 1
[[ -z ${barred} ]] || exit 75
