/**
 * mesh_end on a session's own address: a cell ending itself with its
 * work unfinished, on signs it read itself (lib/mesh/own-flow.ts).
 *
 * Nothing here ends another session, and nothing orders this one: it
 * calls the tool. What the call does before the close is what a cell
 * owes the work it leaves (lib/mesh/remains.ts), in this order, and a
 * call that can't do a step ends nothing:
 *
 * - the person has their say first, once, from one row, where the
 *   quest's record says the work was theirs and nothing it holds is
 *   known to have reached them. The session waits on the row;
 * - its remains go as one question to the cells live on its mission,
 *   three at most, and it waits on one answer: a cell takes them up,
 *   or says it should carry on, which the session then says here;
 * - with no cell live on its mission, or none answering in two hours,
 *   they go to the network as a need, and it ends in the same call;
 * - it keeps the line of its end in the machine's fallow record, writes
 *   who holds its remains in its quest's Journey, and closes once its
 *   turn is over.
 *
 * A session on no quest holds nothing a record names, so it closes at
 * once, as it did before 16 December 2026.
 */

import { dirname } from "node:path";
import { stateDir } from "../../../lib/internal/paths.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { questRecordFor } from "../../../lib/internal/quest/workspace/record-of.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	flowFolder,
	keepFlow,
	questGroupIn,
	webOf,
} from "../../../lib/mesh/own-flow.ts";
import type { OwnReading } from "../../../lib/mesh/own-reading.ts";
import { ownLeft, ownRecordCounted } from "../../../lib/mesh/own-record.ts";
import {
	dropRemains,
	endLine,
	hisSayFirst,
	keepRemains,
	keepRowLaid,
	MOST_PUT_TO,
	ownLines,
	type Remains,
	type RemainsKept,
	remainsKept,
	remainsSaid,
	rowLaid,
	takenBy,
	UNTAKEN_AFTER_MS,
} from "../../../lib/mesh/remains.ts";
import { starterOf } from "../../../lib/mesh/started-by.ts";
import { waitingFolder, waitingOf } from "../../../lib/mesh/waiting.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { sayToDos, waitOnPerson } from "../wait.ts";
import { waitTold } from "./ask.ts";
import type { Local } from "./local.ts";
import { type SendDetails, send } from "./send.ts";

/** What a session says of its own end, beside its address. */
export interface OwnEndParams {
	/** What it learnt that no record says, in its own words. */
	readonly learnt?: readonly string[];
	/** What it leaves undone and where each stands, in its own words. */
	readonly undone?: readonly string[];
	/** What the person asked for that is not delivered, for their row. */
	readonly undelivered?: string;
	/** Its web said to carry on: forget the remains it put. */
	readonly carryOn?: boolean;
}

/**
 * Where a message a session put went; or that it was a need the
 * network counted and no live cell works on (`lost`); or why it did
 * not go at all.
 */
export type Put =
	| { readonly id: string; readonly reached: readonly string[] }
	| { readonly lost: string }
	| { readonly unsent: string };

/** What a session's own end reads and does, as its tool gives it. */
export interface OwnEnding {
	readonly session: string;
	/** The address it signs with. */
	readonly cell: string;
	/** Every address it answers to. */
	readonly addresses: readonly string[];
	/** The quest it is on, where it is on one. */
	readonly quest: string | undefined;
	/** Its own record, as its reading counts it. */
	readonly reading: OwnReading;
	/** What its quest holds open, by kind. */
	readonly open: Remains["open"];
	/** The cells live on its mission, nearest first, by address. */
	readonly web: readonly string[];
	/** The folder of the machine's fallow record. */
	readonly dir: string;
	now(): number;
	/** The mesh's messages sent from `since`, in milliseconds, on. */
	messagesSince(since: number): readonly Message[];
	/** Put `text` to cells by address as a question, or to the network as a need. */
	put(to: readonly string[] | "need", text: string): Promise<Put>;
	/** The one row the person has their say from. */
	readonly row: {
		/** Whether it still waits on them. */
		waits(): boolean;
		/** Lay it, saying what is `undelivered`; whether it was kept, and what to tell. */
		lay(
			undelivered: string,
		): Promise<{ readonly kept: boolean; readonly said: string }>;
		/** Take it back, where the session carries on. */
		settle(): void;
	};
	/** Add a line to its quest's Journey; whether it was written. */
	journal(line: string): boolean;
	/** Close this session once its turn is over, saying who asked. */
	close(by: string): void;
}

/** Addresses said as a phrase: «A», «A and B», «A, B and C». */
function named(addresses: readonly string[]): string {
	if (addresses.length <= 1) return addresses[0] ?? "nobody";
	return `${addresses.slice(0, -1).join(", ")} and ${addresses.at(-1)}`;
}

/** A time as the hour and minute of its UTC day, as «08:00Z». */
const clock = (at: number) => `${new Date(at).toISOString().slice(11, 16)}Z`;

/** The session's remains as its record and its own words hold them. */
function remainsOf(own: OwnEnding, params: OwnEndParams): Remains {
	return {
		cell: own.cell,
		...(own.quest === undefined ? {} : { quest: own.quest }),
		...(own.open === undefined ? {} : { open: own.open }),
		learnt: params.learnt ?? [],
		undone: params.undone ?? [],
	};
}

/**
 * Whether the person still has their say to come, and what the call
 * answers while they do: nothing once they had it or it is not theirs
 * to have.
 */
async function hisSayWaits(
	own: OwnEnding,
	params: OwnEndParams,
): Promise<string | undefined> {
	if (!hisSayFirst(own.reading, own.web.length)) return undefined;
	const laid = rowLaid(own.dir, own.session);
	if (laid !== undefined) {
		return own.row.waits()
			? `Nothing ended: the row laid for the person's say at ${clock(Date.parse(laid))} still waits on the person, and it holds this session. Ask them nothing more; end the turn, and call mesh_end again once they have settled it.`
			: undefined;
	}
	const undelivered = params.undelivered?.trim() ?? "";
	if (undelivered === "") {
		return "Nothing ended: this quest's record says the person asked for its work, and nothing it holds is known to have reached them, so they have their say first, once, from one row. Call mesh_end again with `undelivered` saying in plain words they can read cold what they asked for that is not delivered and what ending now leaves undone; it is laid as that row, and this session waits on it.";
	}
	const row = await own.row.lay(undelivered);
	if (!row.kept) {
		return `Nothing ended: the row for the person's say could not be kept (${row.said}), and nothing of theirs is closed without it.`;
	}
	keepRowLaid(own.dir, own.session, new Date(own.now()).toISOString());
	return `Nothing ended: the person has their say first, and one row for it is laid. ${row.said} It holds this session: ask them nothing more, end the turn, and call mesh_end again once they have settled it.`;
}

/** What became of putting a session's remains, as the call goes on from it. */
type Went =
	| { readonly waits: string }
	| {
			readonly kept: RemainsKept | undefined;
			/** The cell that answered them. */
			readonly taker?: string;
			/** The cells of its web they were put to that never answered. */
			readonly silent?: readonly string[];
	  };

/**
 * Put the session's remains to the network as a need, the cells of
 * its web in `silent` having answered nothing.
 */
async function putAsNeed(
	own: OwnEnding,
	params: OwnEndParams,
	silent: readonly string[] = [],
): Promise<Went> {
	const put = await own.put("need", remainsSaid(remainsOf(own, params)));
	if ("unsent" in put) {
		return {
			waits: `Nothing ended: its remains could not be put to the network as a need (${put.unsent}), and it does not go before they are.`,
		};
	}
	// A need the network counted and found no cell for is put all the
	// same: it names no message, and the quest's Journey holds the rest.
	const went =
		"lost" in put ? { id: "", to: [] } : { id: put.id, to: put.reached };
	return {
		kept: { ...went, at: new Date(own.now()).toISOString(), by: "need" },
		silent,
	};
}

/** Where a session's remains went, said in a sentence of its end. */
function whereSaid(went: Exclude<Went, { waits: string }>): string {
	const { kept, taker, silent = [] } = went;
	if (kept === undefined) return "It is on no quest, so it left no remains.";
	const id = `[${kept.id.slice(-8)}]`;
	if (taker !== undefined) {
		return `${taker} answered its remains ${id} and holds them.`;
	}
	const left = "its quest stands open with them in its Journey";
	const why =
		silent.length > 0
			? `Its remains were put to ${named(silent)}, and none answered in two hours`
			: "Its record names no cell that is live on its mission";
	if (kept.id === "") {
		return `${why}, so they were put to the network as a need, which it counted and no live cell works on; ${left}.`;
	}
	const reached =
		kept.to.length > 0
			? `which reached ${named(kept.to)}`
			: `which no cell has taken; ${left}`;
	return `${why}, so they went to the network as a need ${id}, ${reached}.`;
}

/**
 * Put the session's remains where they go, or read who took up those
 * it put before: what the call answers while it waits, or what it
 * kept and who took them once it may end.
 */
async function remainsGone(
	own: OwnEnding,
	params: OwnEndParams,
): Promise<Went> {
	const before = remainsKept(own.dir, own.session);
	if (before !== undefined) {
		const taker = takenBy(
			own.messagesSince(Date.parse(before.at)),
			before,
			own.addresses,
		);
		if (taker !== undefined) return { kept: before, taker };
		const until = Date.parse(before.at) + UNTAKEN_AFTER_MS;
		if (own.now() < until) {
			return {
				waits: `Nothing ended: no cell has answered its remains [${before.id.slice(-8)}], put to ${named(before.to)} at ${clock(Date.parse(before.at))}. It waits on one answer until ${clock(until)}; call mesh_end again once one comes, or after that time, when they go to the network as a need and it ends.`,
			};
		}
		return putAsNeed(own, params, before.to);
	}
	if (own.web.length === 0) return putAsNeed(own, params);
	const to = own.web.slice(0, MOST_PUT_TO);
	const put = await own.put(to, remainsSaid(remainsOf(own, params)));
	if (!("id" in put)) {
		return {
			waits: `Nothing ended: its remains could not be put to ${named(to)} (${"lost" in put ? put.lost : put.unsent}), and it does not go before they are.`,
		};
	}
	const kept: RemainsKept = {
		id: put.id,
		to: put.reached,
		at: new Date(own.now()).toISOString(),
		by: "web",
	};
	if (!keepRemains(own.dir, own.session, kept)) {
		return {
			waits: `Nothing ended: its remains went to ${named(put.reached)} as [${put.id.slice(-8)}], but that they did could not be kept on this machine, so a later call could not tell who took them. Answer from what this session holds once one of them answers.`,
		};
	}
	return {
		waits: `Nothing ended yet: its remains are put to ${named(put.reached)}, the cells live on its mission, as one question [${put.id.slice(-8)}]. End the turn. Once one of them answers, call mesh_end on its own address again: it ends then. If the answer says to carry on, call it with carryOn instead and do so. With no answer by ${clock(own.now() + UNTAKEN_AFTER_MS)} a call puts them to the network as a need and ends.`,
	};
}

/** The necromass line the session writes, of its own words given here. */
function ownWordsLine(params: OwnEndParams): string {
	const learnt = ownLines(params.learnt);
	const undone = ownLines(params.undone);
	return learnt.length === 0 && undone.length === 0
		? "Write its necromass line in this reply if anything it learnt or leaves undone is in no record, then end the turn."
		: `Write this line alone on a line of this reply, then end the turn:\nnecromass: ${JSON.stringify({ learnt, undone })}`;
}

/**
 * The session `own` ending itself, as `params` say: what its call
 * answers. It closes, once its turn is over, only where the answer
 * says so.
 */
export async function ownEnd(
	own: OwnEnding,
	params: OwnEndParams,
): Promise<string> {
	if (params.carryOn) {
		const laid = rowLaid(own.dir, own.session) !== undefined;
		if (laid) own.row.settle();
		dropRemains(own.dir, own.session);
		return `Nothing ended: this session carries on, and what it kept of its remains is forgotten${laid ? "; the row laid for the person's say is taken back" : ""}.`;
	}
	const by = `mesh_end from ${own.cell}, of itself`;
	let went: Went = { kept: undefined };
	if (own.quest !== undefined) {
		const waits = await hisSayWaits(own, params);
		if (waits !== undefined) return waits;
		went = await remainsGone(own, params);
		if ("waits" in went) return went.waits;
	}
	const { kept, taker } = went;
	// A row laid and no longer waiting is one the person settled.
	const hisSay =
		rowLaid(own.dir, own.session) !== undefined && !own.row.waits();
	keepFlow(
		own.dir,
		endLine({
			session: own.session,
			cell: own.cell,
			at: own.now(),
			quest: own.quest,
			reading: own.reading,
			kept,
			takenBy: taker,
			hisSay,
		}),
	);
	const where = whereSaid(went);
	if (kept !== undefined) {
		const undone = ownLines(params.undone);
		own.journal(
			`Its cell ${own.cell} ended itself with the work unfinished. ${where}${undone.length > 0 ? ` Left undone, in its words: ${undone.join(" | ")}` : ""}`,
		);
	}
	dropRemains(own.dir, own.session);
	own.close(by);
	return `This session closes once this turn ends; nothing is signalled and nobody ended it but itself. ${where} ${ownWordsLine(params)}`;
}

/** The name of the one row the person has their say from, within a quest. */
const ROW = "ends-unfinished";

/**
 * How a need's refusal reads where the network counted it and no live
 * cell works on it (tools/need.ts): such a need was put, and found
 * nobody. Any other refusal put nothing.
 */
const NEED_FOUND_NOBODY = /counted as lost|no other cell to ask/u;

/** What sending `text` from this session came to. */
async function putFrom(
	at: Local,
	to: readonly string[] | "need",
	text: string,
	about: string | undefined,
): Promise<Put> {
	const sent = await send(
		at,
		to === "need"
			? // A finding, since no answer could reach a cell that has gone.
				{ to, intent: "finding", text, ...(about ? { about } : {}) }
			: { to: to.join(", "), intent: "question", text },
	);
	const details: unknown = sent.details;
	const went = isRecord(details) ? (details as Partial<SendDetails>) : {};
	const said = sent.content[0]?.text ?? "nothing was said of why";
	if (went.sent === true && went.message !== undefined) {
		return { id: went.message.id, reached: went.reached ?? [] };
	}
	return to === "need" && NEED_FOUND_NOBODY.test(said)
		? { lost: said }
		: { unsent: said };
}

/** The one row the person has their say from, as this session lays it. */
function rowOf(at: Local, quest: string | undefined): OwnEnding["row"] {
	const waiting = at.waiting;
	const told = async (outcome: ReturnType<typeof waitOnPerson>) => {
		if (waiting && outcome.written) sayToDos(waiting, at.peer);
		const reached = await waitTold(at, outcome);
		// No launcher reads a room: only the steward's line reaches them.
		const far = at.onARoom === true ? outcome.far : undefined;
		const text = far
			? reached.reached
				? far.relayed
				: far.unreached
			: outcome.text;
		return text + reached.note;
	};
	return {
		waits: () =>
			waiting !== undefined &&
			quest !== undefined &&
			waitingOf(waiting.folder, quest).some((item) => item.id === ROW),
		lay: async (undelivered) => {
			if (!waiting) {
				return {
					kept: false,
					said: "this pi keeps no folder for what waits on the person",
				};
			}
			const outcome = waitOnPerson(
				waiting,
				{
					id: ROW,
					title: "A session means to stop with your ask unfinished",
					why: undelivered,
					minutes: 2,
					doneWhen: { by: "person" },
					steps: [
						"Read what is not delivered",
						"Mark it done to let the session stop and hand on what is left",
						"Or tell the session to carry on",
					],
				},
				at.onARoom === true,
			);
			return { kept: outcome.written, said: await told(outcome) };
		},
		settle: () => {
			if (!waiting) return;
			const outcome = waitOnPerson(waiting, { id: ROW, done: true });
			told(outcome).catch(() => {
				// The row is settled on this machine; only word of it failed.
			});
		},
	};
}

/**
 * What this session's own end reads and does, from the mesh it is on:
 * its record and its web as they stand now, and `close` to end it
 * once its turn is over. `starter` names the cell its node says
 * started it, which a quest another cell started keeps no word of.
 */
export async function endingOf(
	at: Local,
	close: (by: string) => void,
	starter: () => Promise<string | undefined> = () => starterOf(workerSocket()),
): Promise<OwnEnding> {
	const quest = at.waiting?.quest();
	const places = {
		quests:
			at.quests ??
			(quest === undefined ? "" : dirname((await questRecordFor(quest)).dir)),
		ownChanges: ownChangesBeside(at.looks ?? stateDir("looks")),
		waiting: at.waiting?.folder ?? waitingFolder(),
	};
	const reading = ownRecordCounted(places, quest, { unanswered: [], waits: 0 });
	const left = quest === undefined ? undefined : ownLeft(places, quest);
	const asker =
		reading.asker.by === "cell" && reading.asker.address !== undefined
			? reading.asker.address
			: await starter();
	const web = webOf(
		{
			questGroup: questGroupIn(at.peer.scopes),
			...(asker === undefined ? {} : { asker }),
		},
		at.presences
			.all()
			.filter(
				(other) =>
					other.session !== at.peer.session &&
					other.ended === undefined &&
					other.state !== "parked" &&
					other.state !== "paused",
			),
	);
	return {
		session: at.peer.session,
		cell: at.peer.signature,
		addresses: at.peer.addresses,
		quest,
		reading,
		open: left?.open,
		web,
		dir: flowFolder(),
		now: () => Date.now(),
		messagesSince: (since) =>
			at.transport
				.idsFromDayOf(`${since}`)
				.filter((id) => !(Number.parseInt(id, 10) < since))
				.flatMap((id) => at.transport.read(id) ?? []),
		put: (to, text) => putFrom(at, to, text, left?.title),
		row: rowOf(at, quest),
		journal: (line) =>
			left?.dir !== undefined && appendJourneyByPath(left.dir, line),
		close,
	};
}
