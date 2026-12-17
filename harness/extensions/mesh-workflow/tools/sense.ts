/**
 * mesh_sense: a cell saying what it wants word of from outside the
 * machine, dropping it, reading what the node's receptors sensed for
 * it, and waiting for word without looking again and again.
 *
 * What it wants is said in its presence (lib/mesh/sense.ts), which the
 * node reads; what was sensed is read from the node's tray
 * (lib/mesh/sensed.ts). A receptor's word starts no turn by itself
 * (HBZALA's ruling R6), so a cell that wants to be told asks to wait:
 * the wait runs as a background job, and the record that changed is
 * said as that job's own result.
 *
 * A wait first reads every record standing and says any the cell has
 * not read as it now stands, so a change written between a want and
 * its wait, or between two waits, is never lost. Only then does it ask
 * the node to wait, past the highest number standing, which is right
 * whatever became of the node's count: the count is one for every cell
 * and a change always takes the next. What the cell has read is kept
 * for each want by how its record stood (`markOf`), never as one
 * number, since the cell's highest record goes when it lowers that
 * want and the count begins again where a node lost what it held. A
 * record that says nothing yet (a want taken, nothing told) ends no
 * wait: it goes on under the same job until there is word or its time
 * passes. A wait that names no time waits on as each hour passes and
 * says nothing: such an end only woke a cell to wait again (13 December 2026).
 *
 * A node can keep the tray and not yet be able to wait on it: its
 * command then ends as where no node answers, though a plain read
 * beside it answers (J181AW, 5 December). A node that restarted
 * under the wait looks the same once, so a wait so ended is laid
 * again once the node answers (sense-cut.ts), and only two such ends
 * running, each at once, send it on by
 * reading every record again each quarter minute, as its first read
 * does and with nothing asked of the node that a plain read doesn't,
 * until one has changed and has word or its time passes, and says
 * that it read in the node's place. A read that fails among them is
 * a node busy or restarting, and ends the wait only after five
 * running. The next wait asks the node once more, since a node is
 * replaced under a session that lives on, and a node that was only
 * restarting as it was asked would otherwise be read for good.
 *
 * A wait reads the tray's records and nothing of the session that
 * began it, and names its cell by the address it had then, so it
 * outlives a reload that replaces the session's peer. A move carries
 * it as the time it ends at, its cell and what was read, and the
 * process that takes the session up waits on from there, as does the
 * pi a room's seat or a park watch starts again (restart-carries.ts).
 * A want its node takes anew there is word only where a unit holds
 * something other than the wait had read (sense-carried.ts).
 * A park and a host's restart carry only a bash call today, so a wait
 * keeps its session awake and is ended by a host's restart, as a watch
 * of a change's checks is; the node wakes no parked cell yet (J181AW,
 * 5 December).
 *
 * A cell's presence also holds the senses this harness says for its
 * own watches (lib/mesh/sense-watch.ts), each marked as a watch's:
 * a watch on a change's checks, or word of a change read twice. Those
 * are told by their own jobs. So this tool works on the senses the
 * conversation said alone: it lists and waits on those, a record of
 * a watch's sense ends no wait, and a watch's sense is not dropped
 * here. A line a watch holds becomes the conversation's own when it
 * says it, and then outlives the watch.
 */

import { startsAnew } from "../../../lib/internal/session/restart-carries.ts";
import type { CarriedWork, Job, JobCarry } from "../../../lib/jobs/index.ts";
import type { Taking } from "../../../lib/jobs/take-up.ts";
import {
	SENSE_WAIT_WORK,
	SENSES_MOST,
	type Sense,
	senseOf,
} from "../../../lib/mesh/sense.ts";
import {
	type HeldBackSaid,
	hearingHeldBack,
	heldBackWords,
	passedOver,
	READ_CHARS,
	type Sensed,
	sensedText,
	type Tray,
	type TrayAnswer,
	WAIT_CHARS,
	WAIT_MOST_SECONDS,
	waitHeldBack,
	wantHeldBack,
	wantOf,
} from "../../../lib/mesh/sensed.ts";
import { count } from "../../../lib/ui/count.ts";
import { type Answer, answer, type Local } from "./local.ts";
import {
	forget,
	ownIn,
	patientAtFirst,
	type Reading,
	readNow,
	type Seen,
	type Stood,
	seenIn,
	stoodIn,
	stoodOf,
} from "./sense-carried.ts";
import { AWAY_MS, cutWaits } from "./sense-cut.ts";
import {
	CHANGE_UNITS,
	judged,
	letPass,
	READ_AGAIN_MS,
} from "./sense-judged.ts";
import { refusedSaysRead, refusedWayOn } from "./sense-words.ts";

/** What mesh_sense is called with. */
export interface SenseParams {
	readonly action: "want" | "drop" | "read" | "wait";
	/** For want: the unit and its terms. For drop: the same, in place of an id. */
	readonly said?: string;
	/** For drop: the sense's id. */
	readonly id?: string;
	/** For wait: how long to wait for word; left out, until it comes. */
	readonly seconds?: number;
}

/** What one session's tool keeps between its calls. */
export interface SenseState extends HeldBackSaid, Reading {
	/** The wait under way, when one is. */
	waiting?: Job;
	/** End the wait under way now, said in the run that ends it. */
	end?: () => void;
	/**
	 * The ids of the senses the conversation said itself, as its last
	 * call found them: a wait tells of these alone. Unset, as for a wait
	 * a version before this carried in, every record is told.
	 */
	own?: ReadonlySet<string>;
	/**
	 * The ids of the wants whose own answers still wait for the node's
	 * word. A wait under way asks past their records, so a refusal is
	 * said once, at its want, and ends no wait on the others.
	 */
	judging?: Set<string>;
}

/** What a wait runs through: the tray, the session's state and the clock. */
export interface Waiting {
	readonly tray: Tray;
	readonly state: SenseState;
	readonly now?: () => Date;
	/** Let `ms` pass, or less once `signal` fires; a test passes none. */
	readonly pause?: (ms: number, signal: AbortSignal) => Promise<void>;
}

/** What the tool acts through, beside the cell's own peer. */
export interface Sensing extends Waiting {
	/**
	 * Hold a wait as a background job, named by `label` and carried by
	 * `carry` when its session moves; nothing where no job host is loaded.
	 */
	readonly hold?: (label: string, carry: JobCarry) => Job | undefined;
	/**
	 * Whether a watch of this harness still goes by the sense with this
	 * id; nothing where no watcher is asked, and none does.
	 */
	readonly watched?: (id: string) => boolean;
	/**
	 * How many seconds a want's answer waits for its node's word on it;
	 * 45 where none is said. A test of something else passes 0.
	 */
	readonly judgedWithin?: number;
}

/** A wait as a move, or a start again, writes it down. */
interface CarriedWait extends CarriedWork {
	readonly kind: typeof SENSE_WAIT_WORK;
	/** When it ends, or its hour does, in milliseconds since the epoch. */
	readonly until: number;
	/** Its cell named no time: it waits on past `until`, hour by hour. */
	readonly still?: true;
	/** The address of the cell that waits. */
	readonly cell: string;
	/** How each record it had read stood; none in work for another machine. */
	readonly seen?: Seen;
	/** What each unit of each want it had read held, which any node can say. */
	readonly stood?: Stood;
	/** The ids of the senses its conversation said itself. */
	readonly own?: readonly string[];
}

/**
 * The most times one wait asks the tray again after records that said
 * nothing, so a tray that keeps answering can't keep a job for good.
 */
const ASKS_MOST = 64;

/** The most reads running that may fail of a wait made by reading. */
const AWAY_MOST = 5;

/** The most reads one wait makes in a node's place: an hour's, and the failed ones. */
const READS_MOST =
	Math.ceil((WAIT_MOST_SECONDS * 1000) / READ_AGAIN_MS) + AWAY_MOST + 1;

/** What a wait that read in its node's place says beside what it came to. */
const READ_INSTEAD =
	" This machine's node keeps the tray and can't wait on it yet, so the tray was read every quarter minute in its place.";

/** What a cell does while no tray answers on its machine. */
const LOOK_YOURSELF =
	"Until one does, no word of it will come: read what it names yourself, as review_see checks with watch does for a change's checks.";

const refused = (text: string) => answer(`⊘ ${text}`);

const clock = (waiting: Waiting) => (waiting.now ?? (() => new Date()))();

/** The senses among `senses` the conversation said itself, not a watch. */
function ownOf(senses: readonly Sense[]): Sense[] {
	return senses.filter((one) => one.watch !== true);
}

/** Keep which senses are the conversation's own, as the cell now stands. */
function keepOwn(at: Local, state: SenseState): void {
	state.own = new Set(ownOf(at.peer.senses).map((one) => one.id));
}

/** The records among `records` of senses the conversation said itself. */
function ofOwn(state: SenseState, records: readonly Sensed[]): Sensed[] {
	const { own, judging } = state;
	return records.filter(
		(one) =>
			(own === undefined || own.has(one.want)) &&
			judging?.has(one.want) !== true,
	);
}

/** What is said of the senses a cell holds for this harness's own watches. */
function watchesHeld(
	senses: readonly Sense[],
	how = "each told by its own job",
): string {
	const watches = senses.length - ownOf(senses).length;
	return watches > 0
		? ` This harness holds ${count(watches, "more sense")} for watches of its own, ${how}.`
		: "";
}

/** Each sense the conversation holds, for an answer that names them. */
function held(senses: readonly Sense[]): string {
	const own = ownOf(senses);
	return `${
		own.length > 0
			? `This cell holds: ${own.map((one) => `${one.id} (${one.said})`).join("; ")}.`
			: "This cell wants word of nothing."
	}${watchesHeld(senses)}`;
}

/** Whether a wait of this session's is still under way. */
function underWay(state: SenseState): Job | undefined {
	return state.waiting !== undefined && !state.waiting.signal.aborted
		? state.waiting
		: undefined;
}

async function want(
	at: Local,
	params: SenseParams,
	sensing: Sensing,
	signal: AbortSignal | undefined,
): Promise<Answer> {
	if (params.said === undefined || params.said.trim() === "") {
		return refused(
			"Say what is wanted as a unit and its terms, such as changes/HOST/OWNER/NAME/NUMBER on=checks,state.",
		);
	}
	const line = params.said.trim().split(/\s+/u).join(" ");
	const watched = at.peer.senses.find(
		(one) => one.watch === true && one.said === line,
	);
	// A line a watch of this harness holds is taken as the conversation's
	// own under the id it has, so it stands once that watch ends.
	const made =
		watched === undefined
			? senseOf(params.said, clock(sensing), at.peer.senses)
			: {
					id: watched.id,
					kind: watched.kind,
					since: watched.since,
					said: line,
				};
	if (typeof made === "string") {
		// At the cap, some of what stands may be none the tool drops.
		const full = at.peer.senses.length >= SENSES_MOST;
		return refused(
			`Not wanted: ${made}.${full ? watchesHeld(at.peer.senses, "which this tool doesn't drop: each goes as its watch ends") : ""}`,
		);
	}
	at.peer.sense(made);
	keepOwn(at, sensing.state);
	const tray = await sensing.tray.read(undefined, signal);
	const said = `Wanted as ${made.id}: ${made.said}.`;
	if ("unanswered" in tray) {
		// Whether anything senses for it is what the cell most needs said:
		// told that word will come, it stops looking.
		return answer(
			tray.noTray
				? `${said} It stands in this cell's presence, but nothing on this machine senses for it yet: ${tray.unanswered}. ${LOOK_YOURSELF}`
				: `${said} It stands in this cell's presence, but the tray wasn't read: ${tray.unanswered}. So whether anything senses for it isn't known: read it with action read before leaving off looking yourself.`,
			{ sense: made, tray: false },
		);
	}
	const kept = wantHeldBack(tray, sensing.state);
	if (kept !== undefined) return answer(`${said}${kept}`, { sense: made });
	if (watched !== undefined) {
		// The node took it when its watch said it, and a wait under way
		// has asked past its record: said now, so no word of it is lost.
		const stood = tray.records.filter((one) => one.want === made.id);
		readNow(sensing.state, stood, true);
		return answer(
			`${said} A watch of this harness already held it, so it is this conversation's own from now and stands when that watch ends. As it stands:\n${sensedText([made], stood, READ_CHARS)}\nAction wait hands this session the word when it changes.`,
			{ sense: made, records: stood },
		);
	}
	// Its record is this answer's to say until the answer is made: a
	// wait under way wakes on the same record, and asks past it.
	sensing.state.judging ??= new Set();
	const { judging } = sensing.state;
	judging.add(made.id);
	try {
		const { record, unwaited } = await judged(sensing, made.id, tray, signal);
		if (record !== undefined && record.state !== "taken") {
			// Said here, at the want, and lowered: refused or ended, it is
			// told nothing more and would only count against what the cell
			// may hold.
			at.peer.unsense(made.id);
			keepOwn(at, sensing.state);
			const why = record.why ? `: ${record.why}` : "";
			const units = made.said.startsWith("changes/") ? ` ${CHANGE_UNITS}` : "";
			return refused(
				record.state === "refused"
					? `Not taken: the node refused ${made.said}${why}. Nothing is wanted of it now.${units}${refusedWayOn([record], at.peer.stewardedBy, " ")}`
					: `Not taken: the node has ended ${made.said}${why}, so it says no more of it. Nothing is wanted of it now.`,
			);
		}
		if (record !== undefined) {
			return answer(
				`${said} The node took it. Action wait hands this session the word when it changes, so look at nothing meanwhile.`,
				{ sense: made, records: [record] },
			);
		}
		const judgedNot =
			unwaited === undefined
				? "The node hasn't yet said whether it takes it, which action read shows"
				: `The node's word on it wasn't waited for (${unwaited}), so whether it takes it is what action read shows`;
		return answer(
			`${said} ${judgedNot}: a refusal would come as the first word of a wait. Action wait hands this session the word when it changes.`,
			{ sense: made },
		);
	} finally {
		judging.delete(made.id);
	}
}

function drop(at: Local, params: SenseParams, sensing: Sensing): Answer {
	const senses = at.peer.senses;
	const line = params.said?.trim().split(/\s+/u).join(" ");
	const named = senses.find(
		(one) => one.id === params.id || (line !== undefined && one.said === line),
	);
	if (named === undefined) {
		return refused(
			`No sense of this cell goes by ${params.id ?? params.said ?? "nothing named"}. ${held(senses)}`,
		);
	}
	if (named.watch === true) {
		return refused(
			`${named.id} (${named.said}) is held by a watch this harness runs for the session, and goes as that watch ends; where the watch runs as a job, stopping the job ends it. ${held(senses)}`,
		);
	}
	// A watch may go by a line the conversation holds: one it joined, or
	// one the conversation took from it. Lowered, that watch would hear
	// nothing more and not know, so the sense is given back to it.
	const handed = sensing.watched?.(named.id) === true;
	if (handed) at.peer.sense({ ...named, watch: true });
	else at.peer.unsense(named.id);
	const { state } = sensing;
	keepOwn(at, state);
	forget(state, named.id);
	// The node says no last word of a want its cell lowered, so a wait
	// left on nothing would run out its time and take a turn to say so.
	// Ended now, its end is said in this run instead.
	const ended = ownOf(at.peer.senses).length === 0 && underWay(state);
	if (ended) state.end?.();
	return answer(
		`Dropped ${named.id}: ${named.said}.${handed ? " A watch of this harness still goes by it, so it stands as that watch's until the watch ends." : ""} ${held(at.peer.senses)}${ended ? ` The wait under way as ${ended.id} ends with it.` : ""}`,
		{ dropped: named, ...(handed ? { handed: true } : {}) },
	);
}

async function read(
	at: Local,
	sensing: Sensing,
	signal: AbortSignal | undefined,
): Promise<Answer> {
	const senses = ownOf(at.peer.senses);
	const watches = watchesHeld(at.peer.senses);
	const beside = watches ? `\n\n${watches.trim()}` : "";
	if (senses.length === 0) {
		return answer(`${sensedText(senses, [], READ_CHARS)}${beside}`);
	}
	const tray = await sensing.tray.read(undefined, signal);
	if ("unanswered" in tray) {
		return answer(
			`${sensedText(senses, [], READ_CHARS)}\n\nThe tray wasn't read: ${tray.unanswered}.${tray.noTray ? ` ${LOOK_YOURSELF}` : ""}${beside}`,
			{ senses },
		);
	}
	const records = ofOwn(sensing.state, tray.records);
	readNow(sensing.state, records, true);
	const passed = passedOver(tray.passed ?? 0);
	return answer(
		`${sensedText(senses, records, READ_CHARS)}${passed ? `\n\n${passed.trim()}` : ""}${heldBackWords(tray, sensing.state)}${beside}${refusedWayOn(records, at.peer.stewardedBy)}`,
		{ senses, records },
	);
}

/** A wait under way, which a move can stop without saying anything. */
interface Armed {
	readonly ended: () => boolean;
	/** Stop it here, its job saying nothing: it has been handed on. */
	readonly stop: () => void;
}

/**
 * What a move carries of `at`'s wait ending at `until`, or standing
 * where it is `still`, written then with an hour's end from the move
 * for a version that knows no such wait; nothing once it ended. For
 * another machine, or a plain pi its park watch starts again, whose
 * node takes its senses anew, it carries no mark of the records read:
 * a node counts its records by numbers of its own. What each unit
 * held goes wherever the wait does, so the first word of a want newly
 * taken, how its unit stands, ends the wait there only where a unit
 * holds something else.
 */
function carryOf(
	at: Waiting,
	until: number,
	still: boolean,
	cell: string,
	under: () => Armed | undefined,
): JobCarry {
	const { state } = at;
	const work = (here: boolean) =>
		under()?.ended()
			? undefined
			: ({
					kind: SENSE_WAIT_WORK,
					until: still ? clock(at).getTime() + WAIT_MOST_SECONDS * 1000 : until,
					...(still ? { still } : {}),
					cell,
					...(here ? { seen: { ...state.seen } } : {}),
					...stoodOf(state),
					...(state.own ? { own: [...state.own] } : {}),
				} satisfies CarriedWait);
	return {
		what: () => work(!startsAnew()),
		handed: () => under()?.stop(),
		anywhere: () => work(false),
	};
}

/** What a wait says as its job's result. */
type Outcome = { summary: string; failed?: true };

/** What a wait says when the tray gave no answer to read. */
function unread(tray: {
	readonly unanswered: string;
	readonly noTray?: true;
}): Outcome {
	return {
		summary: `The wait for word of what this cell wants ended unread: ${tray.unanswered}.${tray.noTray ? ` ${LOOK_YOURSELF}` : " Its senses still stand; read them with mesh_sense read."}`,
		failed: true,
	};
}

/**
 * What a wait says of the records that have word, as outside data. The
 * word ends the wait, so it says how to be told of the next, before a
 * refused want's way on, which closes it (sense-found-by-words.test.ts).
 */
function wordOf(records: readonly Sensed[], passed: number): Outcome {
	return {
		summary: `Word of ${count(records.length, "sense")} this cell wanted:\n${sensedText(records.map(wantOf), records, WAIT_CHARS)}${passedOver(passed)}\n\nThis wait has ended; its senses still stand: wait again with mesh_sense to be told of the next word.${refusedSaysRead(records)}`,
	};
}

/** What a wait says when its time passed with nothing to say. */
function noWord(seconds: number, passed: number): Outcome {
	return {
		summary: `No word in ${seconds} seconds of what this cell wants. Its senses still stand: carry on, or wait again with mesh_sense; leave seconds out and the wait stands until word comes, its time passing starting no turn.${passedOver(passed)}`,
	};
}

/** What a wait under way runs by: its clock, its pause and its stop. */
interface Running {
	/** The seconds left of it. */
	readonly left: () => number;
	/** The seconds it was asked for. */
	readonly seconds: number;
	readonly pause: (ms: number, signal: AbortSignal) => Promise<void>;
	readonly signal: AbortSignal;
	/** Whether it named no time, and so reads on until there is word. */
	readonly still: boolean;
}

/**
 * Wait by reading, from a read `first` that answered beside a wait
 * the node refused: every record standing, a quarter minute apart,
 * saying the first the cell has not read as it now stands, until the
 * time passes. A read that fails is read again a minute on.
 */
async function wordByReading(
	waiting: Waiting,
	first: TrayAnswer,
	by: Running,
): Promise<Outcome | undefined> {
	const { tray, state } = waiting;
	const told = (outcome: Outcome): Outcome => ({
		...outcome,
		summary: `${outcome.summary}${READ_INSTEAD}`,
	});
	let read = first;
	let failed = 0;
	let passed = 0;
	for (let reads = 0; by.still || reads < READS_MOST; reads++) {
		if ("unanswered" in read) {
			failed++;
			if (failed > AWAY_MOST || by.left() < 1) return unread(read);
		} else {
			failed = 0;
			passed = read.passed ?? 0;
			const fresh = readNow(state, ofOwn(state, read.records), true);
			if (fresh.length > 0) return told(wordOf(fresh, passed));
			if (by.left() < 1) break;
		}
		await by.pause(
			Math.min(failed > 0 ? AWAY_MS : READ_AGAIN_MS, by.left() * 1000),
			by.signal,
		);
		if (by.signal.aborted) return undefined;
		read = await tray.read(undefined, by.signal);
		if (by.signal.aborted) return undefined;
	}
	return told(noWord(by.seconds, passed));
}

/**
 * Wait until `until` for word of what the cell wants, as the tray's
 * records say it, asking again past each record that said nothing;
 * nothing once `signal` fired. A wait that is `still` has no end: it
 * asks an hour at a time, and an hour passing says nothing.
 */
async function wordBy(
	waiting: Waiting,
	until: number,
	still: boolean,
	signal: AbortSignal,
): Promise<Outcome | undefined> {
	const { tray, state } = waiting;
	const pause = waiting.pause ?? letPass;
	const now = () => clock(waiting).getTime();
	const left = () =>
		still ? WAIT_MOST_SECONDS : Math.ceil((until - now()) / 1000);
	const seconds = Math.max(1, left());
	const standing = await tray.read(undefined, signal);
	if (signal.aborted) return undefined;
	if ("unanswered" in standing) return unread(standing);
	const first = waitHeldBack(standing, state);
	if (first !== undefined) return { summary: first };
	let passed = standing.passed ?? 0;
	const stood = ofOwn(state, standing.records);
	const fresh = readNow(state, stood, true);
	if (fresh.length > 0) return wordOf(fresh, passed);
	if (stood.length > 0 && stood.every((one) => one.state !== "taken")) {
		// Refused or ended, a want is told nothing more.
		return {
			summary: `Nothing this cell wants word of can change any more, so nothing is waited on: drop each, and say anew what is still wanted.\n${sensedText(stood.map(wantOf), stood, WAIT_CHARS)}${refusedSaysRead(stood)}`,
		};
	}
	let after = standing.last ?? 0;
	const cuts = cutWaits(tray);
	const by = { left, seconds, pause, signal, still };
	// Asks answered with records that say nothing of the cell's wants
	// are counted; one answered only with watches' records is not, since
	// those move as often as their changes do, and the wait's time and
	// the tray's own numbers bound it all the same.
	let spent = 0;
	while (spent < ASKS_MOST) {
		const from = now();
		const changed = await tray.wait(
			Math.min(Math.max(1, left()), WAIT_MOST_SECONDS),
			after,
			signal,
		);
		if (signal.aborted) return undefined;
		if ("unanswered" in changed) {
			if (!changed.noTray) return unread(changed);
			// The node stopped answering under the wait, as one restarting
			// does: the wait is laid again from what the node then holds.
			const back = await cuts.after(now() - from, by);
			if (back === undefined) return undefined;
			if ("gone" in back) return back.gone;
			if ("cantWait" in back) return wordByReading(waiting, back.cantWait, by);
			const held = ofOwn(state, back.stands.records);
			const word = readNow(state, held, true);
			if (word.length > 0) return wordOf(word, back.stands.passed ?? 0);
			after = back.stands.last ?? 0;
			continue;
		}
		cuts.answered();
		passed += changed.passed ?? 0;
		if (still && changed.last === undefined && changed.records.length === 0) {
			// A tray that says the hour passed before it did is asked again
			// a quarter minute on, never at once.
			const early = now() - from < WAIT_MOST_SECONDS * 1000;
			if (early) await pause(READ_AGAIN_MS, signal);
			if (signal.aborted) return undefined;
			continue;
		}
		// A record of a watch's sense is that watch's to tell: asked past.
		const records = ofOwn(state, changed.records);
		if (records.length > 0 || changed.records.length === 0) spent++;
		const word = readNow(state, records, false);
		if (word.length > 0) return wordOf(word, passed);
		// Nothing printed is the time passing, as the tray's command says.
		if (changed.last === undefined) return noWord(seconds, passed);
		if (changed.last <= after) {
			return {
				summary: `The wait ended on records the tray had already been asked past (${after}), so it can't be waited on as it stands. This cell's senses still stand; read them with mesh_sense read.`,
				failed: true,
			};
		}
		after = changed.last;
		if (left() < 1) return noWord(seconds, passed);
	}
	return {
		summary: `The tray answered ${ASKS_MOST} times with records that say nothing of what this cell wants, so the wait ended. Its senses still stand; read them with mesh_sense read.`,
		failed: true,
	};
}

/**
 * Wait under `job` until `until`, and on where the wait is `still`,
 * saying what the wait came to as the job's result; nothing is said
 * of a wait its job stopped, or one a move handed on.
 */
function arm(waiting: Waiting, job: Job, until: number, still: boolean): Armed {
	let ended = false;
	const handedOn = new AbortController();
	const signal = AbortSignal.any([job.signal, handedOn.signal]);
	const over = () => {
		ended = true;
		if (waiting.state.waiting === job) {
			waiting.state.waiting = undefined;
			waiting.state.end = undefined;
		}
	};
	const armed: Armed = {
		ended: () => ended,
		stop: () => {
			handedOn.abort();
			over();
		},
	};
	waiting.state.waiting = job;
	waiting.state.end = () => {
		armed.stop();
		job.finish({ summary: "The wait ended: its cell lowered what it wanted." });
	};
	const heard = hearingHeldBack(waiting.tray, waiting.state);
	wordBy({ ...waiting, tray: heard.tray }, until, still, signal)
		.catch(
			(error: unknown): Outcome => ({
				summary: `The wait for word of what this cell wants ended unread: ${error instanceof Error ? error.message : String(error)}.`,
				failed: true,
			}),
		)
		.then((outcome) => {
			const quiet = signal.aborted;
			over();
			if (!quiet && outcome) job.finish(heard.told(outcome));
		});
	return armed;
}

function wait(at: Local, params: SenseParams, sensing: Sensing): Answer {
	const senses = ownOf(at.peer.senses);
	if (senses.length === 0) {
		return answer(
			`This cell wants word of nothing from outside, so there is nothing to wait on. If it wanted something before this session started again, that didn't come with it: say it again with action want.${watchesHeld(at.peer.senses)}`,
		);
	}
	const still = params.seconds === undefined;
	const seconds = Math.floor(params.seconds ?? WAIT_MOST_SECONDS);
	if (!(seconds >= 1 && seconds <= WAIT_MOST_SECONDS)) {
		return refused(
			`A wait that names its time lasts 1 to ${WAIT_MOST_SECONDS} seconds; leave seconds out and it stands until word comes.`,
		);
	}
	const { state } = sensing;
	const already = underWay(state);
	if (already !== undefined) {
		return answer(
			`A wait is already under way as ${already.id}; its word arrives as a message of its own. It ends as it was asked to: to have this one, stop ${already.id} and wait again.`,
			{ job: already.id },
		);
	}
	const until = clock(sensing).getTime() + seconds * 1000;
	let armed: Armed | undefined;
	const job = sensing.hold?.(
		`word of ${count(senses.length, "sense")}`,
		carryOf(sensing, until, still, at.peer.signature, () => armed),
	);
	if (job === undefined) {
		return answer(
			"Nothing can hold a wait here, since no job host is loaded; read the tray again later with action read.",
		);
	}
	armed = arm(sensing, job, until, still);
	const what = `word of ${count(senses.length, "sense")}, as ${job.id}`;
	return answer(
		still
			? `Waiting for ${what}, until one changes. It arrives as a message of its own the moment one does, and nothing is said while none does; carry on, and look at nothing meanwhile.`
			: `Waiting up to ${seconds} seconds for ${what}. It arrives as a message of its own the moment one changes, or when the time passes; carry on, and look at nothing meanwhile.`,
		{ job: job.id },
	);
}

/** The cell a carried wait names as its own, or nothing when it names none. */
export function carriedCell(work: CarriedWork): string | undefined {
	return work.kind === SENSE_WAIT_WORK &&
		typeof work.cell === "string" &&
		work.cell !== ""
		? work.cell
		: undefined;
}

/**
 * Wait on, here, for the word a move carried a wait for, under the job
 * id it had and to the time it was to end, or the longest a wait may
 * last from now where the time written is later, and on past it where
 * it named no time, from what it had read; nothing when the work is
 * not a wait this version can read.
 */
export function takeUpWait(
	work: CarriedWork,
	waiting: Waiting,
): Taking | undefined {
	const cell = carriedCell(work);
	if (
		cell === undefined ||
		typeof work.until !== "number" ||
		!Number.isFinite(work.until)
	) {
		return undefined;
	}
	const until = Math.min(
		work.until,
		clock(waiting).getTime() + WAIT_MOST_SECONDS * 1000,
	);
	// What the wait itself had read, not what this process last kept for
	// whichever session it ran before.
	waiting.state.seen = seenIn(work.seen);
	waiting.state.stood = stoodIn(work.stood);
	waiting.state.own = ownIn(work.own);
	const still = work.still === true;
	let armed: Armed | undefined;
	return {
		carry: carryOf(waiting, until, still, cell, () => armed),
		start: (job) => {
			const tray = patientAtFirst(waiting);
			armed = arm({ ...waiting, tray }, job, until, still);
		},
	};
}

/** What mesh_sense does with `params`, for the cell at `at`. */
export async function sense(
	at: Local,
	params: SenseParams,
	sensing: Sensing,
	signal?: AbortSignal,
): Promise<Answer> {
	keepOwn(at, sensing.state);
	switch (params.action) {
		case "want":
			return want(at, params, sensing, signal);
		case "drop":
			return drop(at, params, sensing);
		case "read":
			return read(at, sensing, signal);
		case "wait":
			return wait(at, params, sensing);
	}
}
