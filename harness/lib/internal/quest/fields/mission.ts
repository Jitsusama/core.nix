/**
 * What a quest's cell is for and what ends it, kept in its README's
 * front matter: `purpose`, then `done-when` or `standing`, and beside
 * them who last stated it, when, and how often it was stated anew.
 *
 * Joel, 12 December 2026: «cell purpose is well understood and clear
 * based upon connectedness, value being delivered, and focus on its
 * mission somehow». A cell is its quest: a session rolled, carried to
 * another machine or opened again is the same cell, so the statement
 * lives with the quest and not with a session. Either the cell's
 * starter or the cell may state it, and the newest statement is the
 * one read, whoever made it; each one stated anew is counted, so a
 * reader sees how often a cell reworded itself.
 *
 * It records and judges nothing. A statement is held whole or not at
 * all: each text is one line of at most 240 bytes, with no control
 * character and no credential, so a node never reads a cut purpose,
 * and a statement out of those bounds is refused to its writer with
 * the bound and how far past it the text runs. One a hand wrote
 * without who and when reads as none.
 *
 * One text past the bound is kept: a sentence whose closing full stop
 * alone is the byte past it, which is kept without that stop. Every
 * word of it stands, and it is said between quotes wherever it is
 * read. A writer measures a sentence by eye and the bound counts its
 * stop: one on 18 December wrote an end of 240 characters and a full
 * stop, and was refused for 241 bytes.
 */

import { isPlainLine } from "../../plain-line.ts";
import { scrubSecrets } from "../../secrets/secrets.ts";
import { drawsAsNothing } from "../../unseen.ts";

/** The most bytes of UTF-8 a purpose or an end holds. */
export const MISSION_MOST_BYTES = 240;

/** What a cell with no end by design stands as. */
const STANDINGS = ["keeper", "owner", "lead"] as const;

/** One of the three words a standing cell stands as. */
export type Standing = (typeof STANDINGS)[number];

/** What ends a mission: something said, or nothing by design. */
export type MissionEnd =
	| { readonly when: string }
	| { readonly standing: Standing };

/** What a writer states: what the cell is for, and what ends it. */
export interface Stated {
	/** What the cell is for, in one plain sentence. */
	readonly purpose: string;
	readonly end: MissionEnd;
}

/** A quest's mission as its README keeps it. */
export interface Mission extends Stated {
	/** Who last stated it: whoever started the cell, or the cell. */
	readonly by: "starter" | "cell";
	/** When it was last stated, as an ISO time. */
	readonly at: string;
	/** How many times it was stated anew since the first. */
	readonly changes: number;
}

/** The front matter fields a mission is kept in. */
export const MISSION_FIELDS = [
	"purpose",
	"done-when",
	"standing",
	"mission-by",
	"mission-at",
	"mission-changes",
] as const;

/** Whether a code point is a control character: C0, delete or C1. */
const isControl = (point: number) =>
	point < 0x20 || (point >= 0x7f && point <= 0x9f);

/**
 * `said` on one line: each break and run of blanks one blank, every
 * other control character gone, nothing blank at either end. A line
 * of plain words is asked for first and answered as it came
 * (plain-line.ts): it holds none of these.
 */
function oneLine(said: string): string {
	if (isPlainLine(said)) return said;
	let line = "";
	for (const mark of said.replace(/\s+/gu, " ")) {
		if (!isControl(mark.codePointAt(0) ?? 0)) line += mark;
	}
	return line.replace(/ {2,}/gu, " ").trim();
}

const bytesOf = (line: string) => Buffer.byteLength(line, "utf8");

/** The full stop that closes a sentence, one byte of it. */
const FULL_STOP = ".";

/**
 * `said` as a statement keeps it, on one line with no control
 * character and no credential, or why it can't be kept. A credential
 * is said as its kind, and the line is measured as it is then kept:
 * without its closing full stop, where that alone is past the bound.
 */
export function missionLine(
	said: string,
): { readonly line: string } | { readonly refused: string } {
	const line = oneLine(scrubSecrets(oneLine(said)).text);
	if (line === "") {
		return { refused: "it says nothing; say it in one sentence" };
	}
	const past = bytesOf(line) - MISSION_MOST_BYTES;
	if (past <= 0) return { line };
	if (past === FULL_STOP.length && line.endsWith(FULL_STOP)) {
		// A blank the stop stood after would leave the line no kept one.
		return { line: line.slice(0, -FULL_STOP.length).trimEnd() };
	}
	return {
		refused: `it is ${bytesOf(line)} bytes on one line, ${past} past the most a node reads, ${MISSION_MOST_BYTES}; say it in one shorter sentence`,
	};
}

/** Whether `word` is one a standing cell stands as. */
export function isStanding(word: unknown): word is Standing {
	return (STANDINGS as readonly unknown[]).includes(word);
}

/**
 * Whether `text` is one a statement holds as it lies: one line within
 * the bound. Its credentials were put out of sight as it was written,
 * and no reading looks for them again.
 */
const isKept = (text: unknown): text is string =>
	typeof text === "string" &&
	text !== "" &&
	oneLine(text) === text &&
	bytesOf(text) <= MISSION_MOST_BYTES;

/** The end `fields` state, or nothing where they state none or both. */
function endFrom(fields: Record<string, unknown>): MissionEnd | undefined {
	const when = fields["done-when"];
	const standing = fields.standing;
	if (when === undefined) {
		return isStanding(standing) ? { standing } : undefined;
	}
	return standing === undefined && isKept(when) ? { when } : undefined;
}

/**
 * The mission a README's front matter states among its `extra`
 * fields, or nothing where it states none or states one not whole.
 */
export function missionFrom(extra: unknown): Mission | undefined {
	if (typeof extra !== "object" || extra === null || Array.isArray(extra)) {
		return undefined;
	}
	const fields = extra as Record<string, unknown>;
	const purpose = fields.purpose;
	const end = endFrom(fields);
	const by = fields["mission-by"];
	const at = fields["mission-at"];
	const changes = fields["mission-changes"];
	if (!isKept(purpose) || end === undefined) return undefined;
	if (by !== "starter" && by !== "cell") return undefined;
	const stated = typeof at === "string" ? Date.parse(at) : Number.NaN;
	if (Number.isNaN(stated)) return undefined;
	if (!Number.isSafeInteger(changes) || (changes as number) < 0) {
		return undefined;
	}
	return {
		purpose,
		end,
		by,
		at: new Date(stated).toISOString(),
		changes: changes as number,
	};
}

/**
 * The mission a presence says, in the five keys a node reads, or
 * nothing where it says none or says one not whole: held to the very
 * bounds a README's is, so nothing reads on disk as more than a
 * quest could have stated.
 */
export function missionHeld(said: unknown): Mission | undefined {
	if (typeof said !== "object" || said === null || Array.isArray(said)) {
		return undefined;
	}
	const { purpose, end, by, at, changes } = said as Record<string, unknown>;
	if (typeof end !== "object" || end === null || Array.isArray(end)) {
		return undefined;
	}
	const { when, standing } = end as Record<string, unknown>;
	return missionFrom({
		purpose,
		"done-when": when,
		standing,
		"mission-by": by,
		"mission-at": at,
		"mission-changes": changes,
	});
}

const sameEnd = (one: MissionEnd, other: MissionEnd) =>
	"when" in one
		? "when" in other && one.when === other.when
		: "standing" in other && one.standing === other.standing;

/**
 * `extra` stating `stated` as said by `by` at `at`, counted as one
 * more change where a whole mission already stood, or nothing where
 * it already states the same, whoever says it again.
 */
export function withMission(
	extra: Record<string, unknown> | undefined,
	stated: Stated,
	by: Mission["by"],
	at: string,
): Record<string, unknown> | undefined {
	const before = missionFrom(extra);
	if (
		before !== undefined &&
		before.purpose === stated.purpose &&
		sameEnd(before.end, stated.end)
	) {
		return undefined;
	}
	const rest = Object.fromEntries(
		Object.entries(extra ?? {}).filter(
			([field]) => !(MISSION_FIELDS as readonly string[]).includes(field),
		),
	);
	return {
		...rest,
		purpose: stated.purpose,
		...("when" in stated.end
			? { "done-when": stated.end.when }
			: { standing: stated.end.standing }),
		"mission-by": by,
		"mission-at": at,
		"mission-changes": before === undefined ? 0 : before.changes + 1,
	};
}

/**
 * The marks that draw as nothing and that words are written with: the
 * two joiners of scripts and emoji, and the two selectors of an
 * emoji's look. They are left as they lie.
 */
const WRITTEN_WITH: ReadonlySet<number> = new Set([
	0x200c, 0x200d, 0xfe0e, 0xfe0f,
]);

/**
 * Whether `mark` is one nobody sees and a model still reads: whatever
 * draws as nothing (../../unseen.ts) but what words are written with.
 */
const isUnseen = (mark: string, point: number) =>
	drawsAsNothing(mark) && !WRITTEN_WITH.has(point);

/**
 * `text` as JSON quotes it, so a quote within it can't close the one
 * around it and pass for the words that follow, with each character
 * nobody sees said by its number, so none is read unseen.
 */
export function quoted(text: string): string {
	let said = "";
	for (const mark of JSON.stringify(text)) {
		const point = mark.codePointAt(0) ?? 0;
		if (!isUnseen(mark, point)) said += mark;
		else if (point > 0xffff) said += `\\u{${point.toString(16)}}`;
		else said += `\\u${point.toString(16).padStart(4, "0")}`;
	}
	return said;
}

/**
 * A statement on one line, as a report, a Journey entry and a
 * session's prompt say it, each text quoted (`quoted`).
 */
export function missionSaid(stated: Stated): string {
	const purpose = quoted(stated.purpose);
	return "when" in stated.end
		? `${purpose}; done when ${quoted(stated.end.when)}`
		: `${purpose}; standing, as its ${stated.end.standing}`;
}
