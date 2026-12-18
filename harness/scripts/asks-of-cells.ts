/**
 * The lines the person typed on a UTC day that ask a cell where it
 * stands, what holds it or what it is for, counted on each machine
 * and read from every machine by whoever asks.
 *
 * Joel, 15 November 2026: «i need to see where flow is hampered, i
 * need to be able to interject and know if will get dealt with at
 * any level». On 17 and 18 December he was still asking one cell at
 * a time: «what is stalling you», «what is the purpose of this
 * cell?». A line like that is a place he looks failing to say what
 * the cell's record holds, so the day's count of them is what the
 * launcher's rows and a window's strip are held to, and the aim is a
 * day of none.
 *
 * A machine counts the lines its own sessions read
 * (`lib/internal/session/own-lines-asking.ts`) and no other's: the
 * record of his lines never leaves the machine it was typed on, and a
 * session he writes into may sit on any of them. So each machine
 * writes its day where a run from another machine may read it
 * (`counts-shared.ts`), the daily measure on a machine a timer runs
 * it on and a session's closed-day count on a worker machine
 * (`idle-cells.ts --sums`), and the realm's day is the machines'
 * rows added.
 *
 * A row holds a day, numbers and the six-character address of a cell
 * that was asked, and never a word of his. Only lines said to
 * sessions this realm's record of sessions names are counted, by a
 * run whose own realm is the work realm, whichever realm its machine
 * is at home in. The kinds are judged by
 * fixed shapes nobody checks against every line, so a count of none
 * says no line of those shapes, and never that he asked nothing.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/asks-of-cells.ts [--day YYYY-MM-DD]
 *
 * Without a day it reads the UTC day before today.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { countsDir } from "../lib/internal/counts-folder.ts";
import {
	sessionRealm,
	sessionRealmName,
} from "../lib/internal/machine/realm.ts";
import { stateDir } from "../lib/internal/paths.ts";
import { sessionRegistryDir } from "../lib/internal/quest/sessions/loaded.ts";
import {
	type AskingCounted,
	countAsking,
} from "../lib/internal/session/own-lines-asking.ts";
import { questAddress } from "../lib/mesh/address.ts";
import type { Counted, LeftOut } from "./counts-shared.ts";
import { nodesRealm } from "./runs-by-pair.ts";
import type { AskMachine, Listed, ReadOf } from "./waits-of-realm.ts";
import {
	amount,
	gaveNone,
	readEach,
	readyHere,
	rowsIn,
	runTold,
	sectionOf,
} from "./waits-of-realm.ts";

/** The count's name where a run from another machine reads it. */
const SECTION = "asks-of-cells";

/** A session's id as a file may be named for it. */
const A_SESSION = /^(?!\.\.?$)[A-Za-z0-9._-]+$/;

/** A cell's address. */
const AN_ADDRESS = /^[A-Z0-9]{6}$/;

/** The cell of a line said to a session with no hypha loaded. */
const NO_HYPHA = "no-hypha";

/** The cell of a hypha whose address is of other than six characters. */
const ANOTHER = "another cell";

const DAY_MS = 86_400_000;

/** What one cell was asked in a day. */
interface CellAsked {
	readonly cell: string;
	readonly status: number;
	readonly stall: number;
	readonly purpose: number;
}

/** One machine's day. */
export interface DayAsked {
	/** Every line he typed or said from the launcher, asking or not. */
	readonly said: number;
	readonly status: number;
	readonly stall: number;
	readonly purpose: number;
	/** Each cell asked, the most asked first. */
	readonly cells: readonly CellAsked[];
	/** The files of the record that could not be read. */
	readonly passedOver: number;
}

const asking = (one: {
	readonly status: number;
	readonly stall: number;
	readonly purpose: number;
}) => one.status + one.stall + one.purpose;

/** The cell a line's hypha stands as in a row. */
function cellOf(quest: string): string {
	if (quest === "") return NO_HYPHA;
	const address = questAddress(quest);
	return AN_ADDRESS.test(address) ? address : ANOTHER;
}

/** `counted` as a machine's day, its cells by address. */
export function dayOf(counted: AskingCounted): DayAsked {
	const cells = new Map<string, CellAsked>();
	for (const [quest, one] of counted.asked) {
		const cell = cellOf(quest);
		const so = cells.get(cell) ?? { cell, status: 0, stall: 0, purpose: 0 };
		cells.set(cell, {
			cell,
			status: so.status + one.status,
			stall: so.stall + one.stall,
			purpose: so.purpose + one.purpose,
		});
	}
	return {
		said: counted.said,
		status: counted.status,
		stall: counted.stall,
		purpose: counted.purpose,
		cells: [...cells.values()].sort(
			(a, b) => asking(b) - asking(a) || a.cell.localeCompare(b.cell),
		),
		passedOver: counted.passedOver,
	};
}

/** `asked` on `day` as rows a run from another machine may read. */
export function sharedAsked(day: string, asked: DayAsked): Counted {
	return {
		name: SECTION,
		day,
		rows: [
			{
				kind: "day",
				day,
				said: asked.said,
				asking: asking(asked),
				status: asked.status,
				stall: asked.stall,
				purpose: asked.purpose,
				cells: asked.cells.length,
				"passed-over": asked.passedOver,
			},
			...asked.cells.map((one) => ({ kind: "cell", ...one })),
		],
	};
}

/** The cells of `cells` as a table, or no line where none was asked. */
function cellsTable(cells: readonly CellAsked[]): string[] {
	if (cells.length === 0) return [];
	return [
		"| Cell | Where it stands | What holds it | What it is for |",
		"| --- | --- | --- | --- |",
		...cells.map(
			(one) =>
				`| ${one.cell} | ${one.status} | ${one.stall} | ${one.purpose} |`,
		),
		"",
	];
}

const HEADING = "Lines That Ask a Cell Where It Stands";

/** The measure's section on `asked`, this machine's `day`. */
export function formatAsked(day: string, asked: DayAsked): string {
	const unread =
		asked.passedOver > 0
			? ` ${asked.passedOver} of the record's files could not be read, so the day may hold more.`
			: "";
	return [
		`## ${HEADING}`,
		"",
		`Of the ${asked.said} lines he typed or said from the launcher to this machine's sessions on ${day}, ${asking(asked)} asked a cell where it stands (${asked.status}), what holds it (${asked.stall}) or what it is for (${asked.purpose}), of ${asked.cells.length} cells. The aim is none: where he already looks says each. A line is judged by fixed shapes nobody checks against every line, and no word of his is read out.${unread}`,
		"",
		...cellsTable(asked.cells),
	].join("\n");
}

/** Where a day's lines are read, and whose they are. */
export interface AskedPlaces {
	/** The folder of the record of his lines. */
	readonly lines: string;
	/** Whether this realm's record of sessions names the session. */
	ours(session: string): boolean;
	/** Why the count is not the work realm's, or undefined where it is. */
	notWork(): string | undefined;
	/** The text of the day's count as the folder of counts holds it, if it does. */
	kept(day: string): string | undefined;
}

/**
 * The realm this run is of: the one its start names, and else the one
 * its machine's node settled. A work session is of the work realm on
 * a machine whose home realm is another, where it keeps its lines and
 * its sessions' record in that realm's own folders, so the run's own
 * realm is asked and never whether it is the machine's home one.
 */
function realmOfRun(): string | undefined {
	if (sessionRealm().kind === "unnamed") return undefined;
	return sessionRealmName() ?? nodesRealm();
}

/** This machine's places, its sessions told by the quest workflow's record of each. */
function placesHere(): AskedPlaces {
	const sessions = sessionRegistryDir();
	return {
		lines: stateDir("own-lines"),
		ours: (session) =>
			A_SESSION.test(session) && existsSync(join(sessions, `${session}.json`)),
		notWork: () =>
			realmOfRun() === "work"
				? undefined
				: "this run's sessions are not the work realm's",
		kept: (day) => {
			try {
				return readFileSync(join(countsDir(), day, `${SECTION}.json`), "utf8");
			} catch {
				// No count of the day is kept, or it can't be read.
				return undefined;
			}
		},
	};
}

/**
 * The day's count as the folder of counts already holds it, to be
 * offered again as it stands, or undefined where it holds none that
 * reads as one. A machine keeps one folder of counts for every realm,
 * and a section left out has its file taken away, so a run of another
 * realm would take away what the work realm's run wrote: it offers
 * that again in its place, held to the section's words as any is.
 */
function keptOf(day: string, text: string | undefined): Counted | undefined {
	if (text === undefined) return undefined;
	const read = rowsIn(text, day, SECTION);
	if (typeof read === "string") return undefined;
	const told = (value: unknown): value is string | number =>
		typeof value === "string" || typeof value === "number";
	const rows = read.rows.map((row) =>
		Object.fromEntries(
			Object.entries(row).filter((entry): entry is [string, string | number] =>
				told(entry[1]),
			),
		),
	);
	return { name: SECTION, day, rows };
}

/**
 * The section for `day` and what it offers the folder of counts, read
 * from `places`. A run whose sessions are not the work realm's
 * counts nothing and says so, offering again what the folder of
 * counts holds of the day. A failure is said in the section's
 * place rather than costing the morning its report, and its rows are
 * left out in fixed words, since a failure's own may name a path.
 */
export function askedOfDay(
	day: string,
	places: AskedPlaces = placesHere(),
): { readonly section: string; readonly counted: Counted | LeftOut } {
	try {
		const leftOut = places.notWork();
		if (leftOut !== undefined) {
			return {
				section: `## ${HEADING}\n\nNot counted: ${leftOut}.\n`,
				counted: keptOf(day, places.kept(day)) ?? { name: SECTION, leftOut },
			};
		}
		const from = Date.parse(`${day}T00:00:00.000Z`);
		const asked = dayOf(
			countAsking(places.lines, from, from + DAY_MS - 1, places.ours),
		);
		return {
			section: formatAsked(day, asked),
			counted: sharedAsked(day, asked),
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			section: `## ${HEADING}\n\nNot counted this time: ${why}\n`,
			counted: { name: SECTION, leftOut: "it wasn't counted this time" },
		};
	}
}

/** What a machine gave: its day, or why it gave none. */
type Read = ReadOf<DayAsked>;

/**
 * The day `day` in `answer`, the text of a machine's file, or why it
 * holds none that may be read, in fixed words that never say a value.
 */
export function dayIn(answer: string, day: string): DayAsked | string {
	const read = rowsIn(answer, day, SECTION);
	if (typeof read === "string") return read;
	const { own, rows } = read;
	return {
		said: amount(own.said),
		status: amount(own.status),
		stall: amount(own.stall),
		purpose: amount(own.purpose),
		cells: rows
			.filter((row) => row.kind === "cell" && typeof row.cell === "string")
			.map((row) => ({
				cell: String(row.cell),
				status: amount(row.status),
				stall: amount(row.stall),
				purpose: amount(row.purpose),
			})),
		passedOver: amount(own["passed-over"]),
	};
}

/**
 * The realm's day as a report: a row a machine where he asked a cell,
 * their sum, each cell asked across them, how many machines gave a
 * day with no such line, and the machines that gave no day with why.
 * `reads` is every machine asked.
 */
export function renderRealm(day: string, reads: readonly Read[]): string {
	const gave = reads.flatMap((read) => ("day" in read ? [read] : []));
	const none = reads.flatMap((read) => ("unread" in read ? [read] : []));
	const row = (name: string, of: readonly DayAsked[]) => {
		const sum = (figure: (one: DayAsked) => number) =>
			of.reduce((all, one) => all + figure(one), 0);
		return `| ${[
			name,
			sum((one) => one.said),
			sum(asking),
			sum((one) => one.status),
			sum((one) => one.stall),
			sum((one) => one.purpose),
		].join(" | ")} |`;
	};
	const some = gave
		.filter(({ day: one }) => asking(one) > 0)
		.sort(
			(a, b) =>
				asking(b.day) - asking(a.day) || a.machine.localeCompare(b.machine),
		);
	const quiet = gave.length - some.length;
	const unread = gave.filter(({ day: one }) => one.passedOver > 0).length;
	const byCell = new Map<string, CellAsked>();
	for (const one of gave.flatMap(({ day: each }) => each.cells)) {
		const so = byCell.get(one.cell);
		byCell.set(one.cell, {
			cell: one.cell,
			status: (so?.status ?? 0) + one.status,
			stall: (so?.stall ?? 0) + one.stall,
			purpose: (so?.purpose ?? 0) + one.purpose,
		});
	}
	return [
		`# ${HEADING} Across the Realm, ${day}`,
		"",
		`${gave.length} of the ${reads.length} machines asked gave their day. Each counts the lines he typed or said from the launcher to its own sessions, and those that asked a cell where it stands, what holds it or what it is for, by fixed shapes nobody checks against every line. The aim is a day of none.`,
		"",
		"| Machine | Lines | Asking | Where it stands | What holds it | What it is for |",
		"| --- | --- | --- | --- | --- | --- |",
		...some.map(({ machine, day: one }) => row(machine, [one])),
		row(
			`**All ${gave.length}**`,
			gave.map((read) => read.day),
		),
		"",
		...(quiet > 0
			? [`${quiet} of them gave a day with no such line.`, ""]
			: []),
		...(unread > 0
			? [
					`${unread} of them could not read every file of their record, so their day may hold more.`,
					"",
				]
			: []),
		...cellsTable(
			[...byCell.values()].sort(
				(a, b) => asking(b) - asking(a) || a.cell.localeCompare(b.cell),
			),
		),
		...gaveNone(none),
	].join("\n");
}

/** The realm's `day` as a report, its `machines` each asked through `ask`. */
export async function askedOfRealm(
	day: string,
	machines: readonly string[],
	ask?: AskMachine,
): Promise<string> {
	return renderRealm(day, await readEach(machines, day, SECTION, dayIn, ask));
}

/**
 * The realm's `day` as a section of the daily measure: the machines
 * `listed` gives, each asked through `ask`.
 */
export function askedRealmSection(
	day: string,
	listed: Listed = readyHere,
	ask?: AskMachine,
): Promise<string> {
	return sectionOf(`${HEADING} Across the Realm, ${day}`, listed, (machines) =>
		askedOfRealm(day, machines, ask),
	);
}

if (import.meta.main) {
	await runTold(
		"Usage: node scripts/asks-of-cells.ts [--day YYYY-MM-DD]",
		askedOfRealm,
	);
}
