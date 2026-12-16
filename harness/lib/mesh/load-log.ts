/**
 * A cell's load read back from its session's log, so a day's measure
 * needs nothing a session wrote for it: the log already keeps each note
 * the mesh handed over, each model call and what the session's person
 * typed.
 *
 * A log is read a line at a time, in order. Three kinds of line say
 * something of load:
 *
 * - a note of the mesh (`custom_message`, `mesh`): its details hold the
 *   messages handed over in full, the ids of those glanced at, whether
 *   it asked a run, and, from a harness that says so, which of them
 *   bear on nothing the cell holds;
 * - a digest of glances alone (`custom_message`, `mesh-glances`), and
 *   the entry of what was shed (`custom`, `mesh-shed`);
 * - a model call (`message` of the assistant), which ends a run where
 *   it stops for anything but a tool.
 *
 * A run is started by the first thing since the last run ended that
 * could start one: a note that asked a run is another cell's, a line
 * the harness wrote for itself (it opens «[Automated message») is the
 * cell's own, any other user line is its person's, and a run nothing
 * here explains is the cell's own, as one a job's result started is.
 * What arrives while a run is under way starts nothing.
 *
 * Most of a log is model calls, each a long line, so one is read by
 * its two ends and never parsed: the head names the entry and its
 * time, and how the call stopped is the last `stopReason` the line
 * names, since what a call's content holds of those words is escaped
 * and what follows it (its times, and what its provider dropped) names
 * none.
 *
 * The cell a line belongs to is the quest the session had loaded then,
 * by the six characters its address is (address.ts), or the session's
 * own address where it had none. Two sessions on one quest are so
 * counted as one cell, though only one of them signs with its address.
 */

import { isRecord } from "../internal/record.ts";
import type { LoadMark, Starter } from "./load.ts";

/** The marks a line gives, and the cell they are counted to. */
export interface CellMarks {
	readonly cell: string;
	readonly marks: readonly LoadMark[];
}

/** A reader of one session's log. */
export interface LoadLogReader {
	/** What one line of the log says of load, in the log's order. */
	line(line: string): CellMarks;
}

/** The customType of the log entry for what was kept out of a cell's context. */
export const SHED = "mesh-shed";

/** How a line opens where it is a message of the model's or the person's. */
const MESSAGE_HEAD = '{"type":"message"';

/** How far into a line its entry's kind, time and role are looked for. */
const HEAD_CHARS = 200;

/** What names how a model call stopped. */
const STOP = '"stopReason":"';

/** How a model call stopped where it goes on to run a tool. */
const FOR_A_TOOL = "toolUse";

/** How a line the harness wrote in the person's place opens. */
const AUTOMATED = "[Automated message";

/** How many characters of a quest's id are its address. */
const ADDRESS_CHARS = 6;

/** How many characters of a session's id are its own address. */
const SESSION_ADDRESS_CHARS = 8;

const TIME = /"timestamp":"([^"]+)"/u;

/** The kinds of entry a note of the mesh is kept as. */
const NOTES = [
	'"customType":"mesh"',
	'"customType":"mesh-glances"',
	`"customType":"${SHED}"`,
];

/** A session's own address: the last eight characters of its id. */
export function sessionAddress(session: string): string {
	return session.slice(-SESSION_ADDRESS_CHARS).toUpperCase();
}

/**
 * A reader of the log of `session`, which counts to the session's own
 * address until a line says a quest is loaded.
 */
export function createLoadLogReader(session: string): LoadLogReader {
	let cell = sessionAddress(session);
	// Whether a run is under way, and what started it or will start the next.
	let running = false;
	let starter: Starter | undefined;

	const called = (line: string, head: string): LoadMark[] => {
		const at = timeOf(head);
		if (at === undefined) return [];
		const by = starter ?? "own";
		const marks: LoadMark[] = running
			? [{ kind: "called", at, by }]
			: [
					{ kind: "ran", at, by },
					{ kind: "called", at, by },
				];
		running = line.startsWith(FOR_A_TOOL, line.lastIndexOf(STOP) + STOP.length);
		if (running) starter = by;
		else starter = undefined;
		return marks;
	};

	const typed = (line: string): LoadMark[] => {
		if (!running && starter === undefined) {
			starter = userText(line).startsWith(AUTOMATED) ? "own" : "person";
		}
		return [];
	};

	const loaded = (line: string): LoadMark[] => {
		const data = parsed(line)?.data;
		if (!isRecord(data)) return [];
		cell =
			typeof data.questId === "string" && data.questId.length > 0
				? data.questId.slice(-ADDRESS_CHARS)
				: sessionAddress(session);
		return [];
	};

	const noted = (line: string): LoadMark[] => {
		const entry = parsed(line);
		const at = Date.parse(String(entry?.timestamp));
		if (!entry || !Number.isFinite(at)) return [];
		if (entry.type === "custom" && entry.customType === SHED) {
			const shed = countOf(entry.data, "shed");
			return shed > 0 ? [{ kind: "shed", at, shed }] : [];
		}
		if (entry.type !== "custom_message") return [];
		const heard = countOf(entry.details, "messages");
		const glanced = countOf(entry.details, "glanced");
		const asked =
			entry.customType === "mesh" &&
			isRecord(entry.details) &&
			entry.details.turn === true;
		if (asked && !running && starter === undefined) starter = "others";
		if (heard + glanced === 0 && !asked) return [];
		const beside = countOf(entry.details, "beside");
		const awaited = Math.min(heard, awaitedOf(entry.details));
		return [{ kind: "handed", at, heard, awaited, beside, glanced, asked }];
	};

	const read = (line: string): LoadMark[] => {
		const head = line.slice(0, HEAD_CHARS);
		if (line.startsWith(MESSAGE_HEAD)) {
			if (head.includes('"role":"assistant"')) return called(line, head);
			return head.includes('"role":"user"') ? typed(line) : [];
		}
		if (head.includes('"customType":"quest-workflow"')) return loaded(line);
		return NOTES.some((kind) => head.includes(kind)) ? noted(line) : [];
	};

	return { line: (line) => ({ marks: read(line), cell }) };
}

/**
 * How a note says why it handed over a message the cell had asked
 * for (attention.ts): an answer to it, or word from the cell it rests
 * blocked on. Whatever damping added follows these words.
 */
const AWAITED = ["answering this peer", "from the peer this peer rests"];

/** How many of a note's messages its `why` says the cell had asked for. */
function awaitedOf(details: unknown): number {
	const why = isRecord(details) ? details.why : undefined;
	if (!Array.isArray(why)) return 0;
	return why.filter(
		(one) =>
			typeof one === "string" && AWAITED.some((words) => one.startsWith(words)),
	).length;
}

/** How many things the list under `key` of a record holds, none where it has none. */
function countOf(record: unknown, key: string): number {
	const list = isRecord(record) ? record[key] : undefined;
	return Array.isArray(list) ? list.length : 0;
}

/** A line as the record it holds, or nothing where it holds none. */
function parsed(line: string): Record<string, unknown> | undefined {
	try {
		const entry: unknown = JSON.parse(line);
		return isRecord(entry) ? entry : undefined;
	} catch {
		// A line cut off mid-write, as a log's last may be, says nothing.
		return undefined;
	}
}

/** The time an entry's head gives, in milliseconds. */
function timeOf(head: string): number | undefined {
	const at = Date.parse(TIME.exec(head)?.[1] ?? "");
	return Number.isFinite(at) ? at : undefined;
}

/** The words of a user's line, as far as they tell who wrote it. */
function userText(line: string): string {
	const message = parsed(line)?.message;
	const content = isRecord(message) ? message.content : undefined;
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return "";
	const first = content.find(
		(part): part is Record<string, unknown> =>
			isRecord(part) && typeof part.text === "string",
	);
	return typeof first?.text === "string" ? first.text : "";
}
