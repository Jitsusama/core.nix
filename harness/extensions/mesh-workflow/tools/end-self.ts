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
 *   known to have reached them. The session waits on the row, and
 *   takes it back itself only where the row was laid for a record
 *   that named nobody, that record now names a cell as who asked
 *   for the work, and neither its log nor its node says the work may
 *   be theirs: it was then never theirs. On a worker machine nothing
 *   confirms the row is at their side, so the session is told so and
 *   is held on nobody, and nothing ends;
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
 *
 * No step is taken on the session's own word alone. The person had
 * their say only where the session was told their row settled by
 * another hand than its own; an answer counts only from a cell the
 * remains were put to; an end no record holds is not made; and a
 * session that words reach before its turn is over, or whose close
 * fails, carries on, and the record says so.
 */

import { dirname } from "node:path";
import { hosted } from "../../../lib/core/session/host.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { questRecordFor } from "../../../lib/internal/quest/workspace/record-of.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import type { PersonAsk } from "../../../lib/mesh/asks-ended.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	flowFolder,
	keepFlow,
	questGroupIn,
	thereToRead,
	webOf,
} from "../../../lib/mesh/own-flow.ts";
import type { OwnReading } from "../../../lib/mesh/own-reading.ts";
import { ownLeft, ownRecordCounted } from "../../../lib/mesh/own-record.ts";
import {
	carriedOnLine,
	dropRemains,
	dropRowLaid,
	endedLately,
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
	remainsStand,
	rowLaid,
	rowLaidOn,
	rowName,
	saidAt,
	takenBy,
	UNTAKEN_AFTER_MS,
} from "../../../lib/mesh/remains.ts";
import { starterOf } from "../../../lib/mesh/started-by.ts";
import { cellAskedStart } from "../../../lib/mesh/started-own.ts";
import { waitingFolder, waitingKnown } from "../../../lib/mesh/waiting.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { sayToDos, waitOnPerson } from "../wait.ts";
import { waitTold } from "./ask.ts";
import { type Local, peers } from "./local.ts";
import type { NeedDetails } from "./need.ts";
import { send } from "./send.ts";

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
	/** Every address the peer answering to `address` goes by. */
	aliases(address: string): readonly string[];
	/** The quest it is on, where it is on one. */
	readonly quest: string | undefined;
	/** Its own record, as its reading counts it. */
	readonly reading: OwnReading;
	/** What its quest holds open, by kind. */
	readonly open: Remains["open"];
	/** The cells live on its mission, nearest first, by address. */
	readonly web: readonly string[];
	/**
	 * What says its work may be the person's whatever cell its record
	 * names, as a clause ({@link theirsBy}); nothing where nothing does.
	 */
	mayBeTheirs(): Promise<string | undefined>;
	/** What it asks the person now, which leaves their list as it ends. */
	readonly asks?: readonly PersonAsk[];
	/** The folder of the machine's fallow record. */
	readonly dir: string;
	now(): number;
	/** The mesh's messages sent from `since`, in milliseconds, on. */
	messagesSince(since: number): readonly Message[];
	/** Put `text` to cells by address as a question, or to the network as a need. */
	put(to: readonly string[] | "need", text: string): Promise<Put>;
	/** The one row the person has their say from. */
	readonly row: {
		/**
		 * Whether a row laid here is known to stand where the person
		 * reads it. Not on a worker machine, where it is written and said
		 * in the session's presence and nothing confirms it is at their
		 * side: such a row holds the session on nobody, and nothing ends.
		 */
		readonly confirmed: boolean;
		/**
		 * Where the row laid at `since` stands at `now`: it waits, also
		 * where the rows can't be read; the session was told within the
		 * day that it settled by another hand than its own; or it is gone
		 * with no such telling, or one for an end it did not then make.
		 */
		state(since: number, now: number): "waits" | "settled" | "gone";
		/**
		 * Lay it, saying what is `undelivered`; whether it was written,
		 * and what to tell. Written is kept only where it is `confirmed`.
		 */
		lay(
			undelivered: string,
		): Promise<{ readonly written: boolean; readonly said: string }>;
		/** Take it back, where the session carries on. */
		settle(): void;
	};
	/** Add a line to its quest's Journey; whether it was written. */
	journal(line: string): boolean;
	/** Close this session once its turn is over, saying who asked. */
	close(by: string): void;
	/** Take back a close still to come, since it carries on. */
	stay(): void;
}

/**
 * Keep that the session `own`, whose end the record holds, did not
 * close after all, and `why`: in the machine's fallow record and in
 * its quest's Journey, so neither says it went.
 */
export function carriedOn(own: OwnEnding, why: string): void {
	keepFlow(own.dir, carriedOnLine(own.session, own.cell, own.now(), why));
	own.journal(`Its cell ${own.cell} did not end after all: ${why}.`);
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
		...(own.asks === undefined ? {} : { asks: own.asks }),
	};
}

/** What to say in `undelivered`, as each ask for it says. */
const UNDELIVERED_ASK =
	"Call mesh_end again with `undelivered` saying in plain words they can read cold what they asked for that is not delivered and what ending now leaves undone; it is laid as that row, and this session waits on it.";

/**
 * Whether the person had their say, with what became of a `row` the
 * session laid for it and they did not settle; or what the call
 * answers while their say is still to come.
 */
type Said =
	| { readonly waits: string }
	| { readonly had: boolean; readonly row?: string };

/**
 * What says the work of a session may be the person's whatever cell
 * its record names, as a clause, read as the seal of a hypha reads it
 * (quest-workflow's verbs/seal-asked.ts); nothing where nothing does.
 * First what its log says, as `wrote` gives it: a line of their own
 * in it, or a log that can't be read and may hold one. Then, on a
 * machine whose node is at `socket`, the node's word on who `asked`
 * the session's start: a start leaves no line of theirs in the log,
 * so where the node names no cell as its asker they may have asked
 * it, as they may where a host runs the conversation and the node
 * speaks of the host's start alone. A machine that names no node has
 * none to ask, and its record and log stand.
 */
export async function theirsBy(
	wrote: string | undefined,
	socket: string | undefined = workerSocket(),
	asked: (socket: string) => Promise<string | undefined> = cellAskedStart,
): Promise<string | undefined> {
	if (wrote !== undefined || socket === undefined) return wrote;
	const cell = hosted() ? undefined : await asked(socket);
	return cell === undefined
		? "its node names no cell as who asked this session's start, which they may then have asked"
		: undefined;
}

/**
 * Why the row `own` laid stays the person's to settle though its
 * record now names a cell, as a clause; nothing where it is the
 * session's own to take back. A row laid while the record named the
 * person was laid for work the record said was theirs, and a line
 * rewritten since does not unsay that; a mark that keeps no word of
 * who was named is not known to be otherwise.
 */
async function heldAsTheirs(own: OwnEnding): Promise<string | undefined> {
	const named = rowLaidOn(own.dir, own.session);
	if (named === "nobody") return own.mayBeTheirs();
	return named === undefined
		? "who its record named when the row was laid is not kept"
		: `its record named ${named === "person" ? "the person" : "a cell whose work may be theirs"} when the row was laid`;
}

/**
 * Take back the row `own` laid at `at`, and say where it stands once
 * that is tried: a row that could not be written is read where it
 * is, as one that could.
 */
function takenBack(own: OwnEnding, at: number): "waits" | "settled" | "gone" {
	try {
		own.row.settle();
	} catch {
		// Read below where it stands, which is what the call answers by.
	}
	return own.row.state(at, own.now());
}

/**
 * What becomes of the row laid at `laid`, which the person did not
 * settle, now that the record names a cell as who asked for the
 * session's work, by an `asker` line written since or by the cell
 * its work split from, and nothing says it may be theirs
 * ({@link heldAsTheirs}).
 * The work was never theirs, so the session takes its own row back
 * where it still `stands`, forgets that it laid one and goes on by
 * the cell's road, saying so, with a line of it in its Journey. No
 * other row is in its reach, and a row that stands after that still
 * holds it: it does not go while a row of its own waits on them. One
 * their own answer is found kept for, once it is read again, is their
 * say after all.
 *
 * The cell its work split from is taken here as it is before any row
 * is laid ({@link hisSayFirst}): a row goes only where none would
 * have been laid had the record said so from the first.
 */
function rowNotTheirs(own: OwnEnding, laid: string, stands: boolean): Said {
	const at = Date.parse(laid);
	const row = `row laid for the person's say at ${clock(at)}`;
	const why =
		"this hypha's record names a cell as who asked for its work, and neither its log nor its node says the work may be the person's, so the work was a cell's ask and nothing of the person's was closed";
	const now = stands ? takenBack(own, at) : "gone";
	if (now === "waits") {
		return {
			waits: `Nothing ended: the ${row} could not be taken back, since what waits on the person could not be read or written, and this session does not go while a row of its own stands for them. It is this session's to take back, since ${why}. End the turn, and call mesh_end again in a later one.`,
		};
	}
	if (now === "settled") return { had: true };
	const kept = own.journal(
		stands
			? `Its cell ${own.cell} took back the ${row}: ${why}.`
			: `Its cell ${own.cell} laid no row anew for the ${row}, which went by another hand: ${why}.`,
	);
	dropRowLaid(own.dir, own.session);
	const unkept = kept
		? ""
		: " Its hypha's Journey could not be written, so no line there says so.";
	return {
		had: false,
		row: `The ${row} is ${stands ? "taken back" : "gone and is not laid anew"}: ${why}.${unkept} Its end goes by the cell's road.`,
	};
}

/**
 * What a session does about a row nothing confirms is at the person's
 * side. On 17 December two sessions on worker machines were answered
 * that such a row held them, one for 75 minutes, on a line to the
 * person's steward, and no row stood at the person's side. Kept is
 * said only of what is confirmed there, so the session is told it is
 * held on nobody and given the road that is its own: an ask in its
 * reply. Nothing ends: an end would take its presence and the row with
 * it, and close what the person asked for with no say of theirs.
 *
 * The ask offers only what an answer to it can do today. Their say is
 * kept from their own answer to the row alone (wait.ts), so a word to
 * end typed to the session would be met by a second «Nothing ended»:
 * the ask offers to carry on or to rest, and says an end waits until
 * they can answer the row itself.
 */
const UNCONFIRMED =
	"Nothing confirms it is at the person's side, so this session is not held on it as if they were reading it; nothing ends either, since nothing of theirs is closed without their say, and their say is taken only from their own answer to the row.";

/** What a session does about such a row as it is first written. */
const UNCONFIRMED_ASK = `${UNCONFIRMED} Put it to them by this session's own road: end this reply on a \`Needs you:\` line (\`Blocked:\` while they are away) saying what is undelivered and what ending now would leave undone, offering that this session carry on or stay resting, and saying plainly that it cannot end on a word typed there: an end waits until the row can be answered at their side. Then end the turn and rest: call mesh_end again only once this session is told the row was answered or taken back, or with carryOn: true if they say to carry on, which takes its own row back.`;

/**
 * What a session does about such a row at a later call. The ask it
 * wrote stands: said anew, in other words, it would be a second ask
 * and a second notice for one hold.
 */
const UNCONFIRMED_STANDS = `${UNCONFIRMED} The ask this session already wrote for it stands: end this reply on that \`Needs you:\` line word for word, never in other words. Only a session that never wrote one writes it, once: what is undelivered, what ending now would leave undone, the offer to carry on or stay resting, and that it cannot end on a word typed there. If they say to carry on, call mesh_end with carryOn: true, which takes its own row back; an end waits until the row can be answered at their side. Rest, and call mesh_end again only once this session is told the row was answered or taken back.`;

/**
 * Whether the person had their say, or what the call answers while it
 * is still to come. A row once laid is theirs to settle whatever the
 * web has become since, and one that is gone with no word that they
 * settled it is laid anew: a row gone by another hand is no say. Only
 * a record that has come to name a cell by its address as who asked
 * for the work frees a row they did not settle ({@link rowNotTheirs}),
 * and only where nothing else says the work may be theirs
 * ({@link heldAsTheirs}). A line that names no address may name them
 * in other letters. An `asker` line is the session's own to write,
 * and a cell's work splits off also for a start the person asked
 * through it, so neither shows alone that the work was not theirs.
 */
async function hisSay(own: OwnEnding, params: OwnEndParams): Promise<Said> {
	const laid = rowLaid(own.dir, own.session);
	if (laid === undefined && !hisSayFirst(own.reading, own.web.length)) {
		return { had: false };
	}
	let why =
		"this hypha's record says the person asked for its work, and nothing it holds is known to have reached them, so they have their say first, once, from one row.";
	if (laid !== undefined) {
		const { asker } = own.reading;
		const aCells = asker.by === "cell" && asker.address !== undefined;
		// Asked before the row is read, so that nothing comes between
		// reading where it stands and taking it back.
		const theirs = aCells ? await heldAsTheirs(own) : undefined;
		const state = own.row.state(Date.parse(laid), own.now());
		if (state === "settled") return { had: true };
		if (aCells && theirs === undefined) {
			return rowNotTheirs(own, laid, state === "waits");
		}
		if (state === "waits") {
			const held =
				theirs === undefined
					? ""
					: ` Its record names a cell as who asked for its work, but ${theirs}, so the work may be theirs and the row stays theirs to settle.`;
			if (!own.row.confirmed) {
				return {
					waits: `Nothing ended: the row written for the person's say is still unanswered.${held} ${UNCONFIRMED_STANDS}`,
				};
			}
			return {
				waits: `Nothing ended: the row laid for the person's say at ${clock(Date.parse(laid))} still waits on the person, and it holds this session.${held} Ask them nothing more; end the turn, and call mesh_end again once this session is told they settled it.`,
			};
		}
		why = `the row laid for the person's say at ${clock(Date.parse(laid))} is gone, and no answer of their own to it is kept: a row that went by another hand is no say of theirs, nor is a say given for an end it did not then make, so it is laid anew.`;
	}
	const undelivered = params.undelivered?.trim() ?? "";
	if (undelivered === "") {
		return { waits: `Nothing ended: ${why} ${UNDELIVERED_ASK}` };
	}
	const row = await own.row.lay(undelivered);
	if (!row.written) {
		return {
			waits: `Nothing ended: the row for the person's say is not where they can read it (${row.said}), and nothing of theirs is closed without it.`,
		};
	}
	const at = new Date(own.now()).toISOString();
	if (!keepRowLaid(own.dir, own.session, at, own.reading.asker.by)) {
		return {
			waits: `Nothing ended: the row for the person's say is laid, but that it is could not be kept on this machine, so a later call could not tell it from one never laid. ${row.said}`,
		};
	}
	if (!own.row.confirmed) {
		return {
			waits: `Nothing ended: the person has their say first. ${row.said} ${UNCONFIRMED_ASK}`,
		};
	}
	return {
		waits: `Nothing ended: the person has their say first, and one row for it is laid. ${row.said} It holds this session: ask them nothing more and never settle it yourself, since a row that goes by any hand but theirs is no say of theirs and is laid anew. End the turn, and call mesh_end again, with what it learnt and leaves undone, once this session is told they settled it.`,
	};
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
 * Put the session's remains, as `said`, to the network as a need, the
 * cells of its web in `silent` having answered nothing.
 */
async function putAsNeed(
	own: OwnEnding,
	said: string,
	silent: readonly string[] = [],
): Promise<Went> {
	const put = await own.put("need", said);
	if ("unsent" in put) {
		return {
			waits: `Nothing ended: its remains could not be put to the network as a need (${put.unsent}), and it does not go before they are.`,
		};
	}
	// A need the network counted and found no cell for is put all the
	// same: it names no message, and the quest's Journey holds the rest.
	const went =
		"lost" in put ? { id: "", to: [] } : { id: put.id, to: put.reached };
	const at = new Date(own.now()).toISOString();
	return { kept: { ...went, at, by: "need", said }, silent };
}

/**
 * What the session kept of putting its remains, where it still stands
 * for this end: not once a day has passed, nor where the call brings
 * words of its own the remains it put don't hold, since it then holds
 * other remains than those a cell may have answered.
 */
function keptStanding(
	own: OwnEnding,
	params: OwnEndParams,
): RemainsKept | undefined {
	const kept = remainsKept(own.dir, own.session);
	if (kept === undefined || !remainsStand(kept, own.now())) return undefined;
	const words = [...ownLines(params.learnt), ...ownLines(params.undone)];
	return words.every((line) => kept.said.includes(line)) ? kept : undefined;
}

/** Where a session's remains went, said in a sentence of its end. */
function whereSaid(went: Exclude<Went, { waits: string }>): string {
	const { kept, taker, silent = [] } = went;
	if (kept === undefined) return "It is on no hypha, so it left no remains.";
	const id = `[${kept.id.slice(-8)}]`;
	if (taker !== undefined) {
		return `${taker} answered its remains ${id} and holds them.`;
	}
	const left = "its hypha stands open with them in its Journey";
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
	const before = keptStanding(own, params);
	if (before !== undefined) {
		const taker = takenBy(
			own.messagesSince(Date.parse(before.at)),
			before,
			own.aliases,
		);
		if (taker !== undefined) return { kept: before, taker };
		const until = Date.parse(before.at) + UNTAKEN_AFTER_MS;
		if (own.now() < until) {
			return {
				waits: `Nothing ended: no cell has answered its remains [${before.id.slice(-8)}], put to ${named(before.to)} at ${clock(Date.parse(before.at))}. It waits on one answer until ${clock(until)}; call mesh_end again once one comes, or after that time, when they go to the network as a need and it ends.`,
			};
		}
		// The remains as they were put: the words of that call, which
		// this one need not say again.
		return putAsNeed(own, before.said, before.to);
	}
	const said = remainsSaid(remainsOf(own, params));
	if (own.web.length === 0) return putAsNeed(own, said);
	const to = own.web.slice(0, MOST_PUT_TO);
	const at = new Date(own.now()).toISOString();
	// Kept before they go, with no id yet, so remains this machine can't
	// keep are never put: a later call would ask the same cells again.
	if (!keepRemains(own.dir, own.session, { id: "", to, at, by: "web", said })) {
		return {
			waits:
				"Nothing ended: this machine can't keep that its remains were put, so a later call could not tell who took them, and nothing was put.",
		};
	}
	const put = await own.put(to, said);
	if (!("id" in put)) {
		return {
			waits: `Nothing ended: its remains could not be put to ${named(to)} (${"lost" in put ? put.lost : put.unsent}), and it does not go before they are.`,
		};
	}
	// Put to cells of which none was there to read it: no answer can
	// come, so they go to the network now rather than in two hours.
	if (put.reached.length === 0) return putAsNeed(own, said);
	const kept: RemainsKept = {
		id: put.id,
		to: put.reached,
		at,
		by: "web",
		said,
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
 * The end of the session `own` once the person's say is `had` or not
 * owed: its remains put or read, the line of its end kept and its
 * close asked, or what the call answers while one of them waits.
 */
async function endOnceSaid(
	own: OwnEnding,
	params: OwnEndParams,
	had: boolean,
): Promise<string> {
	const went: Went =
		own.quest === undefined
			? { kept: undefined }
			: await remainsGone(own, params);
	if ("waits" in went) return went.waits;
	const { kept, taker } = went;
	const line = endLine({
		session: own.session,
		cell: own.cell,
		at: own.now(),
		quest: own.quest,
		reading: own.reading,
		kept,
		takenBy: taker,
		hisSay: had,
	});
	if (!keepFlow(own.dir, line)) {
		return "Nothing ended: the line of its end could not be kept in this machine's fallow record, and no end is made that the record doesn't hold.";
	}
	const where = whereSaid(went);
	if (kept !== undefined) {
		const undone = ownLines(params.undone);
		// Remains no cell took are held whole, as they were put: a later
		// call need not say its words again, and they are nowhere else.
		const left =
			taker === undefined
				? ` Its remains, as it put them: ${kept.said}`
				: undone.length > 0
					? ` Left undone, in its words: ${undone.join(" | ")}`
					: "";
		const journaled = own.journal(
			`Its cell ${own.cell} ended itself with the work unfinished. ${where}${left}`,
		);
		// Remains no cell took and no Journey holds would be nowhere.
		if (!journaled && taker === undefined) {
			carriedOn(own, "its hypha's Journey could not be written");
			return "Nothing ended: its hypha's Journey could not be written and no cell holds its remains, so they would be nowhere.";
		}
	}
	dropRemains(own.dir, own.session);
	own.close(`mesh_end from ${own.cell}, of itself`);
	return `This session closes once this turn ends; nothing is signalled and nobody ended it but itself. ${where} ${ownWordsLine(params)}`;
}

/**
 * The session `own` ending itself, as `params` say: what its call
 * answers. It closes, once its turn is over, only where the answer
 * says so. Where it took back the row it laid for the person's say,
 * the answer opens with that.
 */
export async function ownEnd(
	own: OwnEnding,
	params: OwnEndParams,
): Promise<string> {
	// An end made earlier in this turn is taken back with its close:
	// this call says anew whether the session ends, and a close left
	// standing would quit a session just answered that nothing ended.
	if (endedLately(own.dir, own.session, own.now())) {
		own.stay();
		carriedOn(
			own,
			params.carryOn
				? "it said it carries on before its turn was over"
				: "it was asked to end again before its turn was over",
		);
	}
	if (params.carryOn) {
		const laid = rowLaid(own.dir, own.session) !== undefined;
		if (laid) own.row.settle();
		dropRemains(own.dir, own.session);
		return `Nothing ended: this session carries on, and what it kept of its remains is forgotten${laid ? "; the row laid for the person's say is taken back" : ""}.`;
	}
	const say: Said =
		own.quest === undefined ? { had: false } : await hisSay(own, params);
	if ("waits" in say) return say.waits;
	const ended = await endOnceSaid(own, params, say.had);
	return say.row === undefined ? ended : `${say.row} ${ended}`;
}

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
	const went = isRecord(details) ? (details as Partial<NeedDetails>) : {};
	const said = sent.content[0]?.text ?? "nothing was said of why";
	if (went.sent === true && went.message !== undefined) {
		return { id: went.message.id, reached: went.reached ?? [] };
	}
	// A need the network took and found no other cell for was put
	// (tools/need.ts says which refusals are that); any other put nothing.
	return to === "need" && went.lost === true
		? { lost: said }
		: { unsent: said };
}

/**
 * The one row the person has their say from, as this session lays it.
 * Their say is read from where their own answer keeps it (wait.ts),
 * never from the row being gone or the session being told it settled.
 */
function rowOf(at: Local, quest: string | undefined): OwnEnding["row"] {
	const waiting = at.waiting;
	const row = rowName(at.peer.signature);
	// At home the launcher reads the folder the row is written in. On a
	// worker machine the session's presence carries it and the person's
	// steward is told, and neither says the person's side holds it.
	const confirmed = at.onARoom !== true;
	// Said in its presence, and the steward told as a courtesy: whether
	// that line went is said, and decides nothing.
	const told = (outcome: ReturnType<typeof waitOnPerson>) => {
		if (waiting && outcome.written) sayToDos(waiting, at.peer);
		return waitTold(at, outcome);
	};
	return {
		confirmed,
		state: (since, now) => {
			if (waiting === undefined || quest === undefined) return "gone";
			// Rows that can't be read may hold it: it waits.
			const items = waitingKnown(waiting.folder, quest);
			if (items?.some((item) => item.id === row) ?? true) return "waits";
			// A say from before the row was laid was for another end.
			const said = saidAt(flowFolder(), at.peer.session);
			return said !== undefined && said >= since && said <= now
				? "settled"
				: "gone";
		},
		lay: async (undelivered) => {
			if (!waiting) {
				return {
					written: false,
					said: "this pi keeps no folder for what waits on the person",
				};
			}
			const outcome = waitOnPerson(
				waiting,
				{
					id: row,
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
				!confirmed,
			);
			const steward = await told(outcome);
			if (confirmed || !outcome.written) {
				return {
					written: outcome.written,
					said: outcome.text + steward.note,
				};
			}
			// An unconfirmed row stands whether or not its steward was told:
			// the person's to-do daemon may read it from this presence, and
			// their answer to it must still find it to be taken.
			const mine = outcome.kept?.item.owner?.session === at.peer.session;
			return {
				written: true,
				said: `A row for it is written on this machine${mine ? " and said in this session's presence" : ""}, and the person's steward was told ${steward.reached ? "of it" : "nothing of it"}.${steward.note}`,
			};
		},
		settle: () => {
			if (!waiting) return;
			const outcome = waitOnPerson(waiting, { id: row, done: true });
			told(outcome).catch(() => {
				// The row is settled on this machine; only word of it failed.
			});
		},
	};
}

/**
 * What this session's own end reads and does, from the mesh it is on:
 * its record and its web as they stand now, and `own` for what only
 * its pi holds: what its log says of the person having written in it
 * (`wrote`, as {@link theirsBy} takes it), and its close once its
 * turn is over or that taken back. `starter` names the cell its
 * node says started it, which a quest another cell started keeps no
 * word of.
 */
export async function endingOf(
	at: Local,
	own: Pick<OwnEnding, "close" | "stay"> & { readonly wrote?: string },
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
		// The census a send reads: a crashed cell's presence names no end,
		// and counted as live it would stand in for the person's say.
		thereToRead((await peers(at)).present, at.peer.session),
	);
	return {
		session: at.peer.session,
		cell: at.peer.signature,
		aliases: (address) =>
			at.presences.all().find((one) => one.addresses.includes(address))
				?.addresses ?? [],
		quest,
		reading,
		open: left?.open,
		web,
		mayBeTheirs: () => theirsBy(own.wrote),
		asks: at.peer.asks,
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
		close: own.close,
		stay: own.stay,
	};
}
