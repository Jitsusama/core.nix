/**
 * A room's seat follows the harness its node lays: when the node's
 * harness link leads to another harness than the one this pi runs, the
 * seat asks its node to start it again on its own conversation, between
 * runs, and quits as parked (see lib/internal/reload/laid.ts for why a
 * reload can't do it, and for the ask).
 *
 * It asks only where the room's launcher says it keeps a seat's
 * conversation across a start, since one started again anywhere else
 * opens an empty conversation; only where its record lies where that
 * start reads it, which one a carry brought does not (laid.ts's
 * `startMisses`); only where the folder it runs in still stands and
 * is the one it began in, since its node starts it again there
 * (`folderMisses`); only where the tree a sprout's seat runs in still
 * stands on its sprout's branch, since its room takes no other
 * (sprout-tree.ts's `treeMoved`); and only once nothing would be
 * lost: no run under way, no prompt open, no background job out that
 * its quit can't carry (restart-carries.ts's `lostAtStart`), no
 * reload waiting, no work being carried, and its person not at its
 * window in the last ten minutes. Only the seat itself follows: a pi
 * started from a seat's command is not its hold's program, and one
 * run from a tree runs no harness its node laid. An idle seat waits
 * its place in the spread the install's follower keeps, so a room's
 * seats start again one after another. A seat its node can't start
 * again keeps the code it runs, writes why once in its log and tells
 * its session.
 *
 * A start that came back on another harness than the one laid is not
 * asked for again: the entry it left names what was laid, and a seat
 * that finds the same still laid and still not running stays as it is,
 * or it would start again every look. A node paces a machine's seats
 * under a lay, and a seat it refuses so asks again in a minute or, the
 * lay stopped, no more until another harness is laid (its-turn.ts).
 *
 * An ordered carry can't wait out a seat's place in the spread, and a
 * seat on a harness its node left long ago may lack what its carry
 * meets. So the follower also answers an ask to start again now
 * (room-now.ts): past the bar a carry goes inside, by the same
 * checks, whatever its place, saying whether it is leaving or what
 * keeps it.
 *
 * A session that always has a command out is busy at every look: each
 * command's end starts a turn, and the turn lays the next command. So
 * the follower also answers the job workflow, which asks before it
 * says a result that would start a turn (restart-carries.ts's
 * `startsAhead`): by the same checks, whatever its place, it starts
 * again ahead of that turn. The result stays unsent, the quit writes it
 * in the log, and the start made again says it, so its turn runs on
 * the harness laid. Known wrong: a command that never ends, and two
 * that overlap for good, leave no such moment.
 *
 * A seat at rest that has made no run since its pi began leaves the
 * harness laid for an hour from when it was laid
 * (lib/internal/reload/rest.ts), so however many lays land an idle
 * seat starts again at most once an hour. One whose run has just
 * ended goes then, as ever, and no ask named here is a rest's to
 * hold: the carry's, the job workflow's or one from outside.
 *
 * And a cell, or the person, may ask a seat from outside to begin
 * again whatever harness is laid
 * (lib/internal/reload/begin-again.ts). That ask is weighed by the
 * same checks and started by the same steps, and each answer goes to
 * whoever asked (asked-again.ts). It alone waits on no command: the
 * seat stops each its session has out as it goes, and the pi it
 * starts tells its session which (stopped-said.ts).
 *
 * Long because the seat's one decision reads every hold and every miss
 * that would leave its start nothing to open, each before its node is
 * asked and again once it answers, and the two readings stay in step
 * only side by side.
 */

import { realpathSync } from "node:fs";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { hosted, sessionCell } from "../../lib/core/session/index.ts";
import { messageOf } from "../../lib/internal/carry/message.ts";
import { carryHoldsYet } from "../../lib/internal/carry/under-way.ts";
import {
	offerBeginAgain,
	processBegan,
	withdrawBeginAgain,
} from "../../lib/internal/reload/begin-again.ts";
import {
	askBegins,
	askedWithin,
} from "../../lib/internal/reload/begins-asked.ts";
import {
	BEGINS_ROADS,
	beginsElsewhere,
	beginsSaid,
} from "../../lib/internal/reload/begins-held.ts";
import {
	FOLLOW_ENV,
	SPREAD_MS,
	spreadOf,
	type Unwatch,
} from "../../lib/internal/reload/follow.ts";
import { lackedBy, runsLaid } from "../../lib/internal/reload/lacked.ts";
import {
	type AgainAnswer,
	againCommand,
	askAgain,
	BEGINS_CARRIED,
	type BeginsCarried,
	folderMisses,
	fromBeforeAgain,
	fromBeforeTree,
	KEEPS_SESSIONS,
	keepsUnsaid,
	LAID_HARNESS,
	laidElsewhere,
	startMisses,
	TAKES_TREE,
	takeBackAgain,
} from "../../lib/internal/reload/laid.ts";
import {
	launcherFile,
	launcherReadFrom,
	launcherSays,
} from "../../lib/internal/reload/launcher-says.ts";
import type { LayMark } from "../../lib/internal/reload/lay-mark.ts";
import type { Loaded } from "../../lib/internal/reload/loaded.ts";
import {
	lastReloadAt,
	linkLaidAt,
	REST_MS,
	ranSince,
	takesLaid,
} from "../../lib/internal/reload/rest.ts";
import { reloadSlot } from "../../lib/internal/reload/slot.ts";
import { treeMoved } from "../../lib/internal/reload/sprout-tree.ts";
import {
	offerStartAgain,
	withdrawStartAgain,
} from "../../lib/internal/reload/start-again.ts";
import { keepStartAsked } from "../../lib/internal/reload/start-asked.ts";
import { roomStartReads } from "../../lib/internal/reload/start-reads.ts";
import {
	heldByRun,
	jobsOut,
	whatHolds,
} from "../../lib/internal/session/free.ts";
import { moveWaiting } from "../../lib/internal/session/move-waiting.ts";
import {
	PARK_UNDONE,
	PARKED_EXIT,
	PARKING,
	RESTART_ASK,
	type RestartAsk,
	restartCommand,
} from "../../lib/internal/session/park.ts";
import { exitWith } from "../../lib/internal/session/parked-exit.ts";
import { NAMING_TAKEN_BACK } from "../../lib/internal/session/record-named.ts";
import { sitsInRemoved } from "../../lib/internal/session/remade-folder.ts";
import {
	answerStartsAhead,
	lostAtStart,
	type StoppedCall,
	startsAgainOn,
	stopForStart,
} from "../../lib/internal/session/restart-carries.ts";
import { logWritten } from "../../lib/internal/session/restart-checks.ts";
import { CALL_VARIABLE } from "../../lib/internal/shell/reap.ts";
import { findJobHost } from "../../lib/jobs/host.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";
import { type Asked, answersAsks, type Refused } from "./asked-again.ts";
import { LOADED } from "./code-said.ts";
import { type Follower, isSubagent, WAITING_ENTRY } from "./follow.ts";
import { HELD_MS } from "./held.ts";
import { turnUnder } from "./its-turn.ts";
import {
	askedMends,
	type Check,
	type Keeps,
	roadsOf,
	type Stands,
	telling,
	toldBefore,
} from "./kept-said.ts";
import { startsNow } from "./room-now.ts";
import { quitAsParked, startedFor } from "./room-quit.ts";
import { RESTARTING_ENTRY } from "./start-over.ts";
import { sayStoppedAndStayed } from "./stopped-said.ts";
import {
	type Onto,
	ontoStayed,
	sayAsATurn,
	TAKES_UNSAID,
} from "./tree-start.ts";

/** How often the seat reads its node's harness link. */
const LOOK_EVERY_MS = 30_000;

/**
 * How long a look keeps what the launcher's program answered of where
 * a carried seat's start begins: each ask starts that program. The
 * seat asks afresh as it goes, whatever a look kept.
 */
const BEGINS_KEPT_MS = 5 * 60_000;

/**
 * How long a seat stays after its person was last at its window
 * (Joel, 13 December 2026, of a session that went as he typed in it).
 */
export const AT_ITS_WINDOW_MS = 10 * 60_000;

/**
 * How long after a start ahead of a result was tried and didn't go the
 * next results are said unasked: a few of the job outbox's one-second
 * looks, so the result that try kept back is said at the next.
 */
const AHEAD_AGAIN_MS = 3_000;

/** The seat's one follower of its node's link, so a reload replaces it. */
const ROOM_CELL = "agentic-harness.reload.room-follower";

/** Stop this session's follower of its node's harness link. */
export function stopFollowingLaid(ctx: ExtensionContext): void {
	const cell = sessionCell<Unwatch>(ROOM_CELL, ctx);
	cell.get()?.();
	cell.clear();
}

/**
 * Why a seat at rest leaves the harness laid: written once for a lay
 * in its log, and told to nobody, since it passes by itself.
 */
export const RESTS =
	"another harness is laid, and it has made no run since its pi began, so it starts again on it once it has been laid an hour, or as its next run ends";

/** Why a seat whose runtime has gone stays, said to an ask of it. */
const GONE = "its runtime has gone";

/** Why a seat stays whose node knows no ask to start it again. */
const OLDER =
	"its node is from before a seat could ask to be started again and take that back";

/** A check that keeps a seat whatever it waits for, and what was read for it. */
interface Lasting {
	readonly check: Check;
	readonly why: string;
	/** What its log is given beside the reason. */
	readonly data: Record<string, unknown>;
	/** How the session itself can end the stay, where it can. */
	readonly roads?: string;
	/** What was read for the check, where an asker needs it to mend it. */
	readonly read?: string;
}

/** How one start is made, beside the harness it is made on. */
interface Start {
	readonly before?: () => void;
	readonly own?: boolean;
	readonly quiet?: boolean;
	readonly ahead?: boolean;
	readonly onto?: Onto;
	readonly askedBy?: readonly string[];
}

/** A room's seat following its node's link. */
export interface RoomFollower extends Follower {
	/** Whether it has ended this pi for its hold to start it again. */
	leaving(): boolean;
	/**
	 * Where it stands as the run under way ends: nothing where it runs
	 * the harness laid, else that harness, and what but the run itself
	 * keeps the seat from starting again on it, where something does.
	 */
	atRunsEnd(): Stands | undefined;
	/**
	 * Ask that it start again as the run under way ends, on the tree
	 * `asked` names or, where it names none, on the harness laid: why
	 * none will be made, or nothing where the ask waits for that end.
	 * One ask waits at a time, the last made.
	 */
	onto(asked: Onto): string | undefined;
	/** Drop an ask that waits, as a run stopped drops it: whether one did. */
	drop(): boolean;
}

/** What the follower takes from its room, each replaceable by a test. */
export interface RoomOptions {
	readonly env?: NodeJS.ProcessEnv;
	/** The node's harness link. */
	readonly link?: string;
	/**
	 * The file this machine lays of what its launcher says, read at
	 * each judgement; `env` says it only where no file is laid.
	 */
	readonly saysAt?: string;
	/**
	 * The folder a start made again reads its conversation from: pi's
	 * sessions folder itself, as a room's launcher names it.
	 */
	readonly startReads?: string;
	/** Whether the kernel names the folder this pi sits in removed. */
	readonly sitsRemoved?: () => boolean;
	/**
	 * Put the launcher's question of where a start made again begins a
	 * carried session, to the program the launcher asks.
	 */
	readonly asksBegins?: (session: string) => string | undefined;
	/** The folder the seat's hold was begun in, where its node said. */
	readonly heldIn?: string;
	/** When this process began, which tells its asks from an earlier one's. */
	readonly began?: number;
	readonly spreadMs?: number;
	/** How long a seat with no run since its pi began leaves a lay. */
	readonly restMs?: number;
	/** When this pi's code was loaded, which a seat's rest counts runs from. */
	readonly loadedAt?: number;
	/** When the node's link was last laid, by the link's own time. */
	readonly laidAt?: (link: string) => number | undefined;
	readonly lookMs?: number;
	/** How long a refusal that may pass holds off the next ask. */
	readonly heldMs?: number;
	readonly now?: () => number;
	/** The words this pi was started with, whose model flags a start keeps. */
	readonly args?: readonly string[];
	/** Ask the node to start the seat's hold again on a command. */
	readonly ask?: (
		socket: string,
		command: readonly string[],
	) => Promise<AgainAnswer>;
	/** Ask the node to take back what the seat's hold was named to start. */
	readonly takeBack?: (socket: string) => Promise<AgainAnswer>;
	/**
	 * Say that this pi exits as parked whatever ends it, while its node
	 * is asked; answers how to take that back.
	 */
	readonly arm?: () => () => void;
	/**
	 * End this pi as parked, for its hold to start the command named;
	 * `stayed` is called where the quit doesn't hold and it stays up.
	 */
	readonly quit?: (ctx: ExtensionContext, stayed: () => void) => void;
	/**
	 * Whether a run has started since the last one settled, by the run's
	 * own events: a run's end is taken at its word, whatever pi's idle
	 * flag says in that moment, and no later.
	 */
	readonly underWay?: () => boolean;
	/** Whether a prompt is open for the person. */
	readonly prompting?: () => boolean;
	/** When its person was last at its window: a key, a click, focus. */
	readonly presentAt?: () => number | undefined;
	/**
	 * Say something to the session itself, which reads it with its next
	 * turn and is started no turn by it; `details` go with it into the
	 * conversation, where a later runtime reads what was told.
	 */
	readonly tell?: (text: string, details: Record<string, unknown>) => void;
	/**
	 * Tells its session, as a turn, why a start it asked for wasn't
	 * made: it ended its run to be started again, and would wait on.
	 */
	readonly answer?: (text: string) => void;
}

/**
 * Follow the harness this room's node lays. Returns nothing where this
 * pi is no room's seat: off a room, in a host, in a subagent, started
 * from another pi's command, with no screen, or told not to follow.
 */
export function followLaid(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	running: () => Loaded,
	{
		env = process.env,
		link = LAID_HARNESS,
		saysAt = launcherFile(),
		startReads = roomStartReads(),
		sitsRemoved = sitsInRemoved,
		asksBegins = askBegins,
		heldIn,
		began = processBegan(),
		spreadMs = SPREAD_MS,
		restMs = REST_MS,
		loadedAt = LOADED,
		laidAt = linkLaidAt,
		lookMs = LOOK_EVERY_MS,
		heldMs = HELD_MS,
		now = Date.now,
		args = process.argv.slice(2),
		ask = askAgain,
		takeBack: takesBack = takeBackAgain,
		arm = () => exitWith(PARKED_EXIT),
		quit = quitAsParked,
		underWay = () => false,
		prompting = () => false,
		presentAt = () => undefined,
		tell = () => {},
		answer = (text) => sayAsATurn(pi, text),
	}: RoomOptions = {},
): RoomFollower | undefined {
	stopFollowingLaid(ctx);
	const socket = workerSocket(env);
	if (
		socket === undefined ||
		hosted() !== undefined ||
		!ctx.hasUI ||
		isSubagent(env) ||
		// A pi a seat's command started is not the program its hold runs:
		// its exit would reach the shell, and its ask would name the seat's
		// hold a conversation that isn't the seat's.
		env[CALL_VARIABLE] !== undefined ||
		env[FOLLOW_ENV]?.trim() === "off"
	) {
		return undefined;
	}
	const session = ctx.sessionManager.getSessionId();
	// A naming taken back takes with it the command that carries this
	// session's record on, which is then named again should it stay
	// (lib/internal/session/record-named.ts).
	const takeBack = async (asked: string): Promise<AgainAnswer> => {
		const back = await takesBack(asked);
		if (back.ok) pi.events.emit(NAMING_TAKEN_BACK, { session });
		return back;
	};
	// Only a launcher that says it begins a carried session's start
	// where it arrived is asked where; a look keeps its answer a while.
	// Whether it says so is read at each judgement, as each of its
	// words is: one laid since the session began may say another.
	const begins = (asks: BeginsCarried["asks"]): BeginsCarried | undefined =>
		launcherSays(BEGINS_CARRIED, env, saysAt) ? { session, asks } : undefined;
	const keptBegins = askedWithin(asksBegins, BEGINS_KEPT_MS, now);
	const lookBegins = () => begins(keptBegins);
	const place = spreadOf(session, spreadMs);
	// When this runtime first saw another harness laid, the start of an
	// idle seat's place in the spread.
	let heardAt: number | undefined;
	let heardFor: string | undefined;
	// When the first harness it lacks was laid, as its looks saw it.
	const lacked = lackedBy(() => laidAt(link));
	// When it asks next after a refusal, by its node's mark (its-turn.ts).
	const turn = turnUnder(now, heldMs);
	let asking = false;
	// This pi is on its way out.
	let done = false;
	let leaving = false;
	// The harness laid when its node proved to be from before a seat
	// could ask: not asked again for that one, and asked for the next,
	// since a node is laid again too.
	let olderFor: string | undefined;
	// Whether nothing this seat named stands at its node, by the node's
	// own word: not known before the first ask, and not so from a naming
	// the seat didn't leave by until the node has taken it back.
	let clear = false;
	// The asks from outside that it begin again, made below: read by the
	// steps that quit, which are written first.
	let asks: Asked | undefined;

	// Each reason is written once for a harness laid: a seat that stayed
	// through three lays on 11 December had written nothing of two of
	// them, and nobody reading its log or asking it could say which
	// harness it ran or why. The session is told each lasting reason
	// once for a lay and one passing hold, so a hold that came and went
	// never silences what the session itself must mend; and what an
	// earlier runtime told in this conversation is not told again.
	const said = new Set<string>();
	const told = new Set<string>();
	const sayLaid = (
		reason: string,
		data: Record<string, unknown> & { laid: string },
		keeps: Keeps,
	) => {
		const once = `${data.laid}\n${reason}`;
		if (said.has(once)) return;
		said.add(once);
		try {
			pi.appendEntry(WAITING_ENTRY, {
				reason,
				...data,
				at: new Date().toISOString(),
			});
			const { of, text } = telling(keeps, data.laid, running().root);
			const once = `${data.laid}\n${of}`;
			if (told.has(once)) return;
			told.add(once);
			if (toldBefore(ctx.sessionManager.getBranch(), data.laid, of)) return;
			tell(text, { laid: data.laid, of });
		} catch {
			// A stale runtime has no log to write to.
		}
	};

	// Whether its person may be at its window, which a start blanks
	// for half a minute: read at the seat's `own` moment alone, since an
	// ordered carry is their order and a run's end is not yet. Known
	// wrong: one they only watch goes after the bound all the same.
	const watched = (own: boolean): string | undefined => {
		const since = own ? now() - (presentAt() ?? Number.NaN) : Number.NaN;
		return since >= 0 && since < AT_ITS_WINDOW_MS
			? "its person was at its window in the last ten minutes"
			: undefined;
	};

	// What starting again now would lose, if anything: a run, a message
	// not yet read, a job out that its quit can't carry, a prompt open,
	// words typed, a reload waiting, work carried or moving. A run's end
	// is taken at its word where `settled`, and a run begun since is read
	// from the run's own events.
	// `afterRun` reads it as the run under way would leave it: the run
	// reads the messages that wait and answers the prompt it opened.
	// `ahead` reads it ahead of the results its job workflow holds
	// unsent, which the quit writes in the log: no loss, then.
	// `stops` reads it for a start that stops its commands: none is one.
	const held = (
		settled: boolean,
		afterRun = false,
		ahead = false,
		stops = false,
	): string | undefined =>
		whatHolds({
			agentIdle: afterRun || (!underWay() && (settled || ctx.isIdle())),
			pendingMessages: !afterRun && ctx.hasPendingMessages(),
			...lostAtStart(pi.events, session, ahead, stops),
			prompting: !afterRun && prompting(),
			typed: ctx.ui.getEditorText().trim() !== "",
		}) ??
		heldHere() ??
		heldElsewhere(session);

	// Asks its node to start it again and quits as parked, running
	// `before` just ahead of the quit; answers why it stays, where it does.
	// `quiet` is a start asked from outside: why it stays is answered to
	// whoever asked, and its session is told nothing of a harness laid.
	// `ahead` of results kept unsent, they are no loss at any of its looks.
	// `onto` is its session's own ask: the start names its tree, where it
	// has one, and the log carries the ask for the pi it starts to answer.
	// `askedBy` names who asked from outside: such a start waits on no
	// command, stops each its session has out just ahead of the quit, and
	// writes them in the log for the pi it starts to tell its session.
	// A run's end vouches for no look made here: each comes after its
	// node has answered, and a run asked for at that end, as a
	// compaction's resume is, has begun by then. pi puts a quit asked
	// under a run off to that run's end, so the seat would work on
	// through it, said parked (9EK21T, 17 December).
	const startAgain = async (
		laid: string,
		{
			before,
			own = true,
			quiet = false,
			ahead = false,
			onto,
			askedBy,
		}: Start = {},
	): Promise<string | undefined> => {
		asking = true;
		const sayWhy: typeof sayLaid = quiet ? () => {} : sayLaid;
		const stops = askedBy !== undefined;
		// What starting again now would lose, or whose eyes it would take.
		const keptBy = () => held(false, false, ahead, stops) ?? watched(own);
		let stopped: readonly StoppedCall[] = [];
		try {
			const sessionFile = ctx.sessionManager.getSessionFile();
			const unwritten = logWritten(sessionFile ?? "");
			if (sessionFile === undefined || unwritten !== undefined) {
				const unlogged = unwritten ?? "its conversation has no log yet";
				sayWhy(
					`another harness is laid, and ${unlogged}`,
					{ laid },
					{ why: unlogged, passing: true },
				);
				return unlogged;
			}
			const refused = (why: string, lay?: LayMark): string => {
				if (fromBeforeAgain(why)) {
					olderFor = laid;
					sayWhy(
						`another harness is laid, and ${OLDER}`,
						{ laid },
						{ why: OLDER },
					);
					return OLDER;
				}
				const wont = `its node wouldn't start it again: ${why}`;
				// A node from before a start could name a tree refuses that
				// start alone: one for a harness laid is asked as before.
				if (onto?.tree !== undefined && fromBeforeTree(why)) return wont;
				// Only a start that names no tree is paced, and so marked.
				const paced = onto?.tree === undefined ? lay : undefined;
				const keeps = turn.refused(laid, paced);
				sayWhy(`another harness is laid, and ${wont}`, { laid }, keeps);
				return wont;
			};
			// A naming can only be asked for where it can be taken back, so
			// the take-back is asked first: it tells a node that knows none,
			// and clears what an earlier ask of this seat's left standing.
			if (!clear) {
				const back = await takeBack(socket);
				if (!back.ok) return refused(back.why);
				clear = true;
				const holds = keptBy();
				if (holds !== undefined) return holds;
			}
			// The conversation is named by its id and the start keeps only its
			// model flags, not every word this pi was started with: a room's
			// launcher adds the harness, the session folder and the fence
			// itself, takes a session by a bare id alone and refuses any option
			// it doesn't name (9R6RA6's reading of pi-in-session, 5 December).
			const command = againCommand(
				session,
				restartCommand(session, args, "pi").slice(3),
				onto?.tree,
			);
			// Armed before the node is asked, not once it says Ok: pi catches
			// a TERM or a HUP and exits 0 by its own hand, which under a naming
			// would end the hold and its window, where the parked code starts
			// the command named (VTE40Q, 5 December).
			const disarm = arm();
			// Marked with it, for the job workflow: whichever quit exits
			// armed carries what is out, this seat's own or another hand's.
			const unmark = startsAgainOn(sessionFile);
			let granted: AgainAnswer & { ok: true };
			let goes = false;
			try {
				const answered = await ask(socket, command);
				if (!answered.ok) return refused(answered.why, answered.lay);
				granted = answered;
				clear = false;
				// What began while the node was asked goes on: the naming is
				// taken back, and the next look or the run's end asks again.
				const holds = keptBy();
				if (holds !== undefined) {
					clear = (await takeBack(socket)).ok;
					return holds;
				}
				// Asked afresh, last of all: what a look kept may be minutes
				// old, and a record laid since, or another program under the
				// launcher's name, would leave this quit with no start to
				// follow it.
				const afresh = begins(askedWithin(asksBegins, BEGINS_KEPT_MS, now));
				const misses = startMisses(sessionFile, startReads, afresh);
				if (misses !== undefined) {
					clear = (await takeBack(socket)).ok;
					turn.hold();
					sayWhy(
						`another harness is laid, and ${misses}, so it keeps the code it runs`,
						{ laid, lies: sessionFile, reads: startReads },
						{ why: misses },
					);
					return misses;
				}
				// And the folder that start begins in, which may have gone
				// while the node was asked.
				const runsIn = ctx.cwd;
				const nowhere = folderMisses(runsIn, { removed: sitsRemoved });
				if (nowhere !== undefined) {
					clear = (await takeBack(socket)).ok;
					turn.hold();
					sayWhy(
						`another harness is laid, and ${nowhere}, so it keeps the code it runs`,
						{ laid, folder: runsIn },
						{ why: nowhere },
					);
					return nowhere;
				}
				// And the tree, which a run may have moved to another branch
				// while the node was asked.
				const moved = treeMoved(runsIn, env, saysAt);
				if (moved !== undefined) {
					clear = (await takeBack(socket)).ok;
					turn.hold();
					sayWhy(
						`another harness is laid, and ${moved}, so it keeps the code it runs`,
						{ laid, folder: runsIn },
						{ why: moved, roads: roadsOf(moved) },
					);
					return moved;
				}
				// And what vouches for where that start begins: a tree that
				// went while the node was asked names nowhere.
				const elsewhere = beginsElsewhere(
					{
						folder: runsIn,
						record: sessionFile,
						reads: startReads,
						begins: afresh,
						heldIn,
					},
					env,
					saysAt,
				);
				if (elsewhere !== undefined) {
					clear = (await takeBack(socket)).ok;
					turn.hold();
					sayWhy(
						`another harness is laid, and ${elsewhere}, so it keeps the code it runs`,
						{ laid, folder: runsIn },
						{ why: elsewhere, roads: BEGINS_ROADS },
					);
					return elsewhere;
				}
				// Run last, with no wait between it and the quit, so no run can
				// begin on what it leaves for the start to find.
				try {
					before?.();
				} catch (error) {
					// The start would find nothing to take up, so it stays.
					clear = (await takeBack(socket)).ok;
					return `what its start was to find couldn't be left: ${messageOf(error)}`;
				}
				if (stops) stopped = stopForStart(pi.events, session);
				// Whoever asked it from outside is told it goes, and its log
				// says when, whichever of a lay or an ask it goes for.
				asks?.left(stopped);
				goes = true;
			} finally {
				// It stays up: a later quit is a quit, not a park.
				if (!goes) {
					disarm();
					unmark();
				}
			}
			done = true;
			pi.appendEntry(RESTARTING_ENTRY, {
				laid,
				from: running().root,
				held: granted.held,
				...(onto === undefined ? {} : { asked: onto }),
				...(stopped.length === 0 ? {} : { stopped, askedBy }),
				at: new Date().toISOString(),
			});
			// Said for the mesh, which then keeps the seat's talks for the
			// start to carry on with, as for a restart in place. Nothing
			// else answers it.
			const restart: RestartAsk = { session, sessionFile, restarting: true };
			pi.events.emit(RESTART_ASK, restart);
			// And as a park, which for these seconds it is, so its presence
			// says parked, not ended, to whatever lists it meanwhile. Its
			// node wakes its hold itself, so no wake file is said.
			pi.events.emit(PARKING, { session, addresses: [] });
			leaving = true;
			quit(ctx, () => {
				// The quit didn't hold: it is up after all, follows again later,
				// and a quit after this is a quit.
				unmark();
				done = false;
				leaving = false;
				restart.restarting = false;
				pi.events.emit(PARK_UNDONE, { session });
				asks?.stayed();
				turn.hold();
				void takeBack(socket).then((back) => {
					clear = back.ok;
				});
				try {
					pi.appendEntry(RESTARTING_ENTRY, {
						laid,
						stayed: true,
						at: new Date().toISOString(),
					});
					// What it stopped to go is stopped all the same.
					sayStoppedAndStayed(pi, answer, askedBy ?? [], stopped);
				} catch {
					// A stale runtime has no log to write to.
				}
			});
			return undefined;
		} catch {
			// A stale context belongs to a runtime that has gone.
			return GONE;
		} finally {
			asking = false;
		}
	};

	// The first check that keeps the seat whatever it waits for: read
	// alike for a harness laid and for an ask from outside, so neither
	// starts a seat the other would keep.
	const lasting = (): Lasting | undefined => {
		if (!launcherSays(KEEPS_SESSIONS, env, saysAt)) {
			return {
				check: "room",
				why: keepsUnsaid(launcherReadFrom(saysAt)),
				data: { says: saysAt },
			};
		}
		// One a carry brought, whose start made again would find no
		// conversation: it would quit and nothing would come back.
		// One with no record named yet is held for its log, as it goes.
		const lies = ctx.sessionManager.getSessionFile();
		const begun = lookBegins();
		const misses =
			lies === undefined ? undefined : startMisses(lies, startReads, begun);
		if (misses !== undefined) {
			return {
				check: "record",
				why: misses,
				data: { lies, reads: startReads },
			};
		}
		// One whose folder was removed under it, as a finished seat's
		// is: its node would have nowhere to start it again.
		const runsIn = ctx.cwd;
		const nowhere = folderMisses(runsIn, { removed: sitsRemoved });
		if (nowhere !== undefined) {
			return { check: "folder", why: nowhere, data: { folder: runsIn } };
		}
		// One a sprout started whose tree has left its sprout's branch:
		// its room would refuse to take the tree and begin outside it.
		const moved = treeMoved(runsIn, env, saysAt);
		if (moved !== undefined) {
			return {
				check: "tree",
				why: moved,
				data: { folder: runsIn },
				roads: roadsOf(moved),
			};
		}
		// One nothing vouches for: its start may begin in another
		// folder, at pi's own question, which nobody answers.
		const seat = {
			folder: runsIn,
			record: lies,
			reads: startReads,
			begins: begun,
			heldIn,
		};
		const elsewhere = beginsElsewhere(seat, env, saysAt);
		return elsewhere === undefined
			? undefined
			: {
					check: "begins",
					why: elsewhere,
					data: { folder: runsIn },
					roads: BEGINS_ROADS,
					read: beginsSaid(seat),
				};
	};

	// The harness laid, where it is another than this pi runs, and what
	// keeps the seat from starting again on it now, where something does.
	// `asked` is a question of where it would stand as the run under
	// way ends: it writes nothing, tells nothing and moves no clock.
	// `ahead` is read as `held` reads it.
	const judge = (
		settled: boolean,
		asked = false,
		own = !asked,
		ahead = false,
	): { laid?: string; why?: string } => {
		const laid = laidElsewhere(running().root, link);
		turn.names(laid ?? running().root);
		if (laid === undefined) {
			if (!asked) {
				heardAt = undefined;
				lacked.noneElsewhere(runsLaid(running().root, link));
			}
			return {};
		}
		if (!asked) lacked.lacksLaid(now());
		// Its place is counted from when it heard of this harness: one it
		// stayed through an earlier lay for would otherwise ask at once,
		// and every such seat of a room with it.
		if (!asked && (heardAt === undefined || heardFor !== laid)) {
			heardAt = now();
			heardFor = laid;
		}
		// Written once in its log and told to its session, and answered
		// to whoever asked.
		const keeps = (
			why: string,
			data: Record<string, unknown> = {},
			more: Omit<Keeps, "why"> = {},
		) => {
			if (!asked) {
				sayLaid(
					`another harness is laid, and ${why}, so it keeps the code it runs`,
					{ laid, ...data },
					{ why, ...more },
				);
			}
			return { laid, why };
		};
		if (olderFor === laid) return { laid, why: OLDER };
		try {
			const kept = lasting();
			if (kept !== undefined) {
				return keeps(
					kept.why,
					kept.data,
					kept.roads === undefined ? {} : { roads: kept.roads },
				);
			}
			if (startedFor(ctx.sessionManager.getBranch(), laid)) {
				const why =
					"it started again for the harness laid and still runs another";
				if (!asked) {
					sayLaid(
						`${why}, so it keeps the code it runs`,
						{ laid, runs: running().root },
						{ why },
					);
				}
				return { laid, why };
			}
			const holds = held(settled, asked, ahead) ?? watched(own);
			// A run under way is left unsaid: its own end asks again, and
			// every look of a working seat would otherwise write of it.
			if (holds !== undefined) {
				return heldByRun(holds)
					? { laid, why: holds }
					: keeps(holds, {}, { passing: true });
			}
		} catch {
			// A stale context belongs to a runtime that has gone.
			stop();
			return { laid, why: GONE };
		}
		// Not asked for a lay its node stopped, and asked again once a
		// refusal that may pass has had its time.
		const stopped = turn.stopped(laid);
		if (stopped !== undefined) return keeps(stopped.why, {}, stopped);
		const why = turn.heldOff();
		return why === undefined ? { laid } : { laid, why };
	};

	// Whether the seat, at rest, leaves the harness laid for now
	// (rest.ts): until it has made a run since its pi began, or since a
	// reload in place somebody asked of it, or the lay
	// it lacks is an hour old and its place in the spread past that, so a
	// room's idle seats don't all start again at the hour.
	const rests = (laid: string): boolean => {
		const at = now();
		const reloadedAt = lastReloadAt(ctx, loadedAt);
		const again = takesLaid(
			{
				laidAt: lacked.since() ?? at,
				reloadedAt,
				ranSince: ranSince(ctx, reloadedAt),
			},
			at - place,
			restMs,
		);
		if (again === "now") return false;
		// Said of the hour alone: its place past it is the spread's wait.
		const once = `${laid}\n${RESTS}`;
		if (at >= again || said.has(once)) return true;
		said.add(once);
		try {
			pi.appendEntry(WAITING_ENTRY, {
				reason: RESTS,
				laid,
				until: new Date(again + place).toISOString(),
				at: new Date(at).toISOString(),
			});
		} catch {
			// A stale runtime has no log to write to.
		}
		return true;
	};

	// The start its session asked for, on a tree of its own or back on
	// the harness laid, which waits for the run that asked to end. It is
	// the session's order, as an ordered carry is its person's, so no
	// window is waited for; and it is tried once, the session told why
	// where it stays, since it ended its run to be started again. It is
	// made `ahead` of a job's result, kept unsent from that run's end,
	// and away mode holds its send-back while it waits (start-asked.ts).
	const wanted = keepStartAsked<Onto>({
		underWay,
		leaving: () => leaving,
		stayed: (asked, why) => answer(ontoStayed(asked, why)),
		make: (asked) =>
			startAgain(asked.tree ?? laidNow(link) ?? running().root, {
				own: false,
				quiet: true,
				ahead: true,
				onto: asked,
			}),
	});
	const onto = (asked: Onto): string | undefined => {
		if (asked.tree !== undefined && !launcherSays(TAKES_TREE, env, saysAt)) {
			return TAKES_UNSAID;
		}
		const treeless = asked.tree === undefined;
		const kept = lasting() ?? (treeless ? turn.stopped(startsOn()) : undefined);
		if (kept !== undefined) return kept.why;
		wanted.ask(asked);
		return undefined;
	};

	const consider = (settled = false) => {
		// What was asked from outside goes first: it waits no place in a
		// spread, and a start it makes takes up a harness laid as well.
		asks?.consider(settled);
		if (asking || done) return;
		if (settled && wanted.runEnded()) return;
		// Kept, it is looked at again at the next look, or as the run ends.
		const { laid, why } = judge(settled);
		if (laid === undefined || why !== undefined) return;
		// A seat at rest leaves a lay until it has made a run or its hour
		// is up, and an idle one waits its place in the spread; one whose
		// run has just ended goes now, since runs end at their own times,
		// and so does one its node had wait its turn, which asked already.
		const placed = () => rests(laid) || (heardAt ?? now()) + place > now();
		if (!settled && !turn.waited(laid) && placed()) return;
		void startAgain(laid);
	};

	// An ask to start again now, as an ordered carry makes: past the
	// bar, whatever its place in the spread, by the same checks.
	const startNow = startsNow({
		leaving: () => leaving,
		busy: () => {
			if (asking) return "its node is being asked already";
			return done ? "it is on its way out" : undefined;
		},
		judge: () => judge(false, false, false),
		lag: () => lacked.lag(now()),
		go: (laid, before) => startAgain(laid, { before, own: false }),
	});

	// The job workflow's ask, as a result is free to go and would start
	// a turn: whether the session starts again ahead of it. Asked as each
	// command out ends, so the last to end finds nothing out that a quit
	// would lose, and the session goes now, as at a run's end. The
	// result is kept back while its node is asked and once it is on its
	// way out. A try that didn't go lets the results of the next looks
	// be said, or one would wait on a try made over and over. A start
	// its session asked for takes the moment too, from its run's end.
	let aheadStayedAt: number | undefined;
	const aheadOfResult = (): boolean => {
		if (asking || done || wanted.waits()) return true;
		const since = now() - (aheadStayedAt ?? Number.NaN);
		if (since >= 0 && since < AHEAD_AGAIN_MS) return false;
		const { laid, why } = judge(false, false, true, true);
		if (laid === undefined || why !== undefined) return false;
		const going = startAgain(laid, { ahead: true });
		void going.then((stayed) => {
			aheadStayedAt = stayed === undefined ? undefined : now();
		});
		return true;
	};

	// An ask from outside to begin again: weighed by the checks a lay
	// is, with no harness laid needed, and started by the same steps on
	// whatever its node's link leads to now.
	const refuses = (): Refused | undefined => {
		if (olderFor !== undefined && olderFor === startsOn()) {
			return { why: OLDER, mends: askedMends("node") };
		}
		const kept = lasting();
		if (kept === undefined) return turn.refuses(startsOn());
		return {
			why: kept.read === undefined ? kept.why : `${kept.why}: ${kept.read}`,
			mends: askedMends(kept.check),
		};
	};
	// The harness a start made now would run: the one laid, where it is
	// another, else the one this pi runs.
	const startsOn = () => laidElsewhere(running().root, link) ?? running().root;
	asks = answersAsks({
		pi,
		now,
		runs: began,
		branch: () => ctx.sessionManager.getBranch(),
		session,
		folder: () => ctx.cwd,
		refuses,
		holds: (settled, own) =>
			held(settled, false, false, true) ?? watched(own) ?? turn.heldOff(),
		go: (own, askedBy) => startAgain(startsOn(), { own, quiet: true, askedBy }),
		busy: () => asking || done,
		out: () => {
			const out = findJobHost(pi.events)?.running?.() ?? [];
			return out.length === 0 ? undefined : jobsOut(out);
		},
		gone: GONE,
	});

	const look = setInterval(() => consider(), lookMs);
	look.unref?.();
	const stop = () => clearInterval(look);
	const unanswer = answerStartsAhead(
		pi.events,
		(asked) => asked === session && aheadOfResult(),
	);
	// Stopped from outside, it answers no ask either. Only what this
	// follower left is withdrawn: off a room another's lies in the cell.
	sessionCell<Unwatch>(ROOM_CELL, ctx).set(() => {
		stop();
		unanswer();
		wanted.forget();
		withdrawStartAgain(ctx);
		withdrawBeginAgain(ctx);
	});
	offerStartAgain({ now: startNow }, ctx);
	offerBeginAgain({ ask: (ask) => asks?.ask(ask) }, ctx);
	consider();
	const atRunsEnd = (): Stands | undefined => {
		const { laid, why } = judge(false, true);
		if (laid === undefined) return undefined;
		return why === undefined ? { laid } : { laid, why };
	};
	return {
		consider,
		leaving: () => leaving,
		atRunsEnd,
		onto,
		drop: wanted.drop,
	};
}

/** The harness the node's `link` leads to now, where it leads to one. */
function laidNow(link: string): string | undefined {
	try {
		return realpathSync(link);
	} catch {
		// No link, or one that leads nowhere: nothing is laid.
		return undefined;
	}
}

/** What this process is in the middle of that a new one wouldn't carry. */
function heldHere(): string | undefined {
	const slot = reloadSlot();
	if (slot.request !== undefined) return "a reload waits";
	return slot.rolling ? "its log is rolling over" : undefined;
}

/** What holds a session's work outside this process, if anything does. */
function heldElsewhere(session: string): string | undefined {
	const carrying = carryHoldsYet(session);
	if (carrying !== undefined) return `its work is being carried to ${carrying}`;
	const moving = moveWaiting(session);
	return moving === undefined ? undefined : `a move to ${moving} waits`;
}
