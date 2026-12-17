/**
 * Overlaps: cells on the same work, each told so by its own harness,
 * and what each then says it holds of it.
 *
 * Joel, 14 December: «cells are able to coordinate to reduce overlap
 * of work, reduce the amount of work that conflicts with each other».
 * On 9 December he found several sessions on one quest himself; on 16
 * December his home node listed three quests with more than one live
 * session (22, 4 and 2 of them), on up to four machines a quest, and no
 * record anywhere said who held what. A session was told of another on
 * its quest only at a load, only for a process on its own machine, by
 * a session id with no address to write to
 * (extensions/quest-workflow/peers.ts), and whatever the two then
 * agreed stood in their talk alone, where no third cell and no count
 * could read it. So a clash was settled by a hub's ruling, or not.
 *
 * Here a session's harness tells it which live sessions are on its
 * quest, on any machine, by address, and gives the rule the cells
 * settle by with no hub: one holds the whole and the others end or
 * take a named part, or each holds a named part of one purpose. Each
 * says its side once (`mesh_settle`), and that is a line of the quest's
 * own record, in a file a machine under its attachments
 * (`overlaps-from-<machine>.jsonl`), which each machine alone writes
 * and every machine the quest is shared with reads. A quest is settled
 * when every live session on it has said, at most one says it holds
 * the whole, and not all say they hold none.
 *
 * It is a mirror with a rule, never a referee: nothing here rules,
 * names an owner or stops a session, and a session that has said its
 * side hears of the quest again only where what was said clashes with
 * its own. What a line records is who was told, by whom it was found
 * and what each said, so a measure reads how many overlaps the cells
 * found and settled themselves and how long each stood.
 *
 * The words a session is told are fixed sentences that only a quest's
 * id, addresses, machine names and counts fill. What a cell says it
 * holds is its own words: they are kept in the record and said to
 * another session only in the tool's answer, quoted on one line and
 * cut, never in the standing note.
 */

import { appendFileSync, mkdirSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { ATTACHMENTS_FOLDER } from "../core/internal/quest/record.ts";
import { thisMachine } from "../internal/machine/machine.ts";
import { isRecord } from "../internal/record.ts";
import { isAddress } from "./address.ts";
import { cutWhole, isName, oneLine, plainQuotes } from "./one-line.ts";

/** What a cell says it holds of what it shares with another. */
export const STANCES = ["whole", "part", "none"] as const;

/** One of {@link STANCES}. */
export type Stance = (typeof STANCES)[number];

/**
 * Who found an overlap: the cell's own harness, the cells in their own
 * talk, a hub (a steward, an orchestrator, a lead), the person, or a
 * merge that clashed.
 */
export const FINDERS = ["harness", "cells", "hub", "person", "merge"] as const;

/** One of {@link FINDERS}. */
export type Finder = (typeof FINDERS)[number];

/** What an overlap is about when it is the quest itself that is shared. */
export const ABOUT_QUEST = "quest";

/** The most characters of what a cell says it holds that a line keeps. */
export const MOST_HOLDS_CHARS = 300;

/** The most characters of what an overlap is about that a line keeps. */
export const MOST_ABOUT_CHARS = 120;

/** The most cells a line names as those the overlap is with. */
export const MOST_WITH = 32;

/** The most bytes a line of the record takes, its break counted. */
export const MOST_LINE_BYTES = 4096;

/** The most other sessions a telling names by address. */
const MOST_NAMED = 4;

/** What every line of the record says. */
interface Line {
	/** When, as a UTC ISO time. */
	readonly at: string;
	/** The quest whose record holds the line. */
	readonly quest: string;
	/** The address the cell signed with. */
	readonly cell: string;
	/** Its pi session's id. */
	readonly session: string;
	/** What is shared: {@link ABOUT_QUEST}, or the cells' words for it. */
	readonly about: string;
	/** The addresses of the cells it is shared with. */
	readonly with: readonly string[];
}

/** A cell's harness told it of an overlap. */
export interface Told extends Line {
	readonly kind: "told";
}

/** A cell said what it holds of what is shared. */
export interface Holds extends Line {
	readonly kind: "holds";
	readonly how: Stance;
	/** What it holds from now, in its own words. */
	readonly holds: string;
	/** Who found the overlap. */
	readonly found: Finder;
}

/** One line of a quest's record of overlaps. */
export type OverlapLine = Told | Holds;

/** A machine's file of a quest's overlaps, by its name. */
const OVERLAPS_FILE = /^overlaps-from-([A-Za-z0-9.][A-Za-z0-9.-]*)\.jsonl$/;

/** Where `machine` keeps the overlaps of the quest at `questDir`. */
export function overlapsPath(
	questDir: string,
	machine: string = thisMachine(),
): string {
	return join(questDir, ATTACHMENTS_FOLDER, `overlaps-from-${machine}.jsonl`);
}

function addressesFrom(value: unknown): string[] | undefined {
	if (!Array.isArray(value) || value.length > MOST_WITH) return undefined;
	const each = value.filter(
		(one): one is string => typeof one === "string" && isAddress(one),
	);
	return each.length === value.length ? each : undefined;
}

function isOneOf<T extends string>(
	all: readonly T[],
	value: unknown,
): value is T {
	return (all as readonly unknown[]).includes(value);
}

/** A line as read from outside, or nothing where it is not one whole. */
export function overlapLineFrom(value: unknown): OverlapLine | undefined {
	if (!isRecord(value)) return undefined;
	const { at, quest, cell, session, about } = value;
	const others = addressesFrom(value.with);
	if (
		typeof at !== "string" ||
		Number.isNaN(Date.parse(at)) ||
		typeof quest !== "string" ||
		typeof cell !== "string" ||
		!isAddress(cell) ||
		typeof session !== "string" ||
		typeof about !== "string" ||
		about === "" ||
		others === undefined
	) {
		return undefined;
	}
	const line = { at, quest, cell, session, about, with: others };
	if (value.kind === "told") return { kind: "told", ...line };
	if (
		value.kind !== "holds" ||
		!isOneOf(STANCES, value.how) ||
		typeof value.holds !== "string" ||
		!isOneOf(FINDERS, value.found)
	) {
		return undefined;
	}
	return {
		kind: "holds",
		...line,
		how: value.how,
		holds: value.holds,
		found: value.found,
	};
}

/**
 * Append `line` to this machine's file of the quest at `questDir`, as
 * one write of the whole line. Whether it was kept: not where it runs
 * past {@link MOST_LINE_BYTES} or the file can't be written.
 */
export function keepOverlap(
	questDir: string,
	line: OverlapLine,
	machine: string = thisMachine(),
): boolean {
	const text = `${JSON.stringify(line)}\n`;
	if (Buffer.byteLength(text, "utf8") > MOST_LINE_BYTES) return false;
	try {
		mkdirSync(join(questDir, ATTACHMENTS_FOLDER), { recursive: true });
		appendFileSync(overlapsPath(questDir, machine), text);
		return true;
	} catch {
		// A folder that can't be written keeps no line, and the caller
		// says so: nothing is said settled that the record doesn't hold.
		return false;
	}
}

/**
 * Every line every machine wrote of the quest at `questDir`, oldest
 * first. A file that can't be read and a torn line hold nothing.
 */
export function overlapsOf(questDir: string): OverlapLine[] {
	const folder = join(questDir, ATTACHMENTS_FOLDER);
	let names: string[];
	try {
		names = readdirSync(folder).filter((name) => OVERLAPS_FILE.test(name));
	} catch {
		// No attachments yet: no machine has written a line.
		return [];
	}
	const lines: OverlapLine[] = [];
	for (const name of names.sort()) {
		let text: string;
		try {
			text = readFileSync(join(folder, name), "utf8");
		} catch {
			// A file that went, or can't be read, holds no line here.
			continue;
		}
		for (const one of text.split("\n")) {
			if (one.trim() === "") continue;
			try {
				const line = overlapLineFrom(JSON.parse(one));
				if (line) lines.push(line);
			} catch {
				// A torn line is nobody's saying.
			}
		}
	}
	return lines.sort((one, other) => Date.parse(one.at) - Date.parse(other.at));
}

/** A live session on a quest, as an overlap names it. */
export interface OnQuest {
	readonly session: string;
	/** Every address it answers to, the one it signs with first. */
	readonly addresses: readonly string[];
	/** The machine it runs on, where that is another one. */
	readonly machine?: string;
}

/** Why a quest whose sessions have all said is still not settled. */
export type Clash = "two-whole" | "all-none";

/** How a quest with more than one live session stands. */
export interface QuestStanding {
	/** The other live sessions on it. */
	readonly others: readonly OnQuest[];
	/** What this session last said it holds of the quest, if it has. */
	readonly own: Holds | undefined;
	/** What each other that has said last said, in the order of `others`. */
	readonly said: readonly { readonly by: OnQuest; readonly holds: Holds }[];
	/** The others that have not said. */
	readonly unsaid: readonly OnQuest[];
	/** Why it is not settled though every session said, if so. */
	readonly clash: Clash | undefined;
	/** The others that say they hold the whole. */
	readonly whole: readonly OnQuest[];
	/** Whether every live session has said and what they said fits. */
	readonly settled: boolean;
}

/** The last thing `one` said it holds of its quest, among `lines`. */
function lastSaid(
	one: OnQuest,
	lines: readonly OverlapLine[],
): Holds | undefined {
	let last: Holds | undefined;
	for (const line of lines) {
		if (
			line.kind === "holds" &&
			line.about === ABOUT_QUEST &&
			(line.session === one.session || one.addresses.includes(line.cell))
		) {
			last = line;
		}
	}
	return last;
}

/**
 * How the quest `self` is on stands, given the other live sessions on
 * it and its record's `lines`.
 */
export function questStanding(
	self: OnQuest,
	others: readonly OnQuest[],
	lines: readonly OverlapLine[],
): QuestStanding {
	const own = lastSaid(self, lines);
	const each = others.map((by) => ({ by, holds: lastSaid(by, lines) }));
	const said = each.flatMap(({ by, holds }) => (holds ? [{ by, holds }] : []));
	const unsaid = each.flatMap(({ by, holds }) => (holds ? [] : [by]));
	const whole = said
		.filter(({ holds }) => holds.how === "whole")
		.map(({ by }) => by);
	const everySaid = own !== undefined && unsaid.length === 0;
	const wholes = whole.length + (own?.how === "whole" ? 1 : 0);
	const clash: Clash | undefined =
		wholes > 1
			? "two-whole"
			: everySaid &&
					own.how === "none" &&
					said.every(({ holds }) => holds.how === "none")
				? "all-none"
				: undefined;
	return {
		others,
		own,
		said,
		unsaid,
		clash,
		whole,
		settled: everySaid && clash === undefined,
	};
}

/** A session as a telling names it: its address, and its machine elsewhere. */
function named(one: OnQuest): string {
	const address = one.addresses[0] ?? "";
	const machine = one.machine;
	return machine !== undefined && isName(machine)
		? `${address} on ${machine}`
		: address;
}

/** Up to {@link MOST_NAMED} sessions by name, and how many more. */
export function listed(sessions: readonly OnQuest[]): string {
	const shown = sessions.slice(0, MOST_NAMED).map(named);
	const more = sessions.length - shown.length;
	return more > 0 ? `${shown.join(", ")} and ${more} more` : shown.join(", ");
}

/** How a stance reads after «holds». */
export const HELD: Readonly<Record<Stance, string>> = {
	whole: "the whole",
	part: "a named part",
	none: "none of it",
};

/**
 * The rule cells settle an overlap by, said wherever one is told. It
 * says what holding is not, since a split read as a fence slows the
 * work it was to speed: "we need to scale by collaborating, not by
 * creating fiefdoms" and "we can't slow down work" (25 and 26
 * November).
 */
export const SETTLING_RULE =
	"The rule, which the cells apply and no hub rules on: one holds the whole and the others end or take a named part of it, or each holds a named part of one purpose. What a cell holds is where the others bring what touches it, never ground closed to them, and work goes on while it is settled. Settle it with them by mesh_send, then say what this session holds with mesh_settle, which tool_search loads and which also reads what each has said. What you can't settle between you goes to the network as a need (mesh_send to: need), never to a steward or an orchestrator for a ruling.";

/**
 * What a session is told of the other live sessions on its quest, or
 * nothing: where there are none, and where it has said what it holds
 * and that clashes with nobody's. One that has said hears only of a
 * clash with its own word, so a quest of many sessions tells each once.
 */
export function overlapSaid(
	hypha: string,
	standing: QuestStanding,
): string | null {
	const { others, own, said, clash, whole } = standing;
	if (others.length === 0) return null;
	if (own !== undefined) {
		if (clash === "two-whole" && own.how === "whole") {
			return `Not settled on ${hypha}: this session said it holds the whole of the hypha, and so ${whole.length === 1 ? "does" : "do"} ${listed(whole)}. ${SETTLING_RULE}`;
		}
		if (clash === "all-none") {
			return `Not settled on ${hypha}: every live session on the hypha, this one among them, said it holds none of it, so nobody holds it. ${SETTLING_RULE}`;
		}
		return null;
	}
	const count =
		others.length === 1
			? "Another live session is"
			: `${others.length} other live sessions are`;
	const stances = said
		.slice(0, MOST_NAMED)
		.map(({ by, holds }) => `${named(by)} holds ${HELD[holds.how]}`);
	const soFar =
		stances.length === 0
			? " None of them has said what it holds."
			: ` Said so far, each in its own record's line: ${stances.join("; ")}${said.length > stances.length ? `; and ${said.length - stances.length} more` : ""}.`;
	return `${count} on this session's hypha ${hypha}: ${listed(others)}. Sessions on one hypha overlap until each has said what it holds of it, and this session has not.${soFar} ${SETTLING_RULE}`;
}

/** The others no line of `session`'s yet says it was told of. */
export function untoldOf(
	session: string,
	others: readonly OnQuest[],
	lines: readonly OverlapLine[],
): OnQuest[] {
	const told = new Set(
		lines
			.filter(
				(line) =>
					line.session === session &&
					line.about === ABOUT_QUEST &&
					(line.kind === "told" || line.kind === "holds"),
			)
			.flatMap((line) => line.with),
	);
	return others.filter((one) => !one.addresses.some((a) => told.has(a)));
}

/**
 * A cell's own words as a line keeps them and another session reads
 * them: on one line, cut to `most` whole characters.
 */
export function keptWords(text: string, most = MOST_HOLDS_CHARS): string {
	return cutWhole(oneLine(text), most);
}

/**
 * A cell's own words quoted as a string none of their quotes can
 * close, so a reader takes what follows as the harness's again.
 */
export function heldWords(text: string, most = MOST_HOLDS_CHARS): string {
	return JSON.stringify(plainQuotes(keptWords(text, most)));
}

/** How one saying reads in a list: who, what stance, and its words. */
export function holdsSaid(by: string, holds: Holds): string {
	return `${by} holds ${HELD[holds.how]}: ${heldWords(holds.holds)}`;
}
