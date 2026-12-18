/**
 * The day's counts a run asked from another machine may read.
 *
 * A run a session on another machine asks of this one is strictly
 * fenced, and reads nothing of pi's state, so a cell that owed a
 * count "read on his machines" asked a session here for it, a turn
 * each. The person, 15 November 2026: "we need to support our
 * mycelium network having the same access and visibility across it.
 * it is functionally a cluster." So the daily measure writes the
 * counts its sections offer into one folder, a file a section a day,
 * which the strict profile lets a command read
 * (`lib/internal/counts-folder.ts`). The whole measure stays shut:
 * it holds spend by quest and the sensor's lines.
 *
 * A section gets in two ways at once, and neither alone. Its name is
 * in the list here ({@link SHARED}), beside the words it may say,
 * fixed in code. And what it offers holds a shape that fails closed
 * ({@link notHeld}): rows of named columns, each value a number, a
 * day with no time of day, the name of a machine this machine's node
 * lists, a cell's six-character address, or one of its section's
 * words. Any other string leaves the whole section out for the day,
 * and the measure says which column and row, never the string. So a
 * title, a path or a sentence gets in by no slip of a section's
 * code: a reason a node wrote is a sentence, and goes in only as a
 * word from the list, with its count.
 *
 * A section draws on the work realm alone, which is its own code's
 * to hold, since a number says nothing of where it came from.
 */

import {
	mkdirSync,
	readdirSync,
	renameSync,
	rmdirSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { countsDir } from "../lib/internal/counts-folder.ts";
import { isRecord } from "../lib/internal/record.ts";

/**
 * The sections that may be written, each with the words it may say:
 * its columns' names and every word a value may be. A section not
 * named here is written nowhere, whatever it holds.
 */
const SHARED: Readonly<Record<string, readonly string[]>> = {
	"asks-of-cells": [
		// Its columns: a day's lines of the person's, those that ask a cell
		// where it stands, what holds it or what it is for, the cells asked
		// and the files of the record that could not be read; then each
		// cell asked.
		"kind",
		"day",
		"said",
		"asking",
		"status",
		"stall",
		"purpose",
		"cells",
		"passed-over",
		"cell",
		// A line said to a session with no hypha, and a cell under an
		// address of other than six characters.
		"no-hypha",
		"another cell",
	],
	"asks-reached": [
		// Its columns: a day's asks, those a cell could have settled, the
		// person's lines saying he should not have been asked, and the asks
		// sent back to their session first.
		"kind",
		"day",
		"asks",
		"settleable",
		"why-ask-me",
		"held-first",
		"went-on",
		// What he did with an ask.
		"answered",
		"bare-yes",
		"yours-to-settle",
		"not-understood",
		"taken-back",
		"carried",
		"unanswered",
		"open",
		// How an ask reached him.
		"needs-you",
		"blocked",
		"closing",
		"panel",
		"look",
		"to-do",
	],
	"judge-answers": [
		// Its columns.
		"road",
		"answer",
		"count",
		// The roads a node's judge of what leaves a machine is asked on.
		"entries",
		"carry",
		"typed-line",
		"run",
		"sense",
		// Lines of the day's file that say no road and answer listed.
		"unread",
		// What the judge answered.
		"may-leave",
		"persons-word",
		"no-quest",
		"no-store",
		"not-shown",
		"kept-home",
		"another-realm",
	],
	"readings-day": [
		// Its columns: a day's sayings of a session's own record, the bars
		// they are held to, and the day's ends by each session's last one.
		"kind",
		"day",
		"readings",
		"sessions",
		"cells",
		"landing",
		"idle",
		"said-elsewhere",
		"said-unchanged",
		"landings-fell",
		"fell-not-judged",
		"unstated-told",
		"stated-within-a-day",
		"mission-time-said",
		"ends",
		"ended",
		"ended-never-told",
		"ended-with-work-open",
		"ended-open-for-a-cell",
		"ended-undelivered-only",
		"holds",
		// A row that names a cell: a fall of its landings, or its end.
		"cell",
		"from",
		"to",
		"undelivered",
		"open",
		"hours-since-told",
		// Whether the day's ends were read, and whether its bars hold.
		"read",
		"not-kept",
		"yes",
		"no",
		// A cell under an address of other than six characters.
		"another cell",
	],
	"runs-by-pair": [
		// Its columns.
		"kind",
		"from",
		"on",
		"through",
		"machine",
		"why",
		"count",
		"began",
		"acts",
		"ended-0",
		"asker-let-go",
		"exit-126",
		"other-exit",
		"stopped",
		"failed",
		"no-end",
		"counted",
		"uncounted",
		"left",
		// What a row is.
		"pair",
		"failed-for",
		"refused-here",
		"refused-there",
		"machines",
		// Machines no name is said of.
		"a made machine",
		"another machine",
		"direct",
		// Why a run failed or was refused, a node's sentence as a word.
		"act-not-declared",
		"act-held-apart",
		"act-going",
		"names-no-machine",
		"asker-not-given-it",
		"too-many-going",
		"no-link",
		"other",
		// Why a machine's own node refused one, by the name it counted it under.
		"asker-strict",
		"worker-not-given-it",
	],
	"talk-sorted": [
		// Its columns: a day's messages, those a program wrote and those to
		// or from the busiest five; then what a cell heard, by what it asks.
		"kind",
		"day",
		"messages",
		"by-program",
		"through-five",
		"cell",
		"count",
		"heard",
		"alone",
		"said",
		"said-by-program",
		"askers",
		"most-in-an-hour",
		"news",
		"errand",
		"ruling",
		"question",
		"other",
		"line",
		// What a row is, beside a day and a cell.
		"busiest",
		// A sender that is no session, and a cell under an address of other
		// than six characters.
		"a program",
		"another cell",
		// A program's lines, by what each tells.
		"run-taken",
		"run-ended",
		"run-not-placed",
		"lane-idle",
		"stands-as",
		"landing-note",
		"passed-on",
		"stall",
		"disk-watch",
		"program-to-cell",
		"asked-of-you",
		"other-line",
	],
	"hyphae-standing": [
		// Its columns: the hyphae a cell is on, those that state an end,
		// those that stand with none and those that state no mission; the
		// cells on no hypha; then each standing hypha's cells.
		"kind",
		"day",
		"hyphae",
		"ends",
		"standing",
		"unstated",
		"on-none",
		"hypha",
		"as",
		"cells",
		"parked",
		// What a hypha with no end stands as, each a column of the day too.
		"keeper",
		"owner",
		"lead",
	],
	"strains-sensed": [
		// Its columns: a day's strains first read as standing, those that
		// stand since an earlier day, those that became a need or a turn,
		// how many of them within five minutes, the slowest in seconds,
		// the tries that put none, the needs held back, the cells started
		// and the strains that eased.
		"kind",
		"day",
		"sensed",
		"stood",
		"needed",
		"within",
		"slowest",
		"unneeded",
		"held",
		"started",
		"eased",
		// What a row is: a kind of strain, or one this code knows none of.
		"overloaded",
		"still",
		"refused",
		"failed",
		"another",
	],
	"waits-on-one": [
		// Its columns.
		"kind",
		"day",
		"sessions",
		"needless",
		"needless-hours",
		"one-place",
		"one-place-hours",
		"questions",
		"asks",
		"unanswered",
		"share-to-most-asked",
		"median-minutes",
		"slow-minutes",
		"cell",
		"count",
		"act",
		"safely",
		"waits",
		"hours",
		"longest-hours",
		// What a row is.
		"asked",
		"day-act",
		// A cell asked under an address of other than six characters.
		"another cell",
		// The acts a cell or machine is waited on for.
		"key",
		"gate",
		"home-lay",
		"lay",
		"merge",
		"restart",
		"end",
		"home",
		"say",
		"review",
		"owner",
		"work",
		"other",
		// Whether the waiting cell could safely have done the act itself.
		"itself",
		"program",
		"theirs",
		"unjudged",
	],
};

/** The words the section `name` may say, or undefined where it is none listed. */
export function wordsOf(name: string): readonly string[] | undefined {
	return Object.hasOwn(SHARED, name) ? SHARED[name] : undefined;
}

/** A count as its section offers it. */
export interface Counted {
	/** The section's name, as {@link SHARED} lists it. */
	readonly name: string;
	/** The UTC day counted. */
	readonly day: string;
	readonly rows: readonly Readonly<Record<string, string | number>>[];
}

/** A section its own code left out for the day, and why, in fixed words. */
export interface LeftOut {
	readonly name: string;
	readonly leftOut: string;
}

/** A day, with no time of day. */
const A_DAY = /^\d{4}-\d{2}-\d{2}$/;

/** A cell's address. */
const AN_ADDRESS = /^[A-Z0-9]{6}$/;

/** The most rows one section writes for a day. */
const MOST_ROWS = 2000;

/** How many days of counts are kept. */
const DAYS_KEPT = 30;

/**
 * Why `rows` may not be written with the words `words` and the
 * machines `machines` this machine's node lists, or undefined where
 * they may: the column and the row at fault, and never the value.
 */
export function notHeld(
	rows: Counted["rows"],
	words: readonly string[],
	machines: ReadonlySet<string> | undefined,
): string | undefined {
	if (rows.length > MOST_ROWS) {
		return `it holds ${rows.length} rows, past the ${MOST_ROWS} a count holds`;
	}
	const said = new Set(words);
	const held = (value: unknown): boolean => {
		if (typeof value === "number") return Number.isFinite(value);
		if (typeof value !== "string") return false;
		return (
			said.has(value) ||
			A_DAY.test(value) ||
			AN_ADDRESS.test(value) ||
			machines?.has(value) === true
		);
	};
	for (const [index, row] of rows.entries()) {
		const which = `row ${index + 1}`;
		if (!isRecord(row)) return `${which} is no row of named columns`;
		for (const [column, value] of Object.entries(row)) {
			if (!said.has(column)) {
				return `${which} has a column that is no word of its section`;
			}
			if (!held(value)) {
				return `the column ${JSON.stringify(column)} of ${which} holds what is no number, day, listed machine, cell's address or word of its section`;
			}
		}
	}
	return undefined;
}

/** The file the section `name` is written in for `day`, in `folder`. */
const fileOf = (folder: string, day: string, name: string) =>
	join(folder, day, `${name}.json`);

/**
 * Writes the section `counted` in `folder`, whole or not at all: to
 * a file beside its place, then moved over it.
 */
function written(folder: string, counted: Counted): void {
	const file = fileOf(folder, counted.day, counted.name);
	mkdirSync(join(folder, counted.day), { recursive: true });
	const beside = `${file}.${process.pid}.new`;
	writeFileSync(
		beside,
		`${JSON.stringify({
			schema: "pi.counts/1",
			section: counted.name,
			day: counted.day,
			rows: counted.rows,
		})}\n`,
	);
	renameSync(beside, file);
}

/**
 * Removes the days of `folder` more than {@link DAYS_KEPT} before
 * `day`: each such day's files, then its folder once empty. A day's
 * folder holding a folder is left, since nothing here made one.
 */
function aged(folder: string, day: string): void {
	const oldest = new Date(Date.parse(`${day}T00:00:00Z`) - DAYS_KEPT * 86_400e3)
		.toISOString()
		.slice(0, 10);
	for (const name of readdirSync(folder)) {
		if (!A_DAY.test(name) || name >= oldest) continue;
		const old = join(folder, name);
		try {
			for (const file of readdirSync(old)) rmSync(join(old, file));
			rmdirSync(old);
		} catch {
			// Something there is no file of a count's: left as it stands.
		}
	}
}

/**
 * Why the section `offered` is left out of `day`'s counts, or
 * undefined once it is written in `folder`.
 */
function leftOut(
	day: string,
	offered: Counted | LeftOut,
	machines: ReadonlySet<string> | undefined,
	folder: string,
): string | undefined {
	if ("leftOut" in offered) return offered.leftOut;
	const words = wordsOf(offered.name);
	// Listed, or the caller would not have asked: held here all the same.
	if (words === undefined) return "no list in code names it";
	if (offered.day !== day) return "it counts another day";
	const why = notHeld(offered.rows, words, machines);
	if (why !== undefined) return why;
	try {
		written(folder, offered);
	} catch {
		// The folder's fault, whose words could name a path: said plainly.
		return "it couldn't be written";
	}
	return undefined;
}

/**
 * Writes each section of `offered` that may be read from another
 * machine into `folder` for `day`, and says in the measure's own
 * section what was written and what was left out, and why. A section
 * left out has no file for the day, whatever an earlier pass wrote.
 * `machines` are those this machine's node lists, none where it
 * listed none. It throws nothing: a day's measure is worth more than
 * its counts' copies.
 */
export function shareCounts(
	day: string,
	offered: readonly (Counted | LeftOut)[],
	machines: ReadonlySet<string> | undefined,
	folder: string = countsDir(),
): string {
	const lines = [
		"## Counts a Run From Another Machine May Read",
		"",
		"Written a file a section, where a strictly fenced run reads them and nothing else of pi's state. A section is left out whole where one value of it is no number, day, listed machine, cell's address or word of its own list.",
		"",
	];
	if (!A_DAY.test(day)) {
		return [...lines, "Nothing is written: it was asked for no day.", ""].join(
			"\n",
		);
	}
	for (const each of offered) {
		const listed = wordsOf(each.name) !== undefined;
		const name = listed ? each.name : "a section no list in code names";
		const why = listed
			? leftOut(day, each, machines, folder)
			: "it is written nowhere";
		if (why === undefined) {
			const rows = "rows" in each ? each.rows.length : 0;
			lines.push(`- ${name}: written, ${rows} rows`);
			continue;
		}
		lines.push(`- ${name}: left out: ${why}`);
		if (listed) {
			try {
				rmSync(fileOf(folder, day, each.name), { force: true });
			} catch {
				// Nothing there to take away, or a folder that is none.
			}
		}
	}
	try {
		aged(folder, day);
	} catch {
		// No folder yet, or one that can't be listed: nothing to age.
	}
	return [...lines, ""].join("\n");
}
