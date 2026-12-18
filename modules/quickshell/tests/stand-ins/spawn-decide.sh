#!/usr/bin/env bash
# The harness's spawn-decide, for tests/sessions-spawn-decides.qml: each
# session id says how its decision goes, as the real one's outcomes are
# (2QZBX9, harness #1406). Each start is noted in $DECIDED, with the
# folder, the quest and the model it was given, and a terminate signal
# heard is noted there too, with when, in milliseconds since the epoch.
# Asked to --start a session on a quest (5KBYD7's start hosted, harness
# #1434), the quest says how it goes instead, and the start is noted with
# its folder. A quest named QEST-HELD-... is one a session holds already,
# which the decider says whatever else it is asked, as the real one does
# (harness/scripts/spawn-decide.ts): on `held <address> <machine>
# <session> <live|parked>`, a dash for what it can't say. Asked only who
# holds a quest (--holder), it says that line or nothing, and of QEST-OLD
# fails, as a decider older than the ask does, and of QEST-MUTE says
# nothing until it's ended; each such ask is noted too.
set -euo pipefail
: "${DECIDED:?the check names the file each decision is noted in}"

id="" model="" start="" holder=""
while [ $# -gt 0 ]; do
	case "$1" in
	--session-id) id="$2" && shift 2 ;;
	--model) model="$2" && shift 2 ;;
	--start) start=1 && shift ;;
	--holder) holder=1 && shift ;;
	*) shift ;;
	esac
done

# The line naming the session that holds the quest asked of, and none
# where nobody holds it.
quest=${QUEST_WORKFLOW_AUTOLOAD_ID:-}
holding=""
case "$quest" in
QEST-HELD-LIVE) holding="held LIVEAA skiff s-live live" ;;
QEST-HELD-AWAY) holding="held AWAYBB elsewhere s-away live" ;;
QEST-HELD-NAP) holding="held NAPPCC skiff s-nap parked" ;;
# One with a record and no presence, named by its session alone.
QEST-HELD-BARE) holding="held - - s-live live" ;;
# Two the shell lists no row of, the second on no machine it can say.
QEST-HELD-GONE) holding="held GONEEE lighthouse s-gone live" ;;
QEST-HELD-ADRIFT) holding="held GONEFF - s-adrift parked" ;;
*) ;;
esac

if [ -n "$holder" ]; then
	echo "asked who holds $quest" >>"$DECIDED"
	case "$quest" in
	QEST-OLD) exit 1 ;;
	QEST-MUTE)
		sleep infinity &
		mute=$!
		trap 'kill "$mute"; exit 143' TERM
		wait "$mute"
		;;
	*) ;;
	esac
	[ -n "$holding" ] || exit 3
	echo "$holding"
	exit 0
fi

# Each hosted start says it's opening first, as the real one does, so the
# shell waits on its answer however long it takes rather than racing
# decidesWithin into a window of its own.
if [ -n "$start" ]; then
	echo "started $quest in $PWD" >>"$DECIDED"
	if [ -n "$holding" ]; then
		echo "$holding"
		exit 0
	fi
	case "$quest" in
	QEST-HOSTED)
		echo "opening harbour-attended"
		echo "hosted harbour-attended s-begun"
		;;
	QEST-DOTTED)
		# An id no viewer's app id could carry.
		echo "opening harbour-attended"
		echo "hosted harbour-attended s.dotted"
		;;
	QEST-BADHOST)
		# A host's name mycelium couldn't be given.
		echo "opening harbour:attended"
		echo "hosted harbour:attended s-badhost"
		;;
	QEST-DASHID)
		# An id beginning with a dash, which mycelium's --session could
		# take for a flag.
		echo "opening harbour-attended"
		echo "hosted harbour-attended -s-x"
		;;
	QEST-DASHHOST)
		# A host beginning with a dash, which mycelium could take for a flag.
		echo "opening -harbour"
		echo "hosted -harbour s-y"
		;;
	QEST-LATE | QEST-LATER)
		# Two starts the host answers with one session, whose viewer niri
		# is slow to list.
		echo "opening harbour-attended"
		echo "hosted harbour-attended s-late"
		;;
	QEST-AGAIN)
		# QEST-HOSTED's session, started again once its viewer is listed.
		echo "opening harbour-attended"
		echo "hosted harbour-attended s-begun"
		;;
	QEST-AWAY)
		echo "quest-workflow.startHost is attended, but the host isn't listening"
		exit 3
		;;
	*) exit 3 ;;
	esac
	exit 0
fi

# Heard before it's noted as asked, so a signal that comes once the
# check reads the note always finds the trap.
staying=""
trap 'echo "ended $id at $(date +%s%3N)" >>"$DECIDED"; [ -z "$staying" ] || kill "$staying"
	exit 143' TERM
echo "asked $id in $PWD quest=${QUEST_WORKFLOW_AUTOLOAD_ID:-} model=$model" >>"$DECIDED"

case "$id" in
s-hosted)
	echo "opening harbour-background"
	echo "hosted harbour-background s-hosted"
	;;
s-stayed)
	echo "opening harbour-background"
	echo "the host is full"
	exit 3
	;;
s-slow)
	# Says nothing, as a decider that hangs would, until it's ended. bash
	# runs a trap the moment `wait` is signalled, so nothing it waits on
	# holds the note of its ending back.
	sleep infinity &
	staying=$!
	wait "$staying"
	;;
s-ran)
	# Says it's opening one, so the shell waits on its answer however long
	# it takes, then fails once the check lets it go, by the file beside
	# $DECIDED, as the node has told of its pi running here meanwhile.
	echo "opening harbour-background"
	until [ -e "$DECIDED.ran" ]; do sleep 0.1; done
	exit 1
	;;
*) exit 1 ;;
esac
