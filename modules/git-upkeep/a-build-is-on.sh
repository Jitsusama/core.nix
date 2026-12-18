# shellcheck shell=bash # writeShellApplication gives it bash.
# Whether a build is on at this machine, which git-upkeep asks on a Mac
# before git starts in a repository (home.nix gives it to --unless).
# The disk's owner asked on 17 December 2026 that no repack start
# beside a build there: a Mac has no memory pressure of the job's own
# to stop git by, as Linux has, and a build and a repack each fill the
# memory and the disk the other needs.
#
# A build is on where a cargo, a rustc or a `nix build` runs, as the
# Mac's builder tells them, where root runs a nix, or where
# mycelium-keeps-up's lock is held:
# LOCK, a symbolic link whose words open with its holder's process
# number (../mycelium-keeps-up/README.md). The lock is read as a link
# and never opened, so nothing laid at its name can hang this, and it
# holds only while its holder is a process and it is under the three
# hours a build may run, as keeps-up itself reads it; one dated over a
# minute ahead of the clock is nobody's either, or a date far ahead
# would hold it for good. A process the system won't let this signal,
# as another account's, still runs. A cargo and a rustc are told by
# their own names and by the names nixpkgs gives the ones it wraps.
#
# Root's nix is asked for by its name alone, since a build root starts
# hides its words from the account: read on a Mac on 17 December 2026,
# while the machine's own updater built, `pgrep -f 'nix build'` found
# nothing and `pgrep -u 0 -x nix` found the client, and with no build
# on both found nothing. So it is the sign of a system's build whoever
# asked root for it. It is wider than a build: any `nix` command of
# root's shows by it, as a `nix store delete`, which is as good a
# reason to keep a repack off the disk. It is narrower than root's
# every nix too, since the name is asked whole: a nix-build, a
# nix-store or a nix-collect-garbage of root's is no sign, and neither
# is the daemon where it runs as nix-daemon, as it did on that Mac and
# does on Linux. Where a machine's daemon runs under the name nix, or
# a nix of root's never ends, this bars every night, with no bound in
# time as the lock has: the three hours are the lock's writer's own
# word for how long its build may run, and root's nix has given none,
# so a long one is taken as at work. The nights' lines then say what
# barred them.
#
# A line it can't write is passed over, so what it found still decides
# how it ends. A command that fails where no failure was looked for
# ends 69 and says so: a backstop, which nothing the test can make
# fail reaches, and which bash's own refusals, as of a variable never
# set, pass by.
#
# It asks once and at once, since git-upkeep asks it before every
# repository: a build between two of its steps runs none of them
# for a moment, so whoever must not start beside one asks again a few
# seconds on, as git-upkeep-once-free does before it starts the job.
#
# Usage: git-upkeep-a-build-is-on [LOCK]
# LOCK is mycelium-keeps-up's own where none is given. Exits 0 where a
# build is on, saying which sign said so, 1 where none is, 64 when
# called wrongly and 69 where pgrep can't say or it failed, since a
# build can't then be ruled out. Only its test sets UPKEEP_PGREP, the
# pgrep it asks.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep-a-build-is-on says whether a build is on here.

Usage: git-upkeep-a-build-is-on [LOCK]

A build is on where a cargo, a rustc or a `nix build`
runs, where root runs a nix, or where LOCK is held: a
symbolic link whose words
open with its holder's process number, which is
mycelium-keeps-up's own where none is given. It asks
once: a build between two steps shows for a moment as
none, so ask again a few seconds on to rule one out.

Exits:
  0   a build is on, and it says by which sign
  1   no build is on
  64  it was called wrongly
  69  pgrep couldn't say or it failed, so one can't be
      ruled out
HELP
	exit 0
fi

# Says a line, and goes on where it can't be written: what was found
# is said by how this ends, whoever reads its words or doesn't.
says() {
	echo "git-upkeep-a-build-is-on: $*" || true
}
# Finding no sign is what ends this 1, the one end that lets git
# start, so a command that fails unforeseen ends as what can't be
# told, and says which it was.
set -E
trap 'says "it failed where it looked for no failure, so no build is ruled out" >&2; exit 69' ERR
if (($# > 1)); then
	says "give it one LOCK at most; git-upkeep-a-build-is-on --help says more" >&2
	exit 64
fi
lock=${1:-${XDG_STATE_HOME:-${HOME}/.local/state}/mycelium-keeps-up/building}
pgrep=${UPKEEP_PGREP:-pgrep}
# The longest a build may run, past which its lock is nobody's.
lock_stale_after=$((3 * 60 * 60))

# Whether the lock is held: a link, young enough and dated no later
# than now, whose holder runs.
lock_held() {
	local words holder written now gone
	[[ -L ${lock} ]] || return 1
	words=$(readlink -- "${lock}" 2>/dev/null) || return 1
	written=$(stat -c %Y -- "${lock}" 2>/dev/null) || return 1
	now=$(date +%s) || return 1
	((now - written <= lock_stale_after && written - now <= 60)) || return 1
	read -r holder _ <<<"${words}" || true
	if [[ ${holder:-} =~ ^[0-9]+$ ]]; then
		gone=$(kill -0 "${holder}" 2>&1) || {
			[[ ${gone} != *"No such process"* ]] || return 1
		}
	fi
}

if lock_held; then
	says "a build holds ${lock//[^[:print:]]/?}"
	exit 0
fi
# Asks pgrep for one sign of a build, said as its first word says it,
# and ends this where it is found. One pgrep can't say of is kept, the
# last of them, so the others are still asked.
unknown=
sign() {
	local said=$1 status=0
	shift
	"${pgrep}" "$@" >/dev/null 2>&1 || status=$?
	case ${status} in
	0)
		says "${said} runs here"
		exit 0
		;;
	1) ;;
	*) unknown="it can't tell whether ${said} runs here (pgrep exited ${status})" ;;
	esac
}
# The four a build shows by: a cargo and a rustc by their whole names,
# which nixpkgs' own wrappers run as .cargo-wrapped and .rustc-wrapped,
# a nix build by its command line, and root's nix by its name.
sign "a cargo" -x '\.?cargo(-wrapped)?'
sign "a rustc" -x '\.?rustc(-wrapped)?'
sign "a nix build" -f "nix build"
sign "root's nix" -u 0 -x nix
if [[ -n ${unknown} ]]; then
	says "${unknown}"
	exit 69
fi
exit 1
