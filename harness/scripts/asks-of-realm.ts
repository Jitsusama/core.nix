/**
 * The asks that reached the person on a UTC day, read from every
 * machine by whoever asks, with no cell on any of them asked.
 *
 * Each machine counts the asks its own sessions raised
 * (`ask-sensor.ts`), and a session he writes into may sit on any of
 * them, so the day's count is the machines' rows added. Until this,
 * adding them took a cell on each machine to run the sensor and say
 * its row. Here a machine writes its days where a run asked from
 * another machine may read them (`counts-shared.ts`): the daily
 * measure does on a machine a timer runs it on, and a session's
 * closed-day count does on a worker machine
 * (`idle-cells.ts --sums`). And this asks each machine its node lists
 * as ready for the day's file and says the machines side by side and
 * their sum.
 *
 * A row holds a day and numbers, and never a word of an ask or of
 * his. What a machine answers is read as a stranger's, held to what
 * such a count may hold (`notHeld`).
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/asks-of-realm.ts [--day YYYY-MM-DD]
 *
 * Without a day it reads the UTC day before today. The daily measure
 * run by a timer ends on the same reading (`measure.ts`), so the
 * realm's day is in the morning's report with no cell reading it out.
 */

import { isRecord } from "../lib/internal/record.ts";
import { type DayCount, senseAsks } from "./ask-sensor.ts";
import { DAY_MS } from "./ask-session.ts";
import {
	type Counted,
	type LeftOut,
	notHeld,
	wordsOf,
} from "./counts-shared.ts";
import { machinesListed } from "./runs-refused-there.ts";
import {
	type AskMachine,
	answersOf,
	dayTold,
	fileAsked,
	GAVE_NOTHING,
	gaveNone,
	readyIn,
} from "./waits-of-realm.ts";
import { beyondWork } from "./waits-on-one.ts";

/** The count's name where a run from another machine reads it. */
const SECTION = "asks-reached";

/**
 * The days of `days` up to the closed `day` as rows a run from
 * another machine may read: a row a day, of numbers alone.
 */
export function sharedAsks(days: readonly DayCount[], day: string): Counted {
	return {
		name: SECTION,
		day,
		rows: days
			.filter((one) => one.day <= day)
			.map((one) => ({
				kind: "day",
				day: one.day,
				asks: one.asks,
				settleable: one.settleable,
				"why-ask-me": one.sentBackLines,
				"held-first": one.heldFirst,
				"went-on": one.wentOn,
				...one.byOutcome,
				...one.byHow,
			})),
	};
}

/**
 * The days `days` offered for the closed `day`, or why they stay on
 * this machine, as `staysHere` says it: a machine that keeps a
 * second realm's sessions can't tell its asks apart, as its waits
 * (`beyondWork`).
 */
export function asksOffered(
	days: readonly DayCount[],
	day: string,
	staysHere: () => string | undefined = beyondWork,
): Counted | LeftOut {
	const leftOut = staysHere();
	return leftOut === undefined
		? sharedAsks(days, day)
		: { name: SECTION, leftOut };
}

/**
 * This machine's asks of the closed `day`, sensed at `now` and
 * offered where a run from another machine reads them. For a machine
 * no daily measure runs on. A failure is said in fixed words, since
 * its own may name a path.
 */
export function closedAsks(day: string, now: number): Counted | LeftOut {
	const leftOut = beyondWork();
	if (leftOut !== undefined) return { name: SECTION, leftOut };
	try {
		const opened = Date.parse(`${day}T00:00:00.000Z`);
		const back = Math.max(0, Math.floor((now - opened) / DAY_MS));
		return sharedAsks(senseAsks(now, back).days, day);
	} catch {
		// Its words could name a log's path, which no count may hold.
		return { name: SECTION, leftOut: "it wasn't counted this time" };
	}
}

/** One machine's day, as its file says it. */
export interface MachinesAsks {
	readonly asks: number;
	readonly settleable: number;
	readonly whyAskMe: number;
	readonly notUnderstood: number;
	readonly heldFirst: number;
	readonly wentOn: number;
}

/** What a machine gave: its day, or why it gave none. */
export type Read =
	| { readonly machine: string; readonly day: MachinesAsks }
	| { readonly machine: string; readonly unread: string };

/** `value` as a count, nought where it is none. */
function amount(value: unknown): number {
	return typeof value === "number" && Number.isFinite(value) && value >= 0
		? value
		: 0;
}

/**
 * The day `day` in `answer`, the text of a machine's file, or why it
 * holds none that may be read, in fixed words that never say a value.
 */
export function dayIn(answer: string, day: string): MachinesAsks | string {
	let file: unknown;
	try {
		file = JSON.parse(answer);
	} catch {
		return "its answer is no file of a count";
	}
	if (!isRecord(file) || file.section !== SECTION || file.day !== day) {
		return "its answer is no count of this day";
	}
	const { rows } = file;
	if (!Array.isArray(rows)) return "its answer holds no rows";
	const why = notHeld(rows, wordsOf(SECTION) ?? [], undefined);
	if (why !== undefined) return why;
	const own = rows
		.filter(isRecord)
		.find((row) => row.kind === "day" && row.day === day);
	if (own === undefined) return "its count holds no row of this day";
	return {
		asks: amount(own.asks),
		settleable: amount(own.settleable),
		whyAskMe: amount(own["why-ask-me"]),
		notUnderstood: amount(own["not-understood"]),
		heldFirst: amount(own["held-first"]),
		wentOn: amount(own["went-on"]),
	};
}

/** The figures of a machine's day, in the order the table shows them. */
const FIGURES: readonly (keyof MachinesAsks)[] = [
	"asks",
	"settleable",
	"whyAskMe",
	"notUnderstood",
	"heldFirst",
	"wentOn",
];

/**
 * The realm's day as a report: a row a machine whose day holds
 * anything, their sum, how many gave a day of none, and the machines
 * that gave no day with why. `reads` is every machine asked.
 */
export function renderRealm(day: string, reads: readonly Read[]): string {
	const gave = reads.flatMap((read) => ("day" in read ? [read] : []));
	const none = reads.flatMap((read) => ("unread" in read ? [read] : []));
	const row = (name: string, of: readonly MachinesAsks[]) =>
		`| ${[name, ...FIGURES.map((figure) => of.reduce((sum, one) => sum + one[figure], 0))].join(" | ")} |`;
	const some = gave
		.filter(({ day: one }) => FIGURES.some((figure) => one[figure] > 0))
		.sort(
			(a, b) => b.day.asks - a.day.asks || a.machine.localeCompare(b.machine),
		);
	const quiet = gave.length - some.length;
	return [
		`# Asks That Reached the Person Across the Realm, ${day}`,
		"",
		`${gave.length} of the ${reads.length} machines asked gave their day. Each counts the asks its own sessions first raised that day, by what he had done with each when its file was written. Settleable is what a cell could have settled; the aim is none, and no line of his saying he should not have been asked. Went-on is asks sent back to their session whose next run ended with no ask, each to be read by eye on its machine.`,
		"",
		"| Machine | Asks | Settleable | Why-ask-me lines | Not understood | Held first | Went on |",
		"| --- | --- | --- | --- | --- | --- | --- |",
		...some.map(({ machine, day: one }) => row(machine, [one])),
		row(
			`**All ${gave.length}**`,
			gave.map((read) => read.day),
		),
		"",
		...(quiet > 0
			? [`${quiet} of them gave a day with no ask and none held.`, ""]
			: []),
		...gaveNone(none),
	].join("\n");
}

/** Each of `machines`' day, asked through `ask`, in the order they were given. */
export async function readRealm(
	machines: readonly string[],
	day: string,
	ask: AskMachine = (machine, of) => fileAsked(machine, of, SECTION),
): Promise<Read[]> {
	const answers = await answersOf(machines, day, ask);
	return machines.map((machine, at) => {
		const answer = answers[at];
		const read = answer === undefined ? GAVE_NOTHING : dayIn(answer, day);
		return typeof read === "string"
			? { machine, unread: read }
			: { machine, day: read };
	});
}

/**
 * The realm's `day` as a section of the daily measure: the machines
 * `listed` gives, each asked through `ask`. A node that lists no
 * machines, or a reading that throws, is said in the section's
 * place: a day's measure is worth more than one section of it.
 */
export async function asksRealmSection(
	day: string,
	listed: () => string[] | undefined = () => readyIn(machinesListed()),
	ask?: AskMachine,
): Promise<string> {
	const title = `## Asks That Reached the Person Across the Realm, ${day}\n\n`;
	try {
		const machines = listed();
		if (machines === undefined) {
			return `${title}This machine's node lists no machines to ask.\n`;
		}
		return renderRealm(day, await readRealm(machines, day, ask)).replace(
			/^#/,
			"##",
		);
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `${title}Not read this time: ${why}\n`;
	}
}

const USAGE = "Usage: node scripts/asks-of-realm.ts [--day YYYY-MM-DD]";

async function main(): Promise<void> {
	const day = dayTold(process.argv.slice(2), Date.now());
	if (day === undefined) {
		console.error(USAGE);
		process.exit(2);
	}
	const machines = readyIn(machinesListed());
	if (machines === undefined) {
		console.error("This machine's node lists no machines to ask.");
		process.exit(1);
	}
	process.stdout.write(renderRealm(day, await readRealm(machines, day)));
}

if (import.meta.main) {
	await main();
}
