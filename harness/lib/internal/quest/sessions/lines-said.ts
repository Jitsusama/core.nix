/**
 * What a machine says, beside a hypha's README, of the lines the
 * person typed to the hypha's sessions whose logs it keeps.
 *
 * A hypha a cell asked for closes on a session's word unless the
 * newest line the person typed in one of its sessions has no finished
 * reply (./wrote-in-another.ts), and that is read from each session's
 * log. A log is on one machine. On 18 December a hypha whose two
 * sessions kept their logs on two machines was refused its close on
 * both, each naming the other, and could be closed on neither.
 *
 * So each machine writes `attachments/lines-from-<machine>.json`,
 * which only it writes and its node shares as it does a machine's
 * sessions (./seat-sessions.ts; six seconds between two machines on
 * that day). A row is a session's id, the process it is said for and
 * one word: `never`, no line was typed to it; `answered`, its newest
 * typed line has a finished reply; `unanswered`, it has none. Never a
 * line's words or when it was typed. A session's own harness says its
 * word as it changes, with when its process first said one, in UTC
 * (extensions/quest-workflow/sessions/own-line-word.ts); a close says
 * what it read in the log of a session from before, with no time.
 *
 * A close that lacks a session's log believes a word only where every
 * machine that lists the session says one for the process it lists: a
 * listing's own start is its machine's local time and names no zone,
 * so two listings can't be put in order, and a listing with no word
 * may be of the newest process, on a harness from before this file.
 * One machine's word is believed alone; of several, the word of the
 * process that started last. A close's word is believed only of a
 * session listed detached, which takes no line, and only alone.
 * Anything else says nothing, and the close is refused as before.
 *
 * Known wrong. A word reaches another machine a few seconds after it
 * is written. The file is as open to a process of its account as a
 * log is. And a session that left the hypha and is typed to while it
 * extends another keeps its old word where its process runs a harness
 * from before this file, or on a machine that holds no copy of the
 * first hypha: that line is the other hypha's, which stays open over
 * it, while the read of a log that is here holds on it all the same.
 */

import { readdirSync } from "node:fs";
import { join } from "node:path";
import { ATTACHMENTS_FOLDER } from "../../../core/internal/quest/record.ts";
import type { QuestSession } from "../../../quest/types.ts";
import {
	namesAFile,
	textNow,
	WRITTEN_AT,
	writeIfUnchanged,
} from "../../carry/beside-record.ts";
import { thisMachine } from "../../machine/machine.ts";
import { isRecord } from "../../record.ts";
import type { LineWord } from "../../session/line-unanswered.ts";
import { withQuestLock } from "../io.ts";
import { readSeatSessions } from "./seat-sessions.ts";

/** The three words a machine may say, as a file holds them. */
const WORDS: readonly LineWord[] = ["never", "answered", "unanswered"];

/** A machine's word of one session. */
export interface LineSaid {
	readonly id: string;
	/** The process it is said for, as that machine lists the session. */
	readonly instance: string;
	readonly word: LineWord;
	/** When the process that says it first said a word, in UTC; none on a close's. */
	readonly since?: string;
}

/**
 * What the other machines say of a session: its `word`, or that none
 * is believed, with the machines that list it to `ask` the close of.
 */
export type SaidElsewhere =
	| { readonly word: LineWord }
	| { readonly ask: readonly string[] };

/** What opens and ends the name of a machine's file, by what it holds. */
const NAMED = {
	lines: { opens: "lines-from-", ends: ".json" },
	seat: { opens: "sessions-from-", ends: ".json" },
} as const;

/** Where `machine` says its words of the hypha at `questDir`. */
export function linesSaidPath(
	questDir: string,
	machine: string = thisMachine(),
): string {
	const { opens, ends } = NAMED.lines;
	return join(questDir, ATTACHMENTS_FOLDER, `${opens}${machine}${ends}`);
}

/** The machine a file of `kind` named `name` is of, where it is one's. */
function machineOf(name: string, kind: keyof typeof NAMED): string | undefined {
	const { opens, ends } = NAMED[kind];
	if (!name.startsWith(opens) || !name.endsWith(ends)) return undefined;
	const machine = name.slice(opens.length, -ends.length);
	return namesAFile(machine) ? machine : undefined;
}

/** The row `value` holds, where it is one. */
function rowIn(value: unknown): LineSaid | undefined {
	if (!isRecord(value)) return undefined;
	const { id, instance, word, since } = value;
	if (typeof id !== "string" || typeof instance !== "string") return undefined;
	const known = WORDS.find((one) => one === word);
	if (known === undefined) return undefined;
	const said = { id, instance, word: known };
	if (since === undefined) return said;
	return typeof since === "string" && WRITTEN_AT.test(since)
		? { ...said, since }
		: undefined;
}

/** The rows a file's `text` holds, or nothing where it is no such file. */
function rowsIn(text: string): LineSaid[] | undefined {
	let value: unknown;
	try {
		value = JSON.parse(text);
	} catch {
		// Cut short, or written by something else.
		return undefined;
	}
	if (!isRecord(value) || !Array.isArray(value.lines)) return undefined;
	const rows = value.lines.map(rowIn);
	return rows.every((row) => row !== undefined) ? rows : undefined;
}

/** Rows as their file holds them, in the order of their sessions' ids. */
function textOf(rows: readonly LineSaid[]): string {
	const lines = [...rows].sort((one, other) => (one.id < other.id ? -1 : 1));
	return `${JSON.stringify({ lines }, null, "\t")}\n`;
}

/**
 * Says `line` for `machine` beside the README at `questDir`, in the
 * place of what it said of that session before. Nothing is written
 * where the file already says it, nor where it can't be: a word left
 * unsaid only leaves a close elsewhere refused. Answers whether it
 * wrote. With `unlessOwn`, a word that session's own process said for
 * the same process is left as it is.
 */
export function sayLine(
	questDir: string,
	line: LineSaid,
	machine: string = thisMachine(),
	unlessOwn = false,
): boolean {
	const path = linesSaidPath(questDir, machine);
	try {
		return withQuestLock(questDir, () => {
			const there = textNow(path, "left");
			const rows = (there === undefined ? undefined : rowsIn(there)) ?? [];
			const before = rows.find((row) => row.id === line.id);
			const own =
				before?.since !== undefined && before.instance === line.instance;
			if (unlessOwn && own) return false;
			const next = textOf([...rows.filter((row) => row !== before), line]);
			return next !== there && writeIfUnchanged(path, there, next, "left");
		});
	} catch {
		// No folder to write in, a record that takes no write, or a file
		// there that can't be opened: the word stays unsaid.
		return false;
	}
}

/**
 * Says for `machine` what a close read in the log of a session from
 * before, by this machine's own `listing` of it: only of a session it
 * lists detached, for the process it lists, and never over a word that
 * process said itself. Answers whether it wrote.
 */
export function sayLineAtClose(
	questDir: string,
	listing: QuestSession | undefined,
	word: LineWord,
	machine: string = thisMachine(),
): boolean {
	if (listing?.status !== "detached" || listing.instanceId === undefined) {
		return false;
	}
	if (listing.process === undefined) return false;
	if (hostOf(listing.process.hostId) !== machine) return false;
	const line = { id: listing.id, instance: listing.instanceId, word };
	return sayLine(questDir, line, machine, true);
}

/**
 * The machine a listing's process names, as a machine's file names
 * it: a host's first label, as a machine with no node is named.
 */
function hostOf(hostId: string): string {
	return hostId.split(".")[0] || hostId;
}

/** What the machines say and list of one session, each by its machine. */
interface Told {
	readonly listings: Map<string, QuestSession>;
	readonly rows: Map<string, LineSaid>;
	/** Whether something beside the README couldn't be read as what it is. */
	readonly doubted: boolean;
}

/**
 * What the files beside the README at `questDir` and the README's own
 * list, `readme`, say and list of `session`. A second copy of a
 * machine's words, as a node keeps beside a file two machines wrote,
 * is doubt: neither is known to be the newer.
 */
function toldOf(
	questDir: string,
	session: string,
	readme: readonly QuestSession[],
): Told {
	const listings = new Map<string, QuestSession>();
	const rows = new Map<string, LineSaid>();
	let doubted = false;
	// Two listings read as one machine's are two machines of one name.
	const lists = (machine: string, one: QuestSession) => {
		const before = listings.get(machine);
		if (before && before.instanceId !== one.instanceId) doubted = true;
		listings.set(machine, one);
	};
	for (const one of readme.filter((listed) => listed.id === session)) {
		if (one.process === undefined) doubted = true;
		else lists(hostOf(one.process.hostId), one);
	}
	let names: string[];
	try {
		names = readdirSync(join(questDir, ATTACHMENTS_FOLDER));
	} catch {
		// Nothing beside the README to read: no machine says a word.
		return { listings, rows, doubted: true };
	}
	for (const name of names) {
		const seat = machineOf(name, "seat");
		const lines = machineOf(name, "lines");
		try {
			if (seat !== undefined) {
				const kept = readSeatSessions(questDir, seat);
				const one = kept?.sessions.find((listed) => listed.id === session);
				if (kept === undefined) doubted = true;
				else if (one !== undefined) lists(seat, one);
			} else if (lines !== undefined) {
				const text = textNow(join(questDir, ATTACHMENTS_FOLDER, name), "left");
				const said = text === undefined ? undefined : rowsIn(text);
				const row = said?.find((line) => line.id === session);
				if (said === undefined) doubted = true;
				else if (row !== undefined) rows.set(lines, row);
			} else if (name.startsWith(NAMED.lines.opens)) {
				doubted = true;
			}
		} catch {
			// There and not to be opened: what it says is not known.
			doubted = true;
		}
	}
	return { listings, rows, doubted };
}

/**
 * What the other machines say of `session`, one of the hypha at
 * `questDir` whose log this machine, `here`, lacks: the word of the
 * one machine that holds it, or of the process that started last
 * where several do, where every machine that lists the session says a
 * word for the process it lists. Else the machines other than this
 * one that list it, to ask the close of. `readme` is the README's
 * sessions as this machine reads them.
 */
export function saidElsewhere(
	questDir: string,
	session: string,
	readme: readonly QuestSession[],
	here: string = thisMachine(),
): SaidElsewhere {
	const { listings, rows, doubted } = toldOf(questDir, session, readme);
	const ask = {
		ask: [...listings.keys()].filter((machine) => machine !== here).sort(),
	};
	if (doubted || listings.size === 0) return ask;
	const alone = new Set([...listings.keys(), ...rows.keys()]).size === 1;
	for (const [machine, listing] of listings) {
		const row = rows.get(machine);
		if (row === undefined || row.instance !== listing.instanceId) return ask;
		// A close's word: only of a session that takes no line, and alone.
		if (row.since === undefined && !(alone && listing.status === "detached")) {
			return ask;
		}
	}
	const [first, ...rest] = [...rows.values()];
	if (first === undefined) return ask;
	if (alone) return { word: first.word };
	const starts = [first, ...rest].map((row) =>
		row.since === undefined ? Number.NaN : Date.parse(row.since),
	);
	const last = Math.max(...starts);
	if (Number.isNaN(last)) return ask;
	const newest = [first, ...rest].filter((_, at) => starts[at] === last);
	return newest.length === 1 && newest[0] ? { word: newest[0].word } : ask;
}
