/**
 * The senses a session said, kept in its log so they go where its log
 * goes.
 *
 * A sense stands in the session's presence (sense.ts), and a presence is
 * a file of the machine it runs on: a carry takes the session's log to
 * another machine and no presence with it, and the node it left lowers
 * whatever a session no longer running there said. So a carried session
 * arrived holding no sense, deaf to every change it had asked to be told
 * of, and nothing said so (KP0L6A, 9 December, read from source by
 * J181AW). A wait under way was carried as a job already, with what it
 * had read (tools/sense.ts), and so waited on a tray that held nothing
 * of it.
 *
 * So whenever the senses the conversation said differ from what the log
 * last kept, at a start as at each sense said or lowered, the log keeps
 * them with the machine they were said on and the session that said
 * them ({@link SENSES_KEPT}, {@link sensesKeeper}), and a start reads
 * the newest entry ({@link sensesCarriedIn}) as one of three:
 *
 * - carried: another machine kept it. The start takes its senses up as
 *   its own, none included: a session that lowered its last sense
 *   elsewhere holds none here, whatever an older presence here said.
 * - gone: this machine kept it, naming the session, and no presence of
 *   the session is left here. The start takes its senses up. Where a
 *   presence stands, it is what holds, as before: it is the newer
 *   word, and the start keeps it so the log says the same.
 * - unnamed: this machine kept it, naming no session, as every entry
 *   kept before they named theirs. The start takes none up and names
 *   those that don't stand here, a presence standing or not.
 *
 * A presence is gone from the machine a session runs on more often
 * than a carry happens. Where a node keeps the presences, it removes a
 * session's as its connection closes, and the session's log keeps what
 * it last said only as its runtime ends, for one start to take
 * (worker-presences.ts). So each of these started again holding no
 * sense, and its start kept that it held none over the only copy of
 * them:
 *
 * - a runtime killed with no shutdown, as an uncaught error or a kill
 *   nothing catches ends one, and a second such end after a kept
 *   presence was taken;
 * - a hosted conversation closed and opened again, or begun again in
 *   its host, whose presence goes with it on any machine (runs.ts);
 * - a session started again after its ended presence lapsed.
 *
 * The groups it had joined were read from its log by then
 * (heard-kept.ts), and this file reads an entry kept here as that one
 * does. So a sense now outlasts its session's end as its groups do:
 * the session holds it from its next start until it lowers it, and is
 * told so at each start that reads one from its log.
 *
 * An entry is its session's alone, as there: pi forks a session by
 * copying its log under a new id, and a fork runs beside the session
 * it was made from, so an entry naming another session than the one
 * that starts, or the one its log rolled over from, is no entry, here
 * or on another machine, and the fork keeps its own from its first
 * start. An entry naming none is read on another machine as before.
 * On the machine that kept it nothing tells a fork's log from its
 * session's, so it is no ground for taking senses up, and the session
 * is told which the entry holds so it can say them again. The cost: a
 * fork of such a log is told once of senses that were its parent's,
 * which the words say they may be.
 *
 * They are taken up at any age, as a conversation remembers asking
 * however long ago: a sense of a change long settled costs a lowering.
 * A watch's sense is never kept, since its watch is a job of the process
 * that said it and lowers it as that job ends.
 *
 * What moved while no presence said them is told by nobody: a node
 * lowers what a session no longer there said, and reads each anew as
 * it is said again. So the words a session is told say that a first
 * word of each is where it stands, and no move.
 *
 * What the node it left had sensed for the session and the session
 * never read stays there: this tells nothing of it.
 */

import { isRecord } from "../internal/record.ts";
import { count, verb } from "../ui/count.ts";
import { isKeptMachine, isSessionNamed, type StartedOn } from "./heard-kept.ts";
import { type Sense, sensesIn } from "./sense.ts";

/** The log entry that keeps the senses a session's conversation said. */
export const SENSES_KEPT = "mesh-senses-kept";

/** What a {@link SENSES_KEPT} entry holds. */
export interface KeptSenses {
	/** The senses the conversation said, a watch's left out. */
	readonly senses: readonly Sense[];
	/** When they were kept. */
	readonly at: string;
	/** The machine they were said on. */
	readonly machine: string;
	/**
	 * The session that kept them. None in an entry from before entries
	 * named one.
	 */
	readonly session?: string;
}

/** The senses a start reads from its log, and how it stands to them. */
export interface CarriedSenses {
	/** None where it lowered its last sense there. */
	readonly senses: readonly Sense[];
	/** The machine that kept them. */
	readonly machine: string;
	/**
	 * Carried from the machine that kept them; kept here by a presence
	 * since gone; or kept here in an entry that names no session.
	 */
	readonly from: "carried" | "gone" | "unnamed";
	/**
	 * How many lines the entry held that are among no senses read from
	 * it: no sense as one is said, a watch's, or past what a cell may
	 * hold. Absent where every line was read.
	 */
	readonly dropped?: number;
}

/** What a start knows of its session, as far as its senses go. */
export type SensesStartedOn = Pick<StartedOn, "session" | "previous" | "stood">;

/** What the log keeps of `senses` said on `machine` by `session`. */
export function sensesToKeep(
	senses: readonly Sense[],
	machine: string,
	session?: string,
	now: number = Date.now(),
): KeptSenses {
	return {
		senses: senses.filter((one) => one.watch !== true),
		at: new Date(now).toISOString(),
		machine,
		...(session === undefined ? {} : { session }),
	};
}

/**
 * What a session starting on `machine` reads from its log: the senses
 * the newest {@link SENSES_KEPT} entry among `entries` holds, none
 * among them, and how it stands to them. Nothing where the log keeps
 * none; where the newest names no machine a machine can be named, or
 * names another session than the one that starts or the one it rolled
 * over from; or where this machine kept it naming the session and a
 * presence of the session stood here, which then holds what stands.
 */
export function sensesCarriedIn(
	entries: readonly unknown[],
	machine: string,
	on: SensesStartedOn,
): CarriedSenses | undefined {
	const kept = newestKept(entries);
	if (kept === undefined || !mayBeOf(kept.session, on)) return undefined;
	const read = {
		senses: kept.senses,
		machine: kept.machine,
		...(kept.dropped === 0 ? {} : { dropped: kept.dropped }),
	};
	if (kept.machine !== machine) return { ...read, from: "carried" };
	// Whatever stands: a start that couldn't be told leaves a presence
	// and the entry, and the next has to tell what the first didn't.
	if (kept.session === undefined) return { ...read, from: "unnamed" };
	return on.stood ? undefined : { ...read, from: "gone" };
}

/**
 * Whether a start takes up the senses it read (`carried`), where it
 * otherwise only says them: an entry kept here that names no session
 * doesn't say whose they are.
 */
export function takesSensesUp(carried: CarriedSenses): boolean {
	return carried.from !== "unnamed";
}

/**
 * Whether an entry naming `session` may be the starting session's: it
 * names that one, the one its log rolled over from, or none.
 */
function mayBeOf(session: string | undefined, on: SensesStartedOn): boolean {
	return (
		session === undefined || session === on.session || session === on.previous
	);
}

/**
 * Keeps in the log, through `write`, the senses `session` on `machine`
 * holds each time it is handed them, unless the log's newest entry
 * among `entries` already keeps the same as said there by it: a
 * watch's sense going up or down, or a start holding what it kept,
 * writes nothing, nor does one holding none in a log that never kept
 * any. So over an entry naming another session or none, it keeps its
 * own at once, also where it holds none. `entries` is the branch the
 * session stands on, which is all a start reads: a session whose leaf
 * moves makes its keeper again over the branch it moved to.
 */
export function sensesKeeper(
	entries: readonly unknown[],
	machine: string,
	session: string,
	write: (kept: KeptSenses) => void,
): (senses: readonly Sense[]) => void {
	const newest = newestKept(entries);
	let last = newest
		? keyOf(newest.senses, newest.machine, newest.session)
		: keyOf([], machine, session);
	return (senses) => {
		const kept = sensesToKeep(senses, machine, session);
		const key = keyOf(kept.senses, machine, session);
		if (key === last) return;
		write(kept);
		last = key;
	};
}

function keyOf(
	senses: readonly Sense[],
	machine: string,
	session: string | undefined,
): string {
	return JSON.stringify([
		machine,
		session ?? null,
		senses.map(({ id, said }) => [id, said]),
	]);
}

/** What a {@link SENSES_KEPT} entry says, read to the grammar. */
interface Said {
	readonly senses: readonly Sense[];
	readonly machine: string;
	/** How many lines it held that are among none of `senses`. */
	readonly dropped: number;
	/** The session it names, where it names one. */
	readonly session?: string;
}

/**
 * What the newest {@link SENSES_KEPT} entry says: nothing where it
 * names no machine a machine can be named by, at a host name's length
 * at most since the session is told it, or names a session by anything
 * but a plain id.
 */
function newestKept(entries: readonly unknown[]): Said | undefined {
	for (let at = entries.length - 1; at >= 0; at--) {
		const entry = entries.at(at);
		if (
			isRecord(entry) &&
			entry.type === "custom" &&
			entry.customType === SENSES_KEPT
		) {
			const data = entry.data;
			if (!isRecord(data) || !isKeptMachine(data.machine)) return undefined;
			const senses = sensesIn(data.senses).filter((one) => one.watch !== true);
			const lines = Array.isArray(data.senses) ? data.senses.length : 0;
			const said = {
				senses,
				machine: data.machine,
				dropped: lines - senses.length,
			};
			if (data.session === undefined) return said;
			return isSessionNamed(data.session)
				? { ...said, session: data.session }
				: undefined;
		}
	}
	return undefined;
}

/**
 * What a session is told once of the senses its start read from its
 * log (`carried`), holding `held` after it: which stand again here,
 * or, where the entry names no session, which of them don't stand
 * here, none having been taken up. And that what moved meanwhile isn't
 * known, so a first word of each is where it stands and no move.
 * Every line the entry held is accounted for: those read are named,
 * and those that are no sense a cell may hold are counted as left
 * out. Nothing where there is none to tell of.
 */
export function carriedSaid(
	carried: CarriedSenses,
	held: readonly Sense[] = [],
): string | undefined {
	const told = takesSensesUp(carried)
		? carried.senses
		: carried.senses.filter(
				(one) => !held.some((other) => other.id === one.id),
			);
	const many = told.length;
	const dropped = carried.dropped ?? 0;
	const left =
		dropped === 0
			? ""
			: ` ${count(dropped, "line")} its log kept ${verb(dropped, "was", "were")} left out, as no sense is said so or more were kept than a cell may hold.`;
	if (many === 0) {
		if (dropped === 0) return undefined;
		const where =
			carried.from === "carried" ? `on ${carried.machine}` : "on this machine";
		return `This session's log last kept its senses ${where}, and none of them stands in its presence here.${left} mesh_sense read says what it holds.`;
	}
	const listed = told.map((one) => `${one.id}: ${one.said}`).join("\n");
	if (!takesSensesUp(carried)) {
		return `This session's log last kept its senses on this machine without naming the session that kept them, so none was taken up: a session forked from another starts with that one's log, and they may be that one's. Its log holds ${count(many, "sense")} that ${verb(many, "doesn't", "don't")} stand in its presence:\n${listed}\nmesh_sense want says one again, in the words after its id here, and its first word then says where what it names stands, not that it moved.${left}`;
	}
	const there = carried.from === "carried";
	const senses = many === 1 ? "sense" : `${many} senses`;
	const stand = `${verb(many, "stands", "stand")} again in its presence on this machine`;
	const opens = there
		? `This session was carried here from ${carried.machine}, and the ${senses} it said there ${stand}`
		: `This session's presence on this machine was gone when it started, so what its log last kept here was read, and the ${senses} it had said ${stand}`;
	return `${opens}:\n${listed}\nWhat changed while it ${there ? "was carried" : "had no presence"} isn't known here, so the first word of each says where it stands, not that it moved: read what it names yourself once. A unit this machine's node doesn't read is refused rather than held, and mesh_sense read says which and why.${left}`;
}
