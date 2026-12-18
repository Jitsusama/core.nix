/**
 * Whose ask a session's start was, as its node says.
 *
 * The words a session is started with are whoever started pi's, and
 * any session can start one. So a session never takes them as the
 * person's by reading them. A node that counts a start at its own
 * socket judges who asked there, and hands that on with the start,
 * over a link whose key proved it, to the node of the machine the
 * session runs on; a session there asks its own node, through the
 * worker socket, where it can write nothing. The node answers the
 * start of the hold the asking process runs in, found by the kernel's
 * word for it and nothing the process says.
 *
 * Only a start the person asked is read here, and only whole: who
 * (`by`, the word "person"), when the counting node counted it (`at`,
 * that node's clock in milliseconds), what it was asked with (`words`,
 * a hash of the seed, as `seedAskHash` makes it) and which machine said
 * so (`from`). Anything else is nobody's: a cell's start, one the node
 * can't name, an answer from a node from before it said this, and no
 * answer at all.
 *
 * A node that proved which of the person's own programs asked says
 * that too (`surface`), and it is read by name: "launcher",
 * "portal" for a portal's ask for new work, or "command" for
 * `mycelium sprout` asked as the person and by no session, typed or
 * run by a unit of theirs, and no other, since a word a node says of
 * a program that isn't theirs to ask by is no ask of theirs until it
 * is named here. A start the
 * answering node counted itself was relayed by no machine, so its
 * `asked` names none: with a surface it is read as this machine's
 * own word, and without one it stays nobody's; where the answer says
 * a machine relayed the start, an ask that names none is nobody's
 * too. A surface this reader doesn't know makes the ask nobody's,
 * whatever machine is named beside it.
 *
 * The command's word is proved by less than the other two: of any
 * process the node judges the person's, where a launcher's is proved
 * of one program its machine declares. A process that shed a
 * session's marks is judged so too and says the word as easily. So
 * the word makes no start theirs that named no surface before a node
 * said it: relayed from another machine it is theirs, as such a
 * start was, and counted by this machine's own node it is nobody's.
 *
 * What `by` is worth: the counting node's reading of the process that
 * asked at its socket, and no more. An agent on that machine that runs
 * outside its fence and drops the marks a session carries is read as
 * the person. So this is the word of `from`, never proof, and what is
 * done on it says whose word it was.
 *
 * A second road, for a start a session asked while the person was
 * behind it: the node says which cell asked (`asked_of`: its address,
 * when, and which machine read the hold), and the asking session says
 * the person is behind it (`behind`), which the node keeps beside the
 * hold that asked. How many of the person's windows were joined to
 * that hold is not asked here: a session they are behind works on for
 * them after they have left it. It is worth less: a session's word
 * about itself, read from its own log. One started on it says nothing
 * of a start it asks (lib/internal/session/person-behind.ts), and it
 * is never read as the person's own ask: a cell's word that they
 * typed a line makes no start theirs.
 */

import { setTimeout as delay } from "node:timers/promises";
import { isCellAddress } from "../internal/quest/fields/split-from.ts";
import { isRecord } from "../internal/record.ts";
import { askStarted } from "../internal/reload/laid.ts";
import { isAddress } from "./address.ts";

/** A start the person asked, as the session's node says it. */
export interface PersonAsked {
	/** When the node that counted the start counted it, in milliseconds. */
	readonly at: number;
	/** The hash of what it was asked with, 64 small hex letters. */
	readonly words: string;
	/** The machine whose node said the person asked. */
	readonly from: string;
	/** Which of their own programs asked, where a node proved one. */
	readonly surface?: string;
}

/**
 * A start whose asking session said the person is behind it, as the
 * started session's node says it.
 */
export interface SaidBehind {
	/** The cell whose session asked, as the counting node stamped it. */
	readonly cell: string;
	/** When the node that counted the start counted it, in milliseconds. */
	readonly at: number;
	/** The machine whose node read the hold that asked. */
	readonly from: string;
}

/**
 * How long a node gets to say who asked a start: as long as any ask of
 * a seat's own hold, since a session starts when its machine is
 * busiest and a node that answers late would leave a review waiting.
 * A node from before it said who asked answers at once all the same.
 */
export const STARTED_WITHIN_MS = 10_000;

/**
 * How long a start may say it is still going before it is taken as
 * nobody's. Short beside {@link STARTED_WITHIN_MS}: a node keeps a
 * start's line as soon as the start is done, and a hold it keeps no
 * line of answers the same way for good.
 */
export const STARTED_GOING_MS = 3_000;

/** How long before a start still going is asked of again. */
export const STARTED_AGAIN_MS = 200;

/**
 * The person's ask in what a node answered `StartedOwn`, or nothing
 * where it says none whole.
 */
export function personAskedIn(answer: unknown): PersonAsked | undefined {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	if (!isRecord(started)) return undefined;
	const { asked } = started;
	if (!isRecord(asked) || asked.by !== "person") return undefined;
	const { at, words, from, surface } = asked;
	if (typeof at !== "number" || !Number.isFinite(at) || at <= 0) {
		return undefined;
	}
	if (typeof words !== "string" || !HASH.test(words)) return undefined;
	if (surface === undefined) {
		if (typeof from !== "string" || !MACHINE.test(from)) return undefined;
		return { at, words, from };
	}
	if (typeof surface !== "string" || !SURFACES.includes(surface)) {
		return undefined;
	}
	if (from === undefined) {
		// A relayed start's ask names its machine: one that names none
		// is no word of this machine's own node.
		if (started.relayed_from !== undefined) return undefined;
		if (surface === COMMAND) return undefined;
		return { at, words, from: THIS_MACHINE, surface };
	}
	if (typeof from !== "string" || !MACHINE.test(from)) return undefined;
	return { at, words, from, surface };
}

/** The word a node says of a start `mycelium sprout` asked as the person. */
const COMMAND = "command";

/** What `from` says where the session's own node counted the start. */
const THIS_MACHINE = "this machine";

/**
 * The hold a start was asked from, as a `StartedOwn` answer says a
 * node read it (`asked_of`): the cell whose session asked, when the
 * start was counted and which machine's node read the hold. Nothing
 * where one is absent or out of shape.
 */
function askingHold(started: Record<string, unknown>): SaidBehind | undefined {
	const of = started.asked_of;
	if (!isRecord(of)) return undefined;
	const { address, at } = of;
	const from = of.from ?? THIS_MACHINE;
	if (typeof address !== "string" || !isAddress(address)) return undefined;
	if (typeof at !== "number" || !Number.isFinite(at) || at <= 0) {
		return undefined;
	}
	if (
		typeof from !== "string" ||
		(of.from !== undefined && !MACHINE.test(from))
	) {
		return undefined;
	}
	return { cell: address, at, from };
}

/**
 * The asking session's word that the person is behind it, in what a
 * node answered `StartedOwn`: `behind`, said only as `true`, beside
 * the hold that asked. Nothing where either is absent or out of
 * shape.
 */
function saidBehindIn(answer: unknown): SaidBehind | undefined {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	if (!isRecord(started) || started.behind !== true) return undefined;
	return askingHold(started);
}

/**
 * Why a node that answered is read as silent: what it said is no
 * word of a start, as a refusal of the ask is from a node from before
 * it took one.
 */
const NOTHING_OF_START = "its node answered, and said nothing of its start";

/** Whether what a node answered `StartedOwn` says anything of a start. */
function saysOfStart(answer: unknown): boolean {
	const done = isRecord(answer) ? answer.Ok : undefined;
	return isRecord(done) && isRecord(done.StartedOwn);
}

/** A hash as a node says one: 64 small hex letters. */
const HASH = /^[0-9a-f]{64}$/u;

/**
 * The programs of the person's own a start may be asked from, by the
 * word a node says of each: read by name, so a new word reads as
 * theirs only once it is written here.
 */
const SURFACES: readonly string[] = ["launcher", "portal", COMMAND];

/** A machine's name, which is said back to the session: a name's shape alone. */
const MACHINE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$/u;

/**
 * Whether what a node answered `StartedOwn` is of a start still going:
 * it names the hold and says neither when nor who asked. A node keeps
 * a start's line only once the start is done, and a session that asks
 * as it boots can ask before then. Who asked is of that line, so an
 * answer that says it is done, whatever else it leaves out.
 */
function stillGoing(answer: unknown): boolean {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	return (
		isRecord(started) &&
		started.at === undefined &&
		started.asked === undefined &&
		started.asked_of === undefined
	);
}

/**
 * Ask the node at `socket` who asked the start of the hold this process
 * runs in, and answer the person's ask where it says one. A start
 * still going is asked of again every `againMs` for `goingMs`: taken
 * as nobody's at once, the person's own ask would wait for their
 * second word whenever the session booted faster than its node wrote.
 * A node stopped before it wrote never says, and a hold its node keeps
 * no line of says the same for good: either is nobody's once `goingMs`
 * is up. No one answer is waited on past `withinMs`.
 */
export async function personAskedStart(
	socket: string,
	withinMs: number = STARTED_WITHIN_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<PersonAsked | undefined> {
	return personAskedIn(await attended(socket, withinMs, againMs, goingMs));
}

/**
 * What a node said of who is behind a start: who, or which way it
 * named nobody. The ways are told apart because only the first two
 * are the node's word: a start still `going` and a node `silent`
 * have said nothing yet, and may say otherwise when asked again.
 */
export type BehindSaid =
	| {
			/** The person asked it, or its asking session said they were behind it. */
			readonly who: PersonAsked | SaidBehind;
	  }
	| {
			/** It kept the start's line, which names neither. */
			readonly none: "nobody";
	  }
	| {
			/** It says the start has no person, whoever asked it. */
			readonly none: "unattended";
	  }
	| {
			/** It said the start was still going when its time was up. */
			readonly none: "going";
	  }
	| {
			/** It gave no answer that reads. */
			readonly none: "silent";
			/** Why none came, as the ask says it. */
			readonly why: string;
	  };

/**
 * Ask the node at `socket` who is behind the start of the hold this
 * process runs in: the person's ask where it says one, as
 * {@link personAskedStart} reads it and waits for it, else its
 * asking session's word that the person is behind it, else which way
 * it named nobody.
 */
export async function behindStart(
	socket: string,
	withinMs: number = STARTED_WITHIN_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<BehindSaid> {
	const kept = await keptStart(socket, withinMs, againMs, goingMs);
	if ("silent" in kept) return { none: "silent", why: kept.silent };
	if ("going" in kept) return { none: "going" };
	if (!saysOfStart(kept.said)) return { none: "silent", why: NOTHING_OF_START };
	if (unattendedIn(kept.said)) return { none: "unattended" };
	const who = personAskedIn(kept.said) ?? saidBehindIn(kept.said);
	return who === undefined ? { none: "nobody" } : { who };
}

/**
 * The cell a start was counted toward, in what a node answered
 * `StartedOwn`: `by`, said as `{"cell": ADDRESS}` of a start a
 * session asked and as a bare word of every other. Nothing where it
 * names no cell or one whose address could be none, as a quest's
 * record of the cell it split from takes one.
 *
 * What it is worth: the cell the node's book counted the start
 * toward, by a claim that proves nothing. So it is read only for
 * where a session's work came from, which grants nothing, and never
 * for whose word the session acts on.
 */
export function cellStartedIn(answer: unknown): string | undefined {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	const by = isRecord(started) ? started.by : undefined;
	const cell = isRecord(by) ? by.cell : undefined;
	return typeof cell === "string" && isCellAddress(cell) ? cell : undefined;
}

/** A start a cell asked, as its node's answer says it. */
export interface CellStarted {
	/**
	 * The cell the node's book counted the start toward, or, where it
	 * counted it toward none, the cell a relayed ask names.
	 */
	readonly cell: string;
	/**
	 * When the node that counted it counted it, in milliseconds, or
	 * nothing where it says no time a date holds.
	 */
	readonly at?: number;
	/**
	 * Whether the answer names nobody's word but the cell's: no ask
	 * it says the person made, no word of the asking session that
	 * the person is behind it, and no line it says they typed.
	 */
	readonly unasked: boolean;
}

/** The latest and earliest time a date holds, in milliseconds. */
const MOST_TIME = 8.64e15;

/**
 * The start a cell asked, in what a node answered `StartedOwn`: the
 * cell it was counted toward ({@link cellStartedIn}), when, and
 * whether a person's word stands anywhere beside it. Nothing where
 * it names no cell.
 *
 * A start a cell asked on another machine is counted toward nobody
 * where it was taken, so on 17 December ten of ten hyphae such starts
 * made on one machine named the cell that asked and no cell they
 * split from. There the cell is the one the relayed ask names, read
 * as the hypha's asker is ({@link cellRelayedIn}) and only where a
 * session answers to it, so the two records name one cell; and the
 * time is the one that ask says, the clock of the node that counted
 * it.
 *
 * Whether a person's word stands is read wider than whose ask a
 * start was ({@link personAskedIn}): anything that names the person
 * there, in whatever shape, is their word here, since this is read to
 * count the starts a cell made with nobody's word, and a start in
 * doubt is not one.
 */
export function cellStartedWholeIn(answer: unknown): CellStarted | undefined {
	const toward = cellStartedIn(answer);
	const over = toward === undefined ? cellRelayedIn(answer) : undefined;
	const cell =
		toward ?? (over !== undefined && isAddress(over) ? over : undefined);
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	if (cell === undefined || !isRecord(started)) return undefined;
	const { asked } = started;
	const at = toward === undefined && isRecord(asked) ? asked.at : started.at;
	const counted =
		typeof at === "number" && Number.isFinite(at) && at > 0 && at <= MOST_TIME;
	const persons =
		(isRecord(asked) && asked.by === "person") ||
		(started.behind !== undefined && started.behind !== false) ||
		started.typed !== undefined;
	return { cell, ...(counted ? { at } : {}), unasked: !persons };
}

/**
 * Ask the node at `socket` which cell the start of the hold this
 * process runs in was counted toward, or which a relayed ask names
 * where it was counted toward none, and what else it says of that
 * start ({@link cellStartedWholeIn}). A start
 * still going is asked of again as {@link personAskedStart} asks, and
 * one with no person is read like any other: a lane nobody attends
 * came from a cell all the same. No one answer is waited on past the
 * time a start still going is given, since a quest's making waits on
 * this.
 */
export async function cellStartedOwn(
	socket: string,
	withinMs: number = STARTED_GOING_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<CellStarted | undefined> {
	const kept = await keptStart(socket, withinMs, againMs, goingMs);
	return "said" in kept ? cellStartedWholeIn(kept.said) : undefined;
}

/**
 * Ask the node at `socket` which cell asked the start of the hold this
 * process runs in, and answer it only where the node names no person
 * behind that start: no ask of theirs, and no word of the asking
 * session that they were behind it. Nothing where the node gives no
 * answer, the start is still going when its time is up, or it names no
 * cell: such a start may be the person's, so nothing that they would
 * notice is done on it.
 */
export async function cellAloneStarted(
	socket: string,
	withinMs: number = STARTED_GOING_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<string | undefined> {
	const kept = await keptStart(socket, withinMs, againMs, goingMs);
	if (!("said" in kept)) return undefined;
	const cell = cellStartedIn(kept.said);
	if (cell === undefined || unattendedIn(kept.said)) return cell;
	return personAskedIn(kept.said) || saidBehindIn(kept.said) ? undefined : cell;
}

/**
 * Whether what a node answered `StartedOwn` may say the person asked
 * the start: it says an ask (`asked`) that isn't a cell's, whole or
 * not. Wider than {@link personAskedIn}, which takes an ask only
 * whole, since it is read to do less for the person where a cell
 * asked: there an ask that can't be read is theirs.
 */
function mayBePersonsIn(answer: unknown): boolean {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	if (!isRecord(started) || started.asked === undefined) return false;
	const by = isRecord(started.asked) ? started.asked.by : undefined;
	const cell = isRecord(by) ? by.cell : undefined;
	return !(typeof cell === "string" && isCellAddress(cell));
}

/**
 * The cell a relayed ask names, in what a node answered `StartedOwn`.
 * A start a cell asked on another machine is counted toward nobody
 * where it was taken, so `by` names no cell there; the taking node
 * says instead who asked (`asked.by`, as `{"cell": ADDRESS}`) and the
 * machine that carried the ask (`asked.from`). It is kept only where
 * that machine is the one the answer says relayed the start
 * (`relayed_from`) and the address could be a cell's. Nothing
 * otherwise, so an ask said in any other shape names nobody.
 */
function cellRelayedIn(answer: unknown): string | undefined {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	if (!isRecord(started) || !isRecord(started.asked)) return undefined;
	const { by, from } = started.asked;
	const cell = isRecord(by) ? by.cell : undefined;
	if (typeof cell !== "string" || !isCellAddress(cell)) return undefined;
	if (typeof from !== "string" || from === "") return undefined;
	return started.relayed_from === from ? cell : undefined;
}

/**
 * Ask the node at `socket` which cell asked the start of the hold this
 * process runs in, for who asked for the work its session does: the
 * cell the node's book counted the start toward ({@link cellStartedIn}),
 * or, where it counted it toward none, the cell a relayed ask names
 * ({@link cellRelayedIn}),
 * also where that cell said the person was behind it, which says whose
 * voice a post may carry and not who asked for the work. Nothing where
 * the node may say the person asked the start, whatever it says of the
 * start having no person; where it names no cell or gives no answer;
 * or where the start is still going when its time is up. No one answer
 * is waited on past the time a start still going is given, since a
 * hypha's making waits on this.
 *
 * What it is worth: the node's count of a start, by a claim that
 * proves nothing. A hypha that names the cell closes on its session's
 * word, so the person's ask is read wide ({@link mayBePersonsIn}) and
 * a cell is named only where nothing says they asked.
 */
export async function cellAskedStart(
	socket: string,
	withinMs: number = STARTED_GOING_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<string | undefined> {
	const kept = await keptStart(socket, withinMs, againMs, goingMs);
	if (!("said" in kept) || mayBePersonsIn(kept.said)) return undefined;
	return cellStartedIn(kept.said) ?? cellRelayedIn(kept.said);
}

/** What a node says of who asked a start, for whose the work it began is. */
export interface StartAsked {
	/** It names a cell as who asked, as {@link cellAskedStart} reads one. */
	readonly cell: boolean;
	/**
	 * It may say the person `asked` the start, or only that the asking
	 * session said they were `behind` it; nothing where it says neither.
	 */
	readonly person?: "asked" | "behind";
}

/**
 * Ask the node at `socket`, once, who asked the start of the hold this
 * process runs in: a cell, where {@link cellAskedStart} would name one
 * a session answers to, and the person, where its answer says an ask
 * that isn't a cell's ({@link mayBePersonsIn}) or the asking session's
 * word that they are behind it. A node that gives no answer, and a
 * start still going when its time is up, names neither.
 *
 * The person's side is read to ring them as work that names nobody
 * closes, so a start nothing says is theirs is not: the narrow side
 * of {@link cellAskedStart}, which takes that same silence as no
 * cell.
 */
export async function startAsked(
	socket: string,
	withinMs: number = STARTED_GOING_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<StartAsked> {
	const kept = await keptStart(socket, withinMs, againMs, goingMs);
	if (!("said" in kept)) return { cell: false };
	if (mayBePersonsIn(kept.said)) return { cell: false, person: "asked" };
	const cell = cellStartedIn(kept.said) ?? cellRelayedIn(kept.said);
	return {
		cell: cell !== undefined && isAddress(cell),
		...(saidBehindIn(kept.said) === undefined ? {} : { person: "behind" }),
	};
}

/**
 * What the node at `socket` says of this process's start once its
 * line is kept, where the start has a person. One with none is
 * nobody's, whoever the node says asked it or stood behind it: the
 * words can stand side by side.
 */
async function attended(
	socket: string,
	withinMs: number,
	againMs: number,
	goingMs: number,
): Promise<unknown> {
	const kept = await keptStart(socket, withinMs, againMs, goingMs);
	const said = "said" in kept ? kept.said : undefined;
	return unattendedIn(said) ? undefined : said;
}

/**
 * What a node said of a start once its line is kept; or that the
 * start was still `going` when its time was up; or that the node was
 * `silent`, giving no answer that reads, and why none came.
 */
type Kept =
	| { readonly said: unknown }
	| { readonly going: true }
	| { readonly silent: string };

/**
 * What the node at `socket` says of this process's start once its
 * line is kept, or once `says` finds in it what was asked for; else
 * which way no such answer came in time.
 */
async function keptStart(
	socket: string,
	withinMs: number,
	againMs: number,
	goingMs: number,
	says: (answer: unknown) => boolean = () => false,
): Promise<Kept> {
	const began = Date.now();
	const going = began + Math.min(goingMs, withinMs);
	for (;;) {
		const left = began + withinMs - Date.now();
		if (left <= 0) return { going: true };
		const answer = await askStarted(socket, left);
		if (!answer.ok) return { silent: answer.why };
		if (says(answer.said) || !stillGoing(answer.said)) {
			return { said: answer.said };
		}
		if (Date.now() + againMs > going) return { going: true };
		await delay(againMs);
	}
}

/**
 * Whether what a node answered `StartedOwn` says the start has no
 * person: `unattended`, a word of its own beside who asked and never
 * inside it, said only as `true`. A node leaves it out of every other
 * start, so a node from before it said this says a person may be
 * there, as every start was read before.
 *
 * What it is worth: the node's word about a start it counted, as who
 * asked is. A session says nothing of this for itself, since one that
 * could would silence its own asks, or claim a person it hasn't.
 */
export function unattendedIn(answer: unknown): boolean {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	return isRecord(started) && started.unattended === true;
}

/**
 * Ask the node at `socket` whether the start of the hold this process
 * runs in has no person. A start still going is asked of again as
 * {@link personAskedStart} asks, unless it says the word already; an
 * answer that doesn't say so, and a start still going when its time
 * is up, is a start like any other. A node that gives no answer says
 * nothing, which is not a start with a person: the asker may ask
 * again. No one answer is waited on past the time a start still
 * going is given, since every session's start waits on this.
 */
export async function startUnattended(
	socket: string,
	withinMs: number = STARTED_GOING_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<boolean | undefined> {
	const kept = await keptStart(
		socket,
		withinMs,
		againMs,
		goingMs,
		unattendedIn,
	);
	if ("silent" in kept) return undefined;
	return "said" in kept && unattendedIn(kept.said);
}

/**
 * Whether what a node answered `StartedOwn` says the start is a
 * rehearsal: `rehearsal`, a word of its own beside who asked and
 * beside `unattended`, never inside either, said only as `true`. A
 * node leaves it out of every other start, so a node from before it
 * said this says of every start that it is none.
 *
 * What it is worth: the node's word about a start it counted, as
 * `unattended` is. A session says nothing of this for itself, since
 * one that could would keep its own asks from its person.
 */
export function rehearsalIn(answer: unknown): boolean {
	const done = isRecord(answer) ? answer.Ok : undefined;
	const started = isRecord(done) ? done.StartedOwn : undefined;
	return isRecord(started) && started.rehearsal === true;
}

/**
 * Ask the node at `socket` whether the start of the hold this process
 * runs in is a rehearsal. A node says the word from the start's
 * kept line, and a session that asks as it boots can ask before the
 * line is kept: an answer of a start still going says nothing of the
 * word either way, so it is asked of again as {@link startUnattended}
 * asks, unless it says the word already. Only a kept start that
 * doesn't say so, and a start still going when its time is up, is a
 * start like any other. A node that gives no answer says nothing, so
 * the asker may ask again. A session's start asks this beside
 * {@link startUnattended}, never after it, and so waits a going
 * start's time once.
 */
export async function startRehearsal(
	socket: string,
	withinMs: number = STARTED_GOING_MS,
	againMs: number = STARTED_AGAIN_MS,
	goingMs: number = STARTED_GOING_MS,
): Promise<boolean | undefined> {
	const kept = await keptStart(socket, withinMs, againMs, goingMs, rehearsalIn);
	if ("silent" in kept) return undefined;
	return "said" in kept && rehearsalIn(kept.said);
}
