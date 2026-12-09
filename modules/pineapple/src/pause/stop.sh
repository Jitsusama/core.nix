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
#   sent    when this run was sent, in the sender's clock's seconds,
#           and no sooner than its stop was said, or for a resume
#           than it was typed or the look that sends it began
#   told    how many bytes of an answer are told
#   within  how many seconds from its stop's sending a resume takes
#           that stop to be running still
#
# It needs sh, mkdir, mv, tr and rm, and mycelium for what it asks; a
# sync it uses where there is one, found on its path as they are and
# trusted no more. It asks id for the login's name, to look in that
# login's profile, and goes on without where id fails or isn't there,
# saying so only where it then finds no mycelium.
set -e
echo "${begun:?}" >&2
d="${XDG_STATE_HOME:-$HOME/.local/state}/pineapple/stops"
mkdir -p "$d"
kept="$d/${file:?}.starts-kept${mark?}"
stopped="$d/$file.stopped$mark"
noted="$d/$file.realms-noted"
resumed="$d/$file.resumed$mark"
asking="$d/$file.asking$mark"
resuming="$d/$file.resuming$mark"
# A line's end, which parts how mycelium ended from what it said.
nl='
'

# Sets `began` to when the run that left $2 was sent, where $2 is a
# turn's mark opening with $1, and to nothing where it is none: what
# follows is a time and a shell's number, each of digits alone, so
# the mark of a realm whose name goes on past this one's is none of
# this realm's; nor is one whose time sh would read as other than it
# says, for a nought before it, or couldn't count with, for its
# length.
mark_of() {
	began=
	t=${2#"$1".}
	case $t in
	*.*.* | *[!0-9.]* | *. | 0[0-9]*) return 0 ;;
	*.*) ;;
	*) return 0 ;;
	esac
	t=${t%.*}
	case $t in
	????????????????*) ;;
	*) began=$t ;;
	esac
}

# Sets `near` to the fewest seconds between this run's sending and
# that of a run that left a mark opening with $1, and to nothing where
# none did.
nearest() {
	near=
	for f in "$1".*; do
		mark_of "$1" "$f"
		if [ -n "$began" ]; then
			if [ "$began" -gt "${sent:?}" ]; then
				gap=$((began - sent))
			else
				gap=$((sent - began))
			fi
			if [ -z "$near" ] || [ "$gap" -lt "$near" ]; then
				near=$gap
			fi
		fi
	done
}

# Takes away each turn's mark this realm's stop and its resume left,
# and nothing else a name there opens with.
sweep() {
	for f in "$asking".* "$resuming".*; do
		case $f in
		"$asking".*) mark_of "$asking" "$f" ;;
		*) mark_of "$resuming" "$f" ;;
		esac
		if [ -n "$began" ]; then
			rm -f "$f" 2>/dev/null || :
		fi
	done
}

# A resume of a stop that never reached this machine has nothing to undo
# here, and letting its starts go would undo Joel's own refusal. It
# leaves its mark all the same where it can, as each resume that ends
# well does: each run of a stop is sent before its resume, so one that
# begins after its resume ran here came late, held up on the way, and
# nothing sent after it would let go what it refused: this realm's
# resume sent here again finds this mark and asks nothing, and a
# record put back is ended again only where a resume is sent here
# after. Such a stop does nothing:
# the record stays as its resume left it, or unwritten, and no start
# is refused. It ends as
# a failure of its own and says why, so whoever still listens, as where
# the mark isn't its resume's, is told nothing stopped here. The mark of
# a resume with nothing to undo is left as it can be: one that can't be
# written fails no resume, and none is synced, so a power loss may take
# it.
#
# A stop and its resume take turns here, each realm's apart. A run
# leaves a mark of its own while it runs, named for `sent`, and looks
# for the other's only once its own is there, so of two that run at
# once one at least sees the other. A resume that finds a mark of its
# stop's, sent less than `within` seconds from it, takes that stop to
# be running still: it ends as a failure of its own before it writes
# a record or asks anything, and is sent again in a minute, since
# starts let go under a stop still asking would be refused once that
# stop was answered, with nothing sent after that lets them go, and a
# record resumed under one not yet written would be put back
# standing. A stop that finds any mark of its resume's does nothing,
# as one that finds that resume's `resumed` mark: its resume was
# sent, whether it has ended, still runs or only waits its turn, its
# mark there for the moment it takes to say so. It looks twice: as
# it begins, before it notes its realms or writes its record, and
# once its starts are listed, before it reads whether any is
# refused, since a list may take as long as an ask does. Found at
# the second look, its resume leaves the stop refusing no start and
# keeping none. The record the stop wrote is written over by a
# resume that writes its own after it, then or when it is sent
# again; where its own came first, or it found none, the stop's is
# the record put back standing, said below.
#
# A mark is told by when its run was sent and by nothing of the shell
# that left it, since a run fenced into process numbers of its own
# could ask nothing of another's; the shell's number in its name only
# keeps two runs sent in one second from sharing a mark, and that
# only where their shells' numbers differ. So a stop's
# mark holds its turn until `within` seconds after that run was sent
# and no longer, whether its stop still asks or its killed shell left
# it: a resume waits that long, which for a stop sent before it is
# until its sender sends it again a minute on, and then goes ahead
# as each did before there were turns; one sent again sooner, as one
# typed twice or one whose sender couldn't keep when it is due,
# waits once more. A resume that ends well takes away
# what marks of either are left, as a stop come after it does nothing
# and a resume after it lets nothing go. A mark that can't be written
# fails no run, which then takes its turn unseen. The times are the
# sender's own, a stop and its resume being sent by the one machine;
# where its clock was set back between them, the stop's reads as the
# later, and is waited out as far the other way.
#
# Two things are left open. A stop that still asks `within` seconds
# after it was sent, as one held up on the way and begun that late
# does from its start, or one whose sender's clock reads the two that
# far apart, isn't waited for. A resume that then runs whole while it
# lists agents' starts is found at its second look. One that runs
# after that look and before its hold is answered has the starts it
# let go refused after it, and one that ends well having written its
# record, or found none, between the stop's first look and its
# record's landing has the stop's put back standing after it: nothing
# sent after lets those starts go, and the record is
# ended again only where a resume is sent here once more, as before
# there were turns. And
# the resume's mark is only where a resume ran: one mycelium says it
# never ran, after a stop it said it never ran either, isn't sent
# again, so that stop come late lands as before. One that only went
# unanswered is sent again each minute.
#
# A stop notes that it names its realms before its record lands, so no
# stop cut off between them reads as one made before stops noted
# theirs.
case ${act:?} in
resume)
	turn=$resuming
	other=$asking
	;;
*)
	turn=$asking
	other=$resuming
	;;
esac
turn="$turn.${sent:?}.$$"
trap 'rm -f "$turn" 2>/dev/null || :' EXIT
# Its own mark first and its look for the other's after: the other way
# round, two that began together could each look before either marked.
true 2>/dev/null >"$turn" || :
nearest "$other"
case $act in
resume)
	# Before the record is looked for: a stop that has marked its turn
	# may not have written it yet.
	if [ -n "$near" ] && [ "$near" -lt "${within:?}" ]; then
		echo "the stop was sent ${near}s from this resume and may still run here," \
			"so its resume waits its turn" >&2
		exit "${own:?}"
	fi
	if [ ! -e "$d/$file.json" ]; then
		true 2>/dev/null >"$resumed" || :
		sweep
		exit 0
	fi
	;;
*)
	if [ -e "$resumed" ]; then
		echo "the stop's resume ran here before it, so it stops nothing here" >&2
		exit "${own:?}"
	fi
	if [ -n "$near" ]; then
		echo "the stop's resume began here before it, so it stops nothing here" >&2
		exit "${own:?}"
	fi
	: >"$noted"
	;;
esac
# The record takes its place at once, so a stop holds however slow the
# disk is, which is slowest when agents write hardest. A sync of it and
# its folder is started then and left running, and as the script exits,
# well or not, one of the folder again, for the marks made in it since:
# a power loss once they are done leaves record and marks whole, where
# one before may still leave the record empty. Neither is waited for
# and neither holds anything of the script's open, so what is asked
# here is answered as soon as it is done. Where there is no sync, or it
# fails or is ended with the run, the stop is kept all the same and
# nothing is said: one that may not outlast a power loss holds, and
# none holds nothing. A script ended by a signal exits unseen under
# dash and busybox's sh, and so syncs no mark made since its record's
# sync began. A sync that takes no file's name syncs every disk, and
# none syncs the folder a machine's first stop made into the one above
# it. A shell that can't start one more process may end the script
# here, as it would where mycelium is asked.
printf '%s\n' "${record:?}" >"$d/$file.new"
mv "$d/$file.new" "$d/$file.json"
sync "$d/$file.json" "$d" >/dev/null 2>&1 </dev/null &
trap 'rm -f "$turn" 2>/dev/null || :
sync "$d" >/dev/null 2>&1 </dev/null &' EXIT

# The login's name only where id ends well: GNU's and busybox's, where
# it can't name the login, says its number in the name's place and
# fails. An id that says the number and ends well has it taken as a
# name: the profile it names, not being there, is passed over, and
# where no mycelium is then found nothing is said of id.
who=$(id -un 2>/dev/null) || who=
m=
for c in "$(command -v mycelium || true)" \
	"${who:+/etc/profiles/per-user/$who/bin/mycelium}" \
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
		if [ -n "$who" ]; then
			echo 'no mycelium here' >&2
		else
			echo 'no mycelium here, and id named no login whose profile to look in' >&2
		fi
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
# answer. Where it ends badly having said nothing there but blanks, how
# it ended is said for it. A failing mycelium ends the script with the script's own code,
# never mycelium's for a command it never ran.
#
# Both are heard as mycelium says them and kept in no file, which a run
# killed as it asks would leave behind. Its answer is heard on its own,
# and what it says on its error output apart from that, so nothing said
# there is read as the answer. What is kept of the two opens with a line
# of the script's own saying how mycelium ended, so nothing mycelium
# says is read as how it ended either: after that line comes the answer
# where it ended well, what it said on its error output dropped, and
# what it said there where it ended badly, its answer dropped unheard.
# A dot ends it, so the script's line keeps its end where nothing comes
# after it, sh dropping the line ends that end what it hears. Reading
# it costs each shell here no more than its length, however much
# mycelium says on either.
ask() {
	heard=$(
		{
			if e=$(
				{
					o=$("$m" starts "$@" 2>&3 3>&- 4>&-) || exit
					printf '0\n%s' "$o" >&4
				} 3>&1
			); then s=0; else s=$?; fi
			[ "$s" = 0 ] || printf '%s\n%s' "$s" "$e"
			printf .
		} 4>&1
	)
	heard=${heard%.}
	s=${heard%%"$nl"*}
	a=${heard#*"$nl"}
	if [ "$s" = 0 ]; then
		return
	fi
	case $a in
	*[![:space:]]*) printf '%s\n' "$a" >&2 ;;
	*) printf 'mycelium ended %s having said nothing on its error output\n' "$s" >&2 ;;
	esac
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
	# is asked again. Both marks together, the stop's own and the one
	# that keeps starts as refused before it, are what a script before
	# this one left where a stop ran here twice, as one whose plan
	# named this machine twice was: its second run found the starts its
	# first had refused, and kept them. They are let go. The same two
	# were left where its first run kept a refusal of Joel's and its
	# second's list said the starts stood open, let go since, or didn't
	# say. Only the last kept his refusal, and nothing here tells it
	# from the others.
	if [ -e "$resumed" ] ||
		{ [ ! -e "$stopped" ] && { [ -e "$kept" ] || [ -e "$noted" ]; }; }; then
		: >"$resumed"
		sweep
		exit 0
	fi
	found
	ask resume "$@"
	says false "$a"
	if [ "$said" = no ]; then
		untold "agents' starts weren't let go" "$a"
	fi
	: >"$resumed"
	sweep
	;;
*)
	# Starts refused before the stop are kept so through its resume. A
	# list's own complaint is dropped, since its failing is read as a
	# list that doesn't say, and starts that aren't said refused are
	# asked refused, which is harmless twice.
	#
	# A stop run here a second time, one run after the other, writes
	# neither mark beside the other. Where its own mark is there it
	# asked before, and starts it finds refused are taken as the ones it
	# asked refused then, as a single run's are whose list didn't say:
	# nothing is kept, and it ends well as it is. The mark is looked for
	# once the list has answered, so a run that began under another's
	# sees the mark of a hold its list shows. Where it kept starts as
	# refused before it and their list now says they stand open, they
	# were let go since, and what it refuses now is its own. Where that
	# list doesn't say, they stay kept: the hold is asked and no mark of
	# its own is written, so its resume leaves them refused. That is as
	# the stop found them unless they were let go since, which a list
	# that doesn't say can't show: the hold then lands as this stop's
	# own and outlasts its resume, untold. Writing its mark there would
	# instead let a refusal of Joel's go wherever a second list failed.
	found
	l=$("$m" starts list "$@" 2>/dev/null) || l=
	# The second look for its resume, once the list has answered and
	# before what it said is read. Its turn's mark is looked for
	# first, as at the first look: a resume that ends well leaves
	# `resumed` before it takes its turn's mark away, so one that
	# ends between the two is found by the second, where the other
	# way round neither would find it.
	nearest "$other"
	if [ -e "$resumed" ]; then
		echo "the stop's resume ran here while the stop did," \
			"so it refuses none here" >&2
		exit "${own:?}"
	fi
	if [ -n "$near" ]; then
		echo "the stop's resume began here while the stop ran," \
			"so it refuses none here" >&2
		exit "${own:?}"
	fi
	earlier=no
	if [ -e "$stopped" ]; then
		earlier=yes
	fi
	says true "$l"
	if [ "$said" = yes ]; then
		if [ "$earlier" = yes ]; then
			exit 0
		fi
		: >"$kept"
		exit 0
	fi
	says false "$l"
	if [ "$said" = yes ]; then
		rm -f "$kept"
	fi
	if [ ! -e "$kept" ]; then
		: >"$stopped"
	fi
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
	# says, the hold is kept and the stop told failed. A mark an earlier
	# run of this stop left stays where the list never said: that run's
	# hold may stand, and only its resume lets it go.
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
			if [ "$earlier" = yes ]; then
				untold "agents' starts weren't refused again, nor listed, so a resume asks" "$a"
			fi
			rm -f "$stopped"
			untold "agents' starts weren't refused, nor listed before, so a resume leaves them" "$a"
		fi
	fi
	untold "agents' starts weren't refused" "$a"
	;;
esac
