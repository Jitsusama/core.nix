/**
 * A session asked from outside to begin again on its own conversation.
 *
 * Only a new process takes a harness laid, a launcher's new word or a
 * provider setting read at a start. A room's seat begins again by
 * itself when its node lays another harness (the reload extension's
 * room.ts), and until 16 December nothing else could ask it to: that
 * day 51 sessions on seven machines were each told to run a line in
 * their own shell that named their hold's next start, parked it and
 * ended their pi. The line went round every check the seat's follower
 * makes. One session came back in another folder than its
 * conversation was made in, stood at pi's question of whether to fork
 * it with nobody at its terminal, and was gone 32 minutes; its two
 * background commands were cut.
 *
 * So the ask is an act of its own, `again`, in the session's steer
 * inbox (lib/mesh/steer.ts), which a cell may sign. The mesh takes it
 * there and hands it to the seat's follower, which weighs it as it
 * weighs a lay, by the same checks, and answers the cell that asked:
 * that it is leaving, with what it has out and which commands of its
 * own it stopped to go; that it waits, on what, and goes by itself
 * once that ends; or that it stays, for which
 * check, and what would satisfy it. The start that follows says it is
 * back, and how long it was away.
 *
 * The mesh and the follower live in extensions that may not import
 * each other, so they meet here. The follower leaves what takes an ask
 * in a session cell, and says each answer on pi's bus, where the mesh
 * hears it and sends it. Where no follower runs (off a room, in a
 * host, in a subagent, with following switched off) the cell is empty
 * and the mesh answers that itself.
 *
 * Every ask and answer is also written in the session's log, since
 * the answer that matters most is given by another process than the
 * one asked: the start that follows reads which asks it owes word of,
 * and a runtime made by a reload reads which still stand.
 */

import { type SessionRef, sessionCell } from "../../core/session/index.ts";
import { isRecord } from "../record.ts";

/** One ask that a session begin again. */
export interface BeginAgainAsk {
	/** Who asked, as the steer was signed: a cell's address, or the person. */
	readonly by: string;
	/** When it was asked, as its asker wrote it: an ISO time. */
	readonly at: string;
}

/** What a session answers an ask to begin again. */
export type BeginAgainSaid =
	/**
	 * It quits now, and its node starts it again; `out` is what the start
	 * takes up, and `stopped` the commands of its own it stopped to go.
	 */
	| {
			readonly is: "leaving";
			readonly session: string;
			readonly folder: string;
			readonly out?: string;
			readonly stopped?: readonly string[];
	  }
	/** Something that passes holds it; the ask stands, and it goes once that ends. */
	| { readonly is: "waits"; readonly why: string }
	/** A check that doesn't pass by itself refused; the ask is dropped. */
	| { readonly is: "stays"; readonly why: string; readonly mends?: string }
	/**
	 * It has begun again, its pi started at `since`: `awayMs` after it
	 * left for this ask, or, with none, for another cause after it was
	 * asked.
	 */
	| {
			readonly is: "began";
			readonly session: string;
			readonly folder: string;
			readonly since: string;
			readonly awayMs?: number;
	  };

/** What takes an ask to begin again: a room's seat's follower. */
export interface BeginAgain {
	/**
	 * Weigh `ask` by the follower's checks and answer it on the bus
	 * ({@link sayBeginAgain}), now and as it goes. An ask already taken
	 * is taken once.
	 */
	ask(ask: BeginAgainAsk): void;
}

const CELL = "agentic-harness.reload.begin-again";

function cellOf(ref?: SessionRef) {
	return sessionCell<BeginAgain>(CELL, ref);
}

/** Leave `takes` as what an ask to begin again reaches. */
export function offerBeginAgain(takes: BeginAgain, ref?: SessionRef): void {
	cellOf(ref).set(takes);
}

/** No follower takes an ask any more, as when it stops watching. */
export function withdrawBeginAgain(ref?: SessionRef): void {
	cellOf(ref).clear();
}

/** What takes an ask to begin again, where a follower left one. */
export function beginAgainOf(ref?: SessionRef): BeginAgain | undefined {
	return cellOf(ref).get();
}

/** Said on pi's bus for each answer, for the mesh to send its asker. */
const BEGIN_AGAIN_SAID = "session:begin-again-said:v1";

/** What pi's bus is to this file: somewhere to say and to hear. */
interface Bus {
	emit(channel: string, data: unknown): void;
	on(channel: string, handler: (data: unknown) => void): () => void;
}

/** Say on `bus` that `ask` is answered `said`. */
export function sayBeginAgain(
	bus: Pick<Bus, "emit">,
	ask: BeginAgainAsk,
	said: BeginAgainSaid,
): void {
	bus.emit(BEGIN_AGAIN_SAID, { ask, said });
}

/** Hear each answer said on `bus`. Returns a disposer. */
export function onBeginAgainSaid(
	bus: Pick<Bus, "on">,
	heard: (ask: BeginAgainAsk, said: BeginAgainSaid) => void,
): () => void {
	return bus.on(BEGIN_AGAIN_SAID, (data) => {
		if (!isRecord(data)) return;
		const ask = askOf(data.ask);
		if (ask === undefined || !isRecord(data.said)) return;
		// Said by this file's own caller, so its shape is the type's.
		heard(ask, data.said as BeginAgainSaid);
	});
}

function askOf(value: unknown): BeginAgainAsk | undefined {
	return isRecord(value) &&
		typeof value.by === "string" &&
		typeof value.at === "string"
		? { by: value.by, at: value.at }
		: undefined;
}

/** When this process began, in milliseconds: what tells it from the next. */
export function processBegan(): number {
	return Math.round(performance.timeOrigin);
}

/**
 * Whether a process that began at `began` began after `ask` was made:
 * it is then the start the ask wanted, whatever made it. An ask whose
 * time doesn't read is taken as made now.
 */
export function beganSince(ask: BeginAgainAsk, began: number): boolean {
	const asked = Date.parse(ask.at);
	return !Number.isNaN(asked) && asked < began;
}

/** The log entry each ask and each answer is written as. */
export const BEGIN_AGAIN_ENTRY = "begin-again";

/**
 * Where an ask stands in the log: `asked` as it is taken, then each
 * answer's own word. A quit that didn't hold is a wait, written after
 * the leaving it undoes.
 */
type Stands = "asked" | BeginAgainSaid["is"];

/** What stands of an ask until the session begins again or refuses. */
const OPEN: ReadonlySet<string> = new Set(["asked", "waits"]);

/**
 * What {@link BEGIN_AGAIN_ENTRY} holds for `ask` standing at `is`, as
 * the process begun at `runs` writes it at `now`; `why` is what held
 * or refused it.
 */
export function beginAgainNote(
	ask: BeginAgainAsk,
	is: Stands,
	runs: number,
	now: number,
	why?: string,
): Record<string, unknown> {
	return {
		by: ask.by,
		at: ask.at,
		is,
		runs,
		when: new Date(now).toISOString(),
		...(why === undefined ? {} : { why }),
	};
}

/** An ask as the log last has it. */
interface Noted {
	readonly ask: BeginAgainAsk;
	readonly is: string;
	/** The process that wrote where it stands. */
	readonly runs: number;
	/** When it was first taken, in milliseconds. */
	readonly heardAt: number;
	/** When where it stands was written, in milliseconds. */
	readonly when: number;
}

/** Each ask `branch` holds, as its newest entry leaves it, oldest ask first. */
function notedIn(branch: readonly unknown[]): Noted[] {
	const asks = new Map<string, Noted>();
	for (const entry of branch) {
		if (
			!isRecord(entry) ||
			entry.type !== "custom" ||
			entry.customType !== BEGIN_AGAIN_ENTRY ||
			!isRecord(entry.data)
		) {
			continue;
		}
		const { data } = entry;
		const ask = askOf(data);
		const when =
			typeof data.when === "string" ? Date.parse(data.when) : Number.NaN;
		if (
			ask === undefined ||
			typeof data.is !== "string" ||
			typeof data.runs !== "number" ||
			Number.isNaN(when)
		) {
			continue;
		}
		const key = `${ask.by}\n${ask.at}`;
		const heardAt = asks.get(key)?.heardAt ?? when;
		asks.set(key, { ask, is: data.is, runs: data.runs, heardAt, when });
	}
	return [...asks.values()];
}

/** An ask that still stands in the process that took it. */
export interface StandingAsk {
	readonly ask: BeginAgainAsk;
	/** When it was first taken, in milliseconds. */
	readonly heardAt: number;
}

/**
 * The asks in `branch` that the process begun at `runs` took and has
 * neither left for nor refused: what a runtime a reload made takes up
 * again, since the one that held them has gone.
 */
export function standingAsksIn(
	branch: readonly unknown[],
	runs: number,
): StandingAsk[] {
	return notedIn(branch)
		.filter((noted) => noted.runs === runs && OPEN.has(noted.is))
		.map(({ ask, heardAt }) => ({ ask, heardAt }));
}

/** An ask a start owes word of. */
export interface OwedAsk {
	readonly ask: BeginAgainAsk;
	/** When the process before left for it, where it did, in milliseconds. */
	readonly leftAt?: number;
}

/**
 * The asks in `branch` that another process than the one begun at
 * `runs` took and never saw through: one it left for, which this start
 * answers with how long it was away, and one that still stood as that
 * process ended for another cause, which this start answers all the
 * same, since it is the start the ask wanted.
 */
export function owedAsksIn(
	branch: readonly unknown[],
	runs: number,
): OwedAsk[] {
	return notedIn(branch)
		.filter(
			(noted) =>
				noted.runs !== runs && (noted.is === "leaving" || OPEN.has(noted.is)),
		)
		.map(({ ask, is, when }) =>
			is === "leaving" ? { ask, leftAt: when } : { ask },
		);
}

/**
 * When a process of `branch` left to begin again for an ask, at or
 * after `since`, oldest first, in milliseconds: what a count of such
 * leaves in a while is made of. A quit that didn't hold is among them,
 * since it cost the session the same checks and its asker the same
 * word.
 */
export function leftSince(branch: readonly unknown[], since: number): number[] {
	const left: number[] = [];
	for (const entry of branch) {
		if (
			!isRecord(entry) ||
			entry.type !== "custom" ||
			entry.customType !== BEGIN_AGAIN_ENTRY ||
			!isRecord(entry.data) ||
			entry.data.is !== "leaving" ||
			typeof entry.data.when !== "string"
		) {
			continue;
		}
		const when = Date.parse(entry.data.when);
		if (!Number.isNaN(when) && when >= since) left.push(when);
	}
	return left.sort((a, b) => a - b);
}

/** A time as an answer says it: to the second, in UTC. */
function clock(at: string): string {
	const read = Date.parse(at);
	return Number.isNaN(read)
		? at
		: `${new Date(read).toISOString().slice(0, 19)}Z`;
}

/** A sentence's end, where `text` has none of its own. */
function ended(text: string): string {
	return /[.!?]$/u.test(text) ? text : `${text}.`;
}

/**
 * What the asker of `ask` is told for `said`, as a clause that follows
 * the name of the session that says it: each answer names the ask, so
 * it reads alone, and a refusal ends with what would satisfy it.
 */
export function beginAgainWords(
	ask: BeginAgainAsk,
	said: BeginAgainSaid,
): string {
	const asked = `this session, which you asked at ${clock(ask.at)} to begin again,`;
	switch (said.is) {
		case "leaving": {
			const out =
				said.out === undefined
					? "Nothing of its own is out"
					: `What it has out goes on, and the start takes it up: ${said.out}`;
			const count = said.stopped?.length ?? 0;
			const stopped =
				count === 0
					? ""
					: ` It stopped ${count === 1 ? "one background command" : `${count} background commands`} of its own to go (${said.stopped?.join(", ")}), which no start carries; its start tells it which, and it lays again what it still needs.`;
			return `${asked} is beginning again now on its own conversation (${said.session}) in ${said.folder}: every check passed. ${ended(out)}${stopped} It says so once it is back, with the seconds it was away.`;
		}
		case "waits":
			return `${asked} begins again by itself, on its own conversation, once nothing would be lost, and stays for now: ${ended(said.why)} Nothing more is needed from you: it says so as it goes.`;
		case "stays": {
			const mends = said.mends === undefined ? "" : ` ${ended(said.mends)}`;
			return `${asked} stays as it was, and the ask is dropped: ${ended(said.why)}${mends}`;
		}
		case "began":
			return said.awayMs === undefined
				? `${asked} has begun again since, on its own conversation (${said.session}) in ${said.folder}: its pi started at ${clock(said.since)}. Nothing more is done for that ask.`
				: `${asked} began again on its own conversation (${said.session}) in ${said.folder} and is on the mesh again, ${Math.round(said.awayMs / 1000)} s after it left.`;
	}
}
