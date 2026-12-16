/**
 * The void's door as a program: what becomes of a line the person
 * says at the launcher's talk line, with no model's turn between
 * their Return and being told which cell has it.
 *
 * The talk line handed every line to one session, the void's, whose
 * model wrote it down, looked for an owner and, finding none, sent it
 * to one cell: of 31 routes it kept from 1 to 16 December 2026, 29
 * went to the person's steward, and a line waited a median minute to
 * be taken up (Joel, 9 December: "why does the void always go to you
 * for this sort of thing? it seems against our plans to have a single
 * cell funnel like this"). Here the agents daemon runs
 * `scripts/void-line.ts` at their Return and answers the shell with
 * what it prints:
 *
 * - `say`: the line is written down first. A live cell that claims it
 *   (claim.ts) is sent it as a carried line and the answer names that
 *   cell; a line nothing claims is answered `unheld`, and the shell
 *   starts a cell with the words whole, as a start typed on the line.
 *   The answer names the id minted for that cell's hypha (`as`), for
 *   the start to say, and whether the last cell begun under one came
 *   up answering to it (`proven`, minted.ts), so the line names the
 *   address ahead of the cell only where that held.
 * - `started` and `unstarted`: how that start went, written to the
 *   record in place of telling the void's session.
 * - `reply` and `take`: a reply in a line's thread, and taking a line
 *   back, sent to whoever has it.
 *
 * What is sent goes from the void's own address, which the session
 * standing as the void still answers to, so a cell's answers come back
 * under the line as they did. Nothing is ever sent to a cell for want
 * of an owner. Every failure says what failed and what to do next.
 */

import { holdsLineMark } from "../../mesh/line-need.ts";
import { isRecord } from "../record.ts";
import { readLine } from "../void-owner.ts";
import type { Claimed } from "./claim.ts";
import { mintedStood } from "./minted.ts";
import { claimedText, replyText, takenText } from "./need.ts";
import {
	eventsOf,
	type Kept,
	keep,
	placed,
	timeOf,
	type Written,
	writeDown,
	writeReply,
} from "./record.ts";

/** A message as the door sends one. */
export interface Sending {
	/** The void's address, which the answers come back to. */
	readonly from: string;
	/** The cell it goes to, by address. */
	readonly to: string;
	readonly text: string;
	/** The whole id of the message it answers. */
	readonly re?: string;
	/** The whole id of the message it takes back. */
	readonly supersedes?: string;
}

/** A message as it went: its whole id, and the short one a record names. */
export interface Sent {
	readonly id: string;
	readonly short: string;
}

/** What the door reads and does outside its own record. */
export interface Door {
	/** The void's folder. */
	readonly dir: string;
	/** This machine, as its realm names it. */
	readonly machine: string;
	readonly now: () => number;
	/** A fresh id for the hypha of a cell begun now. */
	readonly mint: () => string;
	/** The live cell that claims a line, his words with their rows. */
	readonly claim: (line: string) => Promise<Claimed>;
	/** What the cell the node lists at an address is for, if it lists one. */
	readonly title: (address: string) => Promise<string | undefined>;
	/** Sends a question to a cell; throws where it can't be sent. */
	readonly send: (sending: Sending) => Sent;
	/** The whole id of the message a record knows by its short one. */
	readonly whole: (short: string) => string | undefined;
}

/** What the door answers: what became of the line, or why nothing did. */
export type Answer =
	| { readonly void: Readonly<Record<string, unknown>> }
	| { readonly error: { readonly code: string; readonly message: string } };

/** The shape of a mesh address. */
const ADDRESS = /^[A-Z0-9]{1,12}$/u;

/** A line's key: its day and minute. */
const KEY = /^\d{4}-\d{2}-\d{2} \d{2}:\d{2}$/u;

/** The heading the launcher's rows stand under in what it sends. */
const ATTACHED = /\n\s*Attached:\s*\n/u;

/** The events after which a cell named has a line. */
const HOLDING = new Set(["routed", "taken", "replied", "spawned"]);

const refused = (code: string, message: string): Answer => ({
	error: { code, message },
});

const why = (thrown: unknown): string =>
	thrown instanceof Error ? thrown.message : String(thrown);

/** His words and the rows the launcher sent with them, each as written. */
function partsOf(text: string): {
	words: string;
	rows: string[];
	beside?: string;
} {
	const { words, attached } = readLine(text);
	const rows = (text.split(ATTACHED, 2)[1] ?? "")
		.split("\n")
		.filter((row) => row.trim() !== "");
	const beside = attached.tabTitle ?? attached.window;
	return { words, rows, ...(beside ? { beside } : {}) };
}

/**
 * What became of `ask`, the shell's ask as the agents daemon hands it
 * on. An ask that is none the door knows is refused as `not-an-ask`,
 * saying what it lacked.
 */
export async function asked(ask: unknown, door: Door): Promise<Answer> {
	if (!isRecord(ask)) return refused("not-an-ask", "the void takes one object");
	const at = typeof ask.at === "number" ? ask.at : door.now();
	const hears = typeof ask.hears === "string" ? ask.hears : "";
	const text = typeof ask.text === "string" ? ask.text : "";
	const line =
		typeof ask.line === "string" && KEY.test(ask.line) ? ask.line : "";
	switch (ask.does) {
		case "say":
			return say({ text, at, hears }, door);
		case "started":
			return started({ text, at, line, cell: ask.cell }, door);
		case "unstarted":
			return unstarted({ text, at, line, why: ask.why }, door);
		case "reply":
			return reply({ text, at, hears, line }, door);
		case "take":
			return take({ at, hears, line }, door);
		default:
			return refused(
				"not-an-ask",
				"the void does say, started, unstarted, reply or take, and this named none of them",
			);
	}
}

/** Writes a line down, or says why it couldn't be and what to do. */
function written(
	door: Door,
	text: string,
	at: number,
): { kept: Written; words: string; rows: string[] } | Answer {
	const { words, rows, beside } = partsOf(text);
	if (words === "") {
		return refused("not-an-ask", "a line said into the void has words to say");
	}
	try {
		const kept = writeDown(door.dir, {
			at,
			words,
			...(beside ? { beside } : {}),
		});
		return { kept, words, rows };
	} catch (thrown) {
		return refused(
			"unkept",
			`The line couldn't be written down in ${door.dir} (${why(thrown)}), so nothing was done with it and the words are still on the line. Once that folder can be written, press Return again.`,
		);
	}
}

/** How long the person has waited since `since`, for an event written now. */
function waited(
	door: Door,
	since: number,
): { since: number; ms: number; by: "line" } {
	return { since, ms: Math.max(0, door.now() - since), by: "line" };
}

/**
 * A line no live cell claims, kept as such with his words, so the
 * record holds it from his Return though its cell is still to start.
 */
function unheld(
	door: Door,
	line: { key: string; words: string; at: number },
	found: Claimed,
): Answer {
	const near = found.near ?? [];
	// Read before this line is kept, so it speaks of the cells before it.
	const proven = mintedStood(eventsOf(door.dir)) !== undefined;
	const as = door.mint();
	keep(door.dir, {
		line: line.key,
		event: "unheld",
		tried: found.tried,
		near,
		as,
		at: timeOf(new Date(door.now())),
		words: line.words,
		...waited(door, line.at),
	});
	return {
		void: {
			went: "unheld",
			line: line.key,
			tried: found.tried,
			near,
			as,
			proven,
		},
	};
}

async function say(
	said: { text: string; at: number; hears: string },
	door: Door,
): Promise<Answer> {
	if (!ADDRESS.test(said.hears)) {
		return refused(
			"not-an-ask",
			"a line said into the void names the void's own address as `hears`, where its answers come back",
		);
	}
	const down = written(door, said.text, said.at);
	if ("error" in down || "void" in down) return down;
	const { kept, words, rows } = down;
	if (holdsLineMark(words)) {
		// Words holding a carried line's own marks are never carried, since
		// a reader would see the frame close early: they start a cell,
		// which is handed them whole with no frame.
		return unheld(
			door,
			{ key: kept.key, words, at: said.at },
			{ tried: ["nothing, since the words hold a carried line's own marks"] },
		);
	}
	let found: Claimed;
	try {
		found = await door.claim(said.text);
	} catch (thrown) {
		// What claims a line couldn't be read: nothing claims it, as far
		// as is known, so it starts a cell rather than waiting.
		found = { tried: [`what claims it couldn't be read (${why(thrown)})`] };
	}
	const { claim } = found;
	if (claim === undefined) {
		return unheld(door, { key: kept.key, words, at: said.at }, found);
	}
	let sent: Sent;
	try {
		sent = door.send({
			from: said.hears,
			to: claim.address,
			text: claimedText(
				{ words, at: said.at, machine: door.machine, rows },
				kept.time,
				claim.how,
			),
		});
	} catch (thrown) {
		placed(door.dir, kept.key, `not sent to ${claim.address}`);
		return refused(
			"unsent",
			`The line is written down (${kept.time}) but couldn't be sent to ${claim.address}: ${why(thrown)}. Say it again once the mesh's folder can be written.`,
		);
	}
	keep(door.dir, {
		line: kept.key,
		event: "routed",
		msg: sent.short,
		id: sent.id,
		owner: claim.address,
		who: claim.title,
		how: claim.how,
		at: timeOf(new Date(door.now())),
		words,
		...waited(door, said.at),
	});
	placed(
		door.dir,
		kept.key,
		`${claim.address}, ${claim.title} [${sent.short}]`,
	);
	return {
		void: {
			went: "held",
			line: kept.key,
			address: claim.address,
			who: claim.title,
			how: claim.how,
			msg: sent.short,
			ms: Math.max(0, door.now() - said.at),
		},
	};
}

/** The key a start's outcome is kept under: its line's, or one written now. */
function keyFor(
	door: Door,
	asked: { text: string; at: number; line: string },
): { key: string; words?: string } | Answer {
	if (asked.line !== "") return { key: asked.line };
	// A start typed on the line was never said to the door first, so
	// its words are written down as its outcome is.
	const down = written(door, asked.text, asked.at);
	if ("error" in down || "void" in down) return down;
	return { key: down.kept.key, words: down.words };
}

async function started(
	asked: { text: string; at: number; line: string; cell: unknown },
	door: Door,
): Promise<Answer> {
	const cell = isRecord(asked.cell) ? asked.cell : {};
	const address = typeof cell.address === "string" ? cell.address : "";
	if (!ADDRESS.test(address)) {
		return refused(
			"not-an-ask",
			"a start that began names its `cell`, with the address its session goes by",
		);
	}
	const kept = keyFor(door, asked);
	if ("error" in kept || "void" in kept) return kept;
	const machine = typeof cell.machine === "string" ? cell.machine : "";
	let who = "";
	try {
		who = (await door.title(address)) ?? "";
	} catch {
		// The node didn't say what the cell is for: its address still does.
	}
	keep(door.dir, {
		line: kept.key,
		event: "spawned",
		cell: address,
		who,
		...(machine === "" ? {} : { machine }),
		at: timeOf(new Date(door.now())),
		...(kept.words === undefined ? {} : { words: kept.words }),
		...waited(door, asked.at),
	});
	placed(door.dir, kept.key, `a cell begun for it, ${address}`);
	return {
		void: {
			went: "started",
			line: kept.key,
			address,
			who,
			ms: Math.max(0, door.now() - asked.at),
		},
	};
}

function unstarted(
	asked: { text: string; at: number; line: string; why: unknown },
	door: Door,
): Answer {
	const kept = keyFor(door, asked);
	if ("error" in kept || "void" in kept) return kept;
	const said = typeof asked.why === "string" ? asked.why.trim() : "";
	keep(door.dir, {
		line: kept.key,
		event: "unstarted",
		why: said,
		at: timeOf(new Date(door.now())),
		...(kept.words === undefined ? {} : { words: kept.words }),
		...waited(door, asked.at),
	});
	placed(
		door.dir,
		kept.key,
		`no cell began for it: ${said || "the start said no why"}`,
	);
	return { void: { went: "unstarted", line: kept.key, why: said } };
}

/** Who has a line now, by its events: the cell last named, if none ended it. */
function holderOf(
	events: readonly Kept[],
): { address: string; who: string } | undefined {
	for (const event of [...events].reverse()) {
		if (!HOLDING.has(event.event)) continue;
		const named = event.event === "spawned" ? event.cell : event.owner;
		if (typeof named === "string" && ADDRESS.test(named)) {
			return {
				address: named,
				who: typeof event.who === "string" ? event.who : "",
			};
		}
	}
	return undefined;
}

/** The whole id of the newest message `events` name that `pick` takes. */
function messageOf(
	events: readonly Kept[],
	door: Door,
	pick: (event: Kept) => boolean,
): string | undefined {
	for (const event of [...events].reverse()) {
		if (!pick(event)) continue;
		if (typeof event.id === "string" && event.id !== "") return event.id;
		if (typeof event.msg === "string" && event.msg !== "") {
			const whole = door.whole(event.msg);
			if (whole !== undefined) return whole;
		}
	}
	return undefined;
}

/** What a reply or a taking back names: the line's events and who has it. */
function thread(
	door: Door,
	asked: { hears: string; line: string },
): { events: Kept[]; holder: { address: string; who: string } } | Answer {
	if (!ADDRESS.test(asked.hears) || asked.line === "") {
		return refused(
			"not-an-ask",
			"it names the line by its key, `YYYY-MM-DD HH:MM`, and the void's own address as `hears`",
		);
	}
	const events = eventsOf(door.dir, asked.line);
	const holder = holderOf(events);
	if (holder === undefined) {
		return refused(
			"unread",
			`Nothing in the void's record says a cell has the line of ${asked.line}, so there is nobody to send this to. Say it as a new line.`,
		);
	}
	return { events, holder };
}

function reply(
	said: { text: string; at: number; hears: string; line: string },
	door: Door,
): Answer {
	const found = thread(door, said);
	if ("error" in found || "void" in found) return found;
	const { words, rows } = partsOf(said.text);
	if (words === "") return refused("not-an-ask", "a reply has words to say");
	if (holdsLineMark(words)) {
		return refused(
			"unsent",
			"A reply can't hold the marks a carried line is framed with, as `[The line ends.]`, since its reader would see the frame close early. Take them out and press Return again.",
		);
	}
	const re = messageOf(found.events, door, () => true);
	let sent: Sent;
	try {
		writeReply(door.dir, {
			at: said.at,
			words,
			thread: said.line,
			to: found.holder.address,
		});
		sent = door.send({
			from: said.hears,
			to: found.holder.address,
			text: replyText(
				{ words, at: said.at, machine: door.machine, rows },
				said.line,
			),
			...(re === undefined ? {} : { re }),
		});
	} catch (thrown) {
		return refused(
			"unsent",
			`The reply couldn't be written down and sent to ${found.holder.address}: ${why(thrown)}. The words are still on the line: press Return again once the void's folder and the mesh's can be written.`,
		);
	}
	keep(door.dir, {
		line: said.line,
		event: "replied",
		msg: sent.short,
		id: sent.id,
		owner: found.holder.address,
		who: found.holder.who,
		at: timeOf(new Date(door.now())),
		text: words,
		...waited(door, said.at),
	});
	return {
		void: {
			went: "replied",
			line: said.line,
			address: found.holder.address,
			who: found.holder.who,
			msg: sent.short,
		},
	};
}

function take(
	asked: { at: number; hears: string; line: string },
	door: Door,
): Answer {
	const found = thread(door, asked);
	if ("error" in found || "void" in found) return found;
	// Only what the void itself sent can be taken back as a message: the
	// line's routing. A cell begun for it is told to stop instead.
	const route = messageOf(
		found.events,
		door,
		(event) => event.event === "routed",
	);
	let sent: Sent;
	try {
		sent = door.send({
			from: asked.hears,
			to: found.holder.address,
			text: takenText(asked.line),
			...(route === undefined ? {} : { supersedes: route }),
		});
	} catch (thrown) {
		return refused(
			"unsent",
			`${found.holder.address} couldn't be told the line was taken back: ${why(thrown)}. It still has it: take it back again once the mesh's folder can be written.`,
		);
	}
	keep(door.dir, {
		line: asked.line,
		event: "undone",
		msg: sent.short,
		id: sent.id,
		owner: found.holder.address,
		who: found.holder.who,
		at: timeOf(new Date(door.now())),
		...waited(door, asked.at),
	});
	return {
		void: {
			went: "taken",
			line: asked.line,
			address: found.holder.address,
			who: found.holder.who,
		},
	};
}
