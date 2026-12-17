# shellcheck shell=bash # writeShellApplication gives it bash.
# Whether a build is on at this machine, which git-upkeep asks on a Mac
# before git starts in a repository (home.nix gives it to --unless).
# The disk's owner asked on 17 December 2026 that no repack start
# beside a build there: a Mac has no memory pressure of the job's own
# to stop git by, as Linux has, and a build and a repack each fill the
# memory and the disk the other needs.
#
# A build is on where a cargo, a rustc or a `nix build` runs, as the
# Mac's builder tells them, or where mycelium-keeps-up's lock is held:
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
# It asks once and at once, since git-upkeep asks it before every
# repository: a build between two of its steps runs none of the three
# for a moment, so whoever must not start beside one asks again a few
# seconds on, as git-upkeep-once-free does before it starts the job.
#
# Usage: git-upkeep-a-build-is-on [LOCK]
# LOCK is mycelium-keeps-up's own where none is given. Exits 0 where a
# build is on, saying which sign said so, 1 where none is, 64 when
# called wrongly and 69 where pgrep can't say, since a build can't then
# be ruled out. Only its test sets UPKEEP_PGREP, the pgrep it asks.

if (($# >= 1)) && [[ $1 == --help || $1 == -h ]]; then
	cat <<'HELP'
git-upkeep-a-build-is-on says whether a build is on here.

Usage: git-upkeep-a-build-is-on [LOCK]

A build is on where a cargo, a rustc or a `nix build`
runs, or where LOCK is held: a symbolic link whose words
open with its holder's process number, which is
mycelium-keeps-up's own where none is given. It asks
once: a build between two steps shows for a moment as
none, so ask again a few seconds on to rule one out.

Exits:
  0   a build is on, and it says by which sign
  1   no build is on
  64  it was called wrongly
  69  pgrep couldn't say, so one can't be ruled out
HELP
	exit 0
fi

says() {
	echo "git-upkeep-a-build-is-on: $*"
}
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
# The three a build runs, each as pgrep is asked for it and as it is
# said: a cargo and a rustc by their whole names, which nixpkgs' own
# wrappers run as .cargo-wrapped and .rustc-wrapped, and a nix build by
# its command line.
signs=('-x \.?cargo(-wrapped)?' '-x \.?rustc(-wrapped)?' "-f nix build")
said=("a cargo" "a rustc" "a nix build")
unknown=
for sign in "${!signs[@]}"; do
	status=0
	"${pgrep}" "${signs[sign]%% *}" "${signs[sign]#* }" >/dev/null 2>&1 || status=$?
	case ${status} in
	0)
		says "${said[sign]} runs here"
		exit 0
		;;
	1) ;;
	*) unknown="it can't tell whether ${said[sign]} runs here (pgrep exited ${status})" ;;
	esac
done
if [[ -n ${unknown} ]]; then
	says "${unknown}"
	exit 69
fi
exit 1
