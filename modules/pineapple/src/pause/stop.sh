#!/bin/sh
# What a machine runs for a stop on everything, or for its resume: the
# stop's record written whole into that machine's stops, then agents'
# starts refused or let go again, leaving them refused on the resume
# when they were refused before the stop. pineapple sends it after the
# assignments it writes for each run (reach.rs, `script`):
#
#   act     stop or resume
#   begun   the line that says the script began
#   file    the stop's name, as a file's
#   mark    what a realm's marks end with, nothing where no realm is named
#   own     how the script ends a failure of its own
#   realm   the realm whose starts are asked of, nothing for mycelium's own
#   record  the stop as it was said
#   told    how many bytes of an answer are told
#
# It needs sh, mkdir, mv, tr and rm, and mycelium for what it asks.
set -e
echo "${begun:?}" >&2
d="${XDG_STATE_HOME:-$HOME/.local/state}/pineapple/stops"
mkdir -p "$d"
kept="$d/${file:?}.starts-kept${mark?}"
stopped="$d/$file.stopped$mark"
noted="$d/$file.realms-noted"
resumed="$d/$file.resumed$mark"
# A line's end, and the start of the line that parts what mycelium said
# on its error output from how it ended and what it answered.
nl='
'
ended='pineapple: mycelium ended'

# A resume of a stop that never reached this machine has nothing to undo
# here, and letting its starts go would undo Joel's own refusal. A stop
# notes that it names its realms before its record lands, so no stop cut
# off between them reads as one made before stops noted theirs.
case ${act:?} in
resume) [ -e "$d/$file.json" ] || exit 0 ;;
*) : >"$noted" ;;
esac
printf '%s\n' "${record:?}" >"$d/$file.new"
mv "$d/$file.new" "$d/$file.json"

m=
for c in "$(command -v mycelium || true)" \
	"/etc/profiles/per-user/$(id -un || true)/bin/mycelium" \
	"$HOME/.nix-profile/bin/mycelium"; do
	if [ -n "$c" ] && [ -x "$c" ]; then
		m=$c
		break
	fi
done
if [ -n "${realm?}" ]; then
	set -- --realm "$realm"
fi

# Ends the script where no mycelium was found, as a shell ends a command
# it couldn't find. It is looked for only once there are starts to ask
# of, so a resume on a machine with none, which the stop refused nothing
# on, ends well.
found() {
	if [ -z "$m" ]; then
		echo 'no mycelium here' >&2
		exit 127
	fi
}

# Sets `flat` to $1 without its spaces, tabs and line ends, and to
# nothing where that fails, so an answer that can't be read says nothing
# and a stop goes on to ask its hold.
flatten() {
	flat=$(printf %s "$1" | tr -d ' \t\r\n') || flat=
}

# Sets `said` to yes where the answer $2 says agents' starts stand as $1,
# true for refused and false for open, and to no otherwise. It reads an
# answer as pineapple does on its own machine, by where `stopped` sits
# and not by its bytes: spaces dropped, then first or last in a `Starts`
# that ends the answer, as another machine's mycelium may print it, and
# never a `stopped` of some start listed in it. A list is read the same
# way. It parts from that reading where `stopped` sits between two other
# things, or anything stands beside `Ok` or beside `Starts`, each unsaid
# here; and where anything after `Starts`, in `Ok` or beside it, ends
# with a `stopped` in its last object, which is unsaid there and read
# here, since sh can't tell whose braces end the answer. So it trusts
# mycelium to print one answer, `Starts` alone in its `Ok`, and nothing
# after it, as its node's one reply is printed.
says() {
	flatten "$2"
	case $flat in
	'{"Ok":{"Starts":{"stopped":'"$1"'}}}' | \
		'{"Ok":{"Starts":{"stopped":'"$1"','*'}}}' | \
		'{"Ok":{"Starts":{'*',"stopped":'"$1"'}}}') said=yes ;;
	*) said=no ;;
	esac
}

# Sets `said` to yes where the answer $1 is the node's refusal.
refused() {
	flatten "$1"
	case $flat in
	'{"Err":'*'}') said=yes ;;
	*) said=no ;;
	esac
}

# Ends the script as a failure of its own, saying $1 and then the answer
# $2 on one line, cut to its start where it runs long; as it came where
# its line ends can't be read out of it.
untold() {
	flatten "$2"
	t=$(printf %s "$2" | tr '\t\r\n' '   ') || {
		t=$2
		flat=$2
	}
	if [ -z "$flat" ]; then
		printf '%s: mycelium answered nothing\n' "$1" >&2
	elif [ "${#t}" -gt "${told:?}" ]; then
		printf '%s: mycelium answered %.*s ...\n' "$1" "$told" "$t" >&2
	else
		printf '%s: mycelium answered %s\n' "$1" "$t" >&2
	fi
	exit "${own:?}"
}

# Asks mycelium to $1 agents' starts, in the realm that follows, and sets
# `a` to its answer. Its client ends 0 on a refusal too, so each act is
# done only once the answer says the starts stand as asked. What it says
# on its error output is said only where it ends badly, when it is the
# cause: Joel is told a failure's first line, and where mycelium ended
# well that is the script's own, whatever mycelium said beside its
# answer. Where it ends badly having said nothing, how it ended is said
# for it. A failing mycelium ends the script with the script's own code,
# never mycelium's for a command it never ran.
#
# Both are heard through one pipe and kept in no file, which a run
# killed as it asks would leave behind: first what mycelium said on its
# error output, then a line saying how it ended, then its answer and a
# dot, so an answer of nothing still has its line. The last such line
# parts them, so nothing said on the error output is read as the answer.
# The answer of a mycelium that ended badly is dropped unheard, so that
# line is the last whatever it answered, and none reads as one that
# ended well; where it did end well, its answer is trusted not to hold
# the line, as it is to be one answer. The line is looked for from the
# end, by the shortest of what follows it, which costs each shell here
# no more than the answer's length; the longest of what comes before
# cost its square.
ask() {
	heard=$(
		if o=$("$m" starts "$@"); then s=0; else s=$?; fi 2>&1
		[ "$s" = 0 ] || o=
		printf '\n%s %s\n%s.' "$ended" "$s" "$o"
	)
	heard=${heard%.}
	cause=${heard%"$nl$ended "*}
	rest=${heard#"$cause$nl$ended "}
	a=${rest#*"$nl"}
	s=${rest%%"$nl"*}
	if [ "$s" = 0 ]; then
		return
	fi
	cause=${cause%"$nl"}
	if [ -n "$cause" ]; then
		printf '%s\n' "$cause" >&2
	else
		printf 'mycelium ended %s having said nothing\n' "$s" >&2
	fi
	exit "${own:?}"
}

case $act in
resume)
	# A resume whose answer came too late is tried again, so the first
	# that finishes says so, and one after it lets nothing go: the starts
	# Joel refused before the stop stay refused. So too for a realm whose
	# starts the stop never refused, though it reached another: only a
	# stop made before each noted its realms says nothing of which it
	# refused, and is let go whole. A refused resume writes no mark and
	# is asked again.
	if [ -e "$resumed" ] || [ -e "$kept" ] ||
		{ [ -e "$noted" ] && [ ! -e "$stopped" ]; }; then
		: >"$resumed"
		exit 0
	fi
	found
	ask resume "$@"
	says false "$a"
	if [ "$said" = no ]; then
		untold "agents' starts weren't let go" "$a"
	fi
	: >"$resumed"
	;;
*)
	# Starts refused before the stop are kept so through its resume. A
	# list's own complaint is dropped, since its failing is read as a
	# list that doesn't say, and starts that aren't said refused are
	# asked refused, which is harmless twice.
	found
	l=$("$m" starts list "$@" 2>/dev/null) || l=
	says true "$l"
	if [ "$said" = yes ]; then
		: >"$kept"
		exit 0
	fi
	: >"$stopped"
	ask stop "$@"
	says true "$a"
	if [ "$said" = yes ]; then
		exit 0
	fi
	# A hold the node refused is kept or forgotten as pineapple does on
	# its own machine (reach.rs, `refuse_starts`): its mark goes, so its
	# resume has nothing to ask of a node that would go on refusing,
	# unless the list said the starts stood open and, asked once more,
	# doesn't say they still do. Where it says they stand refused after
	# all the stop took, and the script ends well; where it no longer
	# says, the hold is kept and the stop told failed.
	refused "$a"
	if [ "$said" = yes ]; then
		says false "$l"
		if [ "$said" = yes ]; then
			n=$("$m" starts list "$@" 2>/dev/null) || n=
			says true "$n"
			if [ "$said" = yes ]; then
				exit 0
			fi
			says false "$n"
			if [ "$said" = no ]; then
				untold "agents' starts may not be refused, as their list no longer says" "$a"
			fi
			rm -f "$stopped"
		else
			rm -f "$stopped"
			untold "agents' starts weren't refused, nor listed before, so a resume leaves them" "$a"
		fi
	fi
	untold "agents' starts weren't refused" "$a"
	;;
esac
