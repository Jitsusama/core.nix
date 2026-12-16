/**
 * What a cell that ends unfinished leaves to the cells of its mission:
 * its remains.
 *
 * A cell's end is autolysis, what it held returning to its work (core's
 * glossary). Until 16 December 2026 a cell that had not finished ended
 * on a lead's order or by a hand and what it held went nowhere: four
 * cells closed that week with something the person had asked for
 * undelivered, each judging itself alone. So a cell that ends itself
 * first puts what it holds, as one question, to the cells live on its
 * mission, and ends once one of them answers: the web takes it up, or
 * says the cell should carry on. Here are the words of that question,
 * what the cell keeps of having put it, who took it up, and the line
 * its end is kept as.
 *
 * The person has their say first where the record says the work was
 * theirs and nothing is known to have reached them (Joel, 14 December:
 * «i just don't like undelivered things being closed without me having
 * a say»). A record that names nobody is read as theirs only where no
 * cell is live on the mission to answer for it: a cell another cell
 * started keeps no asker in its record yet, and a row for every such
 * end would be noise where its web can judge.
 *
 * The question's words are the cell's own beside counts of its record;
 * nothing a stranger wrote goes in.
 */

import {
	mkdirSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { isRecord } from "../internal/record.ts";
import { isAddress } from "./address.ts";
import type { Message } from "./message.ts";
import type { OpenOnQuest } from "./open-on-quest.ts";
import type { OwnReading } from "./own-reading.ts";

/** The most cells of its web a cell's remains are put to. */
export const MOST_PUT_TO = 3;

/** How long remains wait on an answer before they are read as untaken. */
export const UNTAKEN_AFTER_MS = 2 * 60 * 60_000;

/** How many of its own lines a cell's remains carry, and how long each. */
const MOST_OWN_LINES = 5;
const MOST_LINE_CHARS = 300;

/** How remains open, which a reader tells them by. */
const REMAINS_OPEN = "REMAINS OF A CELL ENDING UNFINISHED. ";

/** What a cell holds as it ends unfinished. */
export interface Remains {
	/** The address it signs with. */
	readonly cell: string;
	/** Its quest, where it is on one. */
	readonly quest?: string;
	/** What its quest's record holds open, by kind, where it is on one. */
	readonly open?: Pick<
		OpenOnQuest,
		"planUnchecked" | "liveChildren" | "changes" | "waiting"
	>;
	/** What it learnt that no record says, in its own words. */
	readonly learnt: readonly string[];
	/** What it leaves undone and where each stands, in its own words. */
	readonly undone: readonly string[];
}

/**
 * A count and its noun, as «1 open change» or «3 open changes»; one
 * that could not be read is said as not known, never as none.
 */
const counted = (count: number | undefined, one: string, many: string) =>
	count === undefined
		? `${many} not known`
		: `${count} ${count === 1 ? one : many}`;

/** A cell's own lines as they are carried: on one line each, cut to their bound. */
export function ownLines(lines: readonly string[] | undefined): string[] {
	return (lines ?? [])
		.map((line) => line.replace(/\s+/gu, " ").trim())
		.filter((line) => line !== "")
		.slice(0, MOST_OWN_LINES)
		.map((line) =>
			line.length > MOST_LINE_CHARS
				? `${line.slice(0, MOST_LINE_CHARS - 1)}…`
				: line,
		);
}

/** The cell's own words, each kind under its name, or that it left none. */
function ownWords(remains: Remains): string {
	const learnt = ownLines(remains.learnt);
	const undone = ownLines(remains.undone);
	if (learnt.length === 0 && undone.length === 0) {
		return "It left no words of its own.";
	}
	return [
		learnt.length > 0 && `What it learnt: ${learnt.join(" | ")}`,
		undone.length > 0 && `What it leaves undone: ${undone.join(" | ")}`,
	]
		.filter((one) => one !== false)
		.join(" ");
}

/**
 * A cell's remains as the one question it puts to its web: who ends,
 * on which quest, what its record holds open, its own words, and what
 * an answer means.
 */
export function remainsSaid(remains: Remains): string {
	const open = remains.open;
	const record =
		remains.quest === undefined
			? "It is on no quest, so no record holds anything of it."
			: `Its quest ${remains.quest} holds open ${counted(open?.planUnchecked, "unchecked plan item", "unchecked plan items")}, ${counted(open?.liveChildren, "live quest under it", "live quests under it")}, ${counted(open?.changes, "open change", "open changes")} and ${counted(open?.waiting, "row waiting on the person", "rows waiting on the person")}; the quest is left open, not sealed.`;
	return [
		`${REMAINS_OPEN}${remains.cell} means to end itself with its work unfinished: nothing flows to it and nothing holds it.`,
		record,
		ownWords(remains),
		"ONE ANSWER: say what of this you take up, or that it should carry on and with what. It ends once one cell answers; with no answer in two hours it puts this to the network as a need.",
	].join(" ");
}

/** Whether `text` opens as a cell's remains do. */
export function isRemainsSaid(text: string): boolean {
	return text.startsWith(REMAINS_OPEN);
}

/**
 * Whether the person has their say before the session `reading`
 * counts ends unfinished, with `web` cells live on its mission: where
 * its record names the person and not every landing it holds is known
 * as reached, and where it names nobody and no cell is live to answer
 * for it. Never for a cell's ask, nor for a session on no quest, whose
 * record holds nothing of the person's.
 */
export function hisSayFirst(reading: OwnReading, web: number): boolean {
	const { reached, mergedOnly, unknown } = reading.landed;
	const all = reached + mergedOnly + unknown;
	const delivered = all > 0 && reached === all;
	if (reading.asker.by === "person") return !delivered;
	if (reading.asker.by === "nobody") return !delivered && web === 0;
	return false;
}

/** What a cell keeps of having put its remains. */
export interface RemainsKept {
	/** The id of the question they went as. */
	readonly id: string;
	/** The cells they were put to, by address. */
	readonly to: readonly string[];
	/** When, as a UTC ISO time. */
	readonly at: string;
	/** Whether its web was asked, or the network as a need. */
	readonly by: "web" | "need";
}

/** A session's id as a file is named by it: nothing a path is read from. */
const SESSION = /^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$/u;

/** The file of `dir` a session's remains are kept in, or none for no plain id. */
function remainsFile(dir: string, session: string): string | undefined {
	return SESSION.test(session)
		? join(dir, "remains", `${session}.json`)
		: undefined;
}

/**
 * Keep that `session` put its remains, in `dir`, written whole under a
 * name beside it and renamed in. Whether it was kept.
 */
export function keepRemains(
	dir: string,
	session: string,
	kept: RemainsKept,
): boolean {
	const file = remainsFile(dir, session);
	if (file === undefined) return false;
	try {
		mkdirSync(join(dir, "remains"), { recursive: true });
		writeFileSync(`${file}.new`, `${JSON.stringify(kept)}\n`);
		renameSync(`${file}.new`, file);
		return true;
	} catch {
		// A folder that can't be written keeps nothing, and the caller
		// puts no remains it could not find again.
		return false;
	}
}

/**
 * What `session` kept of having put its remains, or nothing where it
 * kept none or the file holds what such a record never does.
 */
export function remainsKept(
	dir: string,
	session: string,
): RemainsKept | undefined {
	const file = remainsFile(dir, session);
	if (file === undefined) return undefined;
	let kept: unknown;
	try {
		kept = JSON.parse(readFileSync(file, "utf8"));
	} catch {
		// None kept, or a torn file: nothing was put that can be found.
		return undefined;
	}
	if (!isRecord(kept)) return undefined;
	const { id, to, at, by } = kept;
	if (typeof id !== "string" || id === "") return undefined;
	if (typeof at !== "string" || Number.isNaN(Date.parse(at))) return undefined;
	if (by !== "web" && by !== "need") return undefined;
	if (!Array.isArray(to)) return undefined;
	return {
		id,
		to: to.filter(
			(address): address is string =>
				typeof address === "string" && isAddress(address),
		),
		at,
		by,
	};
}

/**
 * Keep that `session` laid the row for the person's say `at`, a UTC
 * ISO time, so a row they settled is told from one never laid.
 * Whether it was kept.
 */
export function keepRowLaid(dir: string, session: string, at: string): boolean {
	const file = remainsFile(dir, session);
	if (file === undefined) return false;
	try {
		mkdirSync(join(dir, "remains"), { recursive: true });
		writeFileSync(`${file}.row`, `${at}\n`);
		return true;
	} catch {
		// Unkept, the row is laid again at the next call, under the same
		// name, so the person still reads one.
		return false;
	}
}

/** When `session` laid the row for the person's say, or nothing where it laid none. */
export function rowLaid(dir: string, session: string): string | undefined {
	const file = remainsFile(dir, session);
	if (file === undefined) return undefined;
	try {
		const at = readFileSync(`${file}.row`, "utf8").trim();
		return Number.isNaN(Date.parse(at)) ? undefined : at;
	} catch {
		// None laid.
		return undefined;
	}
}

/**
 * Forget that `session` put its remains and laid its row, as it ends
 * or carries on.
 */
export function dropRemains(dir: string, session: string): void {
	const file = remainsFile(dir, session);
	if (file === undefined) return;
	rmSync(file, { force: true });
	rmSync(`${file}.row`, { force: true });
}

/**
 * The cell that took up the remains `kept`, among `messages`: whoever
 * first answered their question, other than the session going by
 * `own` addresses, with more than a proposal.
 */
export function takenBy(
	messages: readonly Message[],
	kept: RemainsKept,
	own: readonly string[],
): string | undefined {
	const mine = new Set(own);
	return messages.find(
		(message) =>
			message.re === kept.id &&
			!mine.has(message.from) &&
			message.proposes !== true &&
			isAddress(message.from),
	)?.from;
}

/** A cell's end by its own hand, as the machine's record keeps it. */
export interface EndLine {
	readonly kind: "end";
	readonly session: string;
	readonly cell: string;
	/** When it ended itself: a UTC ISO time. */
	readonly at: string;
	readonly by: "itself";
	readonly quest: string | null;
	/** Who its quest's record names as asker, as a kind. */
	readonly asker: OwnReading["asker"]["by"];
	/** How many things its quest's record held open. */
	readonly open: number;
	/** The id of the question its remains went as. */
	readonly remains: string | null;
	readonly put_to: readonly string[];
	readonly put_by: RemainsKept["by"] | null;
	/** The cell that answered them. */
	readonly taken_by: string | null;
	/** One, where the person had their say before it ended. */
	readonly his_say: number;
}

/** The line the end of `ended.session` is kept as. */
export function endLine(ended: {
	readonly session: string;
	readonly cell: string;
	/** When, in milliseconds. */
	readonly at: number;
	readonly quest: string | undefined;
	readonly reading: OwnReading;
	readonly kept: RemainsKept | undefined;
	readonly takenBy: string | undefined;
	readonly hisSay: boolean;
}): EndLine {
	return {
		kind: "end",
		session: ended.session,
		cell: ended.cell,
		at: new Date(ended.at).toISOString(),
		by: "itself",
		quest: ended.quest ?? null,
		asker: ended.reading.asker.by,
		open: Math.max(0, Math.trunc(ended.reading.open)),
		// A need no cell works on went as no message, so it names none.
		remains: ended.kept?.id || null,
		put_to: ended.kept?.to ?? [],
		put_by: ended.kept?.by ?? null,
		taken_by: ended.takenBy ?? null,
		his_say: ended.hisSay ? 1 : 0,
	};
}
