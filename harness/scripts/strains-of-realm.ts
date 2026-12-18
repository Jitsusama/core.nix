/**
 * The strains of the mycelium's own that were sensed on a UTC day,
 * and what came of each: counted on each machine from its own record,
 * and read from every machine by whoever asks, with no cell on any of
 * them asked.
 *
 * A strain is sensed where it is: a cell's own harness reads that it
 * is put more by address than a cell can take, that it rests on a wait
 * nothing will end, or that a call of its own keeps being refused, and
 * keeps each move as a line of its machine's record of strains
 * (`lib/mesh/strain.ts`). Whether every strain that was sensed became
 * a need or a turn within minutes was read by hand from two machines'
 * records of thirty-two, since a run asked from another machine is
 * fenced off the mesh's folder. So each machine counts its own day
 * here and writes it where such a run may read it
 * (`counts-shared.ts`), and this asks each machine its node lists as
 * ready for the day's file and says the kinds side by side over the
 * realm.
 *
 * A row holds a kind, a day and numbers: never a cell's address, a
 * need's id or a word of why. A kind this code doesn't know is
 * counted as another kind, so no key a cell wrote is said. What a
 * machine answers is read as a stranger's, held to what such a count
 * may hold (`notHeld`).
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/strains-of-realm.ts [--day YYYY-MM-DD]
 *
 * Without a day it reads the UTC day before today. The daily measure
 * run by a timer ends on the same reading (`measure.ts`). A machine
 * no daily measure runs on writes its own day as a session there
 * closes one (`idle-cells.ts --sums`).
 */

import { readFileSync } from "node:fs";
import { stateDir } from "../lib/internal/paths.ts";
import { isRecord } from "../lib/internal/record.ts";
import { strainFile } from "../lib/mesh/strain.ts";
import type { Counted, LeftOut } from "./counts-shared.ts";
import {
	type AskMachine,
	amount,
	gaveNone,
	type Listed,
	type ReadOf,
	readEach,
	readyHere,
	rowsIn,
	runTold,
	sectionOf,
} from "./waits-of-realm.ts";
import { notWorksMesh } from "./waits-on-one.ts";

/** The count's name where a run from another machine reads it. */
const SECTION = "strains-sensed";

const HEADING = "Strains Sensed Here";

/** The kinds a row may name, as a strain's key says its own. */
const KINDS = ["overloaded", "still", "refused", "failed"] as const;

/** What a kind this code doesn't know is counted as. */
const ANOTHER = "another";

/** A kind as a row names it. */
type Kind = (typeof KINDS)[number] | typeof ANOTHER;

/** How soon after it was sensed a need counts as put within minutes. */
const WITHIN_S = 300;

/** What came of one kind's strains on a day. */
export interface KindOfDay {
	/** Strains first read as standing that day. */
	readonly sensed: number;
	/** Strains said again that day as standing since an earlier one. */
	readonly stood: number;
	/** Those that became a need a cell took, or a turn of the cell's own. */
	readonly needed: number;
	/** Of them, those sensed that day and so within {@link WITHIN_S} of it. */
	readonly within: number;
	/** The longest one sensed that day waited to be needed, in seconds. */
	readonly slowest: number;
	/** Tries that put no need. */
	readonly unneeded: number;
	/** Needs held back before the network was asked. */
	readonly held: number;
	/** Needs a cell was started for. */
	readonly started: number;
	/** Strains that eased. */
	readonly eased: number;
}

/** The figures of a kind's day, in the order a table shows them. */
const FIGURES: readonly (keyof KindOfDay)[] = [
	"sensed",
	"stood",
	"needed",
	"within",
	"slowest",
	"unneeded",
	"held",
	"started",
	"eased",
];

/** A day of none. */
const NONE: KindOfDay = {
	sensed: 0,
	stood: 0,
	needed: 0,
	within: 0,
	slowest: 0,
	unneeded: 0,
	held: 0,
	started: 0,
	eased: 0,
};

/** A machine's day: each kind that held anything. */
export type StrainsOfDay = Readonly<Partial<Record<Kind, KindOfDay>>>;

/** The kind a strain's key says, or another where this code knows none. */
function kindOf(strain: unknown): Kind {
	const said = typeof strain === "string" ? strain.split("/")[1] : undefined;
	return KINDS.find((kind) => kind === said) ?? ANOTHER;
}

/** `of` with each figure of `more` added, the slowest kept as the longer. */
function added(of: KindOfDay, more: Partial<KindOfDay>): KindOfDay {
	const sum = { ...of };
	for (const figure of FIGURES) {
		const one = more[figure] ?? 0;
		sum[figure] =
			figure === "slowest" ? Math.max(sum[figure], one) : sum[figure] + one;
	}
	return sum;
}

/**
 * What came of each kind in `lines`, a day's record of strains as it
 * was kept, oldest first. A line that is no record, or says no strain
 * or move, counts for nothing: the record is appended to by every
 * session of a machine, and one cut short is no line.
 */
export function strainsCounted(lines: readonly unknown[]): StrainsOfDay {
	const day: Partial<Record<Kind, KindOfDay>> = {};
	// When each strain was sensed this day, by its own key. One that
	// stands since an earlier day was sensed then: its need on a later
	// day is counted, and how long it took is not this day's to say.
	const sensed = new Map<string, number>();
	for (const line of lines) {
		if (!isRecord(line) || typeof line.strain !== "string") continue;
		const kind = kindOf(line.strain);
		const at = Date.parse(String(line.at ?? ""));
		const count = (more: Partial<KindOfDay>) => {
			day[kind] = added(day[kind] ?? NONE, more);
		};
		if (line.moved === "stands") {
			if (line.since === undefined) sensed.set(line.strain, at);
			else sensed.delete(line.strain);
			count(line.since === undefined ? { sensed: 1 } : { stood: 1 });
		} else if (line.moved === "needed") {
			const since = sensed.get(line.strain);
			const waited =
				since === undefined || Number.isNaN(at) || Number.isNaN(since)
					? undefined
					: Math.max(0, Math.round((at - since) / 1000));
			count({
				needed: 1,
				within: waited !== undefined && waited <= WITHIN_S ? 1 : 0,
				slowest: waited ?? 0,
				started: line.started === undefined ? 0 : 1,
			});
		} else if (line.moved === "unneeded") {
			count(line.held === true ? { held: 1 } : { unneeded: 1 });
		} else if (line.moved === "eased") {
			count({ eased: 1 });
		}
	}
	return day;
}

/** Every kind of `day` added into one. */
function total(day: StrainsOfDay): KindOfDay {
	return Object.values(day).reduce<KindOfDay>(added, NONE);
}

/** `day` as rows a run from another machine may read: numbers alone. */
export function sharedStrains(day: string, counted: StrainsOfDay): Counted {
	return {
		name: SECTION,
		day,
		rows: [
			{ kind: "day", day, ...total(counted) },
			...Object.entries(counted).map(([kind, of]) => ({ kind, day, ...of })),
		],
	};
}

/** A table's row: a name, then each figure of `of`. */
function row(name: string, of: KindOfDay): string {
	return `| ${[name, ...FIGURES.map((figure) => of[figure])].join(" | ")} |`;
}

/** A table's two opening lines, its first column named `first`. */
function opening(first: string): string[] {
	return [
		`| ${first} | Sensed | Stood since before | Became a need or a turn | Within five minutes | Slowest, seconds | Tries with none | Held | Cells started | Eased |`,
		"| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
	];
}

/** The kinds of `day` as a table's rows, the most sensed first. */
function kindsRows(day: StrainsOfDay): string[] {
	return Object.entries(day)
		.sort(([a, x], [b, y]) => y.sensed - x.sensed || a.localeCompare(b))
		.map(([kind, of]) => row(kind, of));
}

/** This machine's day as the measure's section says it. */
export function formatStrains(day: string, counted: StrainsOfDay): string {
	const all = total(counted);
	if (Object.keys(counted).length === 0) {
		return `## ${HEADING}, ${day}\n\nThis machine's record of strains holds none for the day.\n`;
	}
	return [
		`## ${HEADING}, ${day}`,
		"",
		`By this machine's record of strains: ${all.sensed} were sensed, ${all.needed} became a need a cell took or a turn of the cell's own, ${all.within} of them within five minutes of being sensed, and a cell was started for ${all.started}. A strain is sensed by the harness of the cell it is of, with no cell watching another.`,
		"",
		...opening("Kind"),
		...kindsRows(counted),
		"",
	].join("\n");
}

/** A day's record of strains in `mesh`, a line a move, or none kept. */
function keptOf(mesh: string, day: string): unknown[] {
	let said: string;
	try {
		said = readFileSync(
			strainFile(mesh, Date.parse(`${day}T12:00:00.000Z`)),
			"utf8",
		);
	} catch (error) {
		if (isRecord(error) && error.code === "ENOENT") return [];
		throw error;
	}
	return said.split("\n").flatMap((line) => {
		try {
			return line === "" ? [] : [JSON.parse(line)];
		} catch {
			// A line cut short as it was appended is no line yet.
			return [];
		}
	});
}

/**
 * The section for `day` and what it offers the folder of counts, read
 * from the record of strains in `mesh`. A run whose mesh is not the
 * work realm's counts nothing and says so. A failure is said in the
 * section's place rather than costing the morning its report, and its
 * rows are left out in fixed words, since a failure's own may name a
 * path.
 */
export function strainsOfDay(
	day: string,
	mesh: string = stateDir("mesh-workflow"),
	staysHere: () => string | undefined = notWorksMesh,
): { readonly section: string; readonly counted: Counted | LeftOut } {
	try {
		const leftOut = staysHere();
		if (leftOut !== undefined) {
			return {
				section: `## ${HEADING}, ${day}\n\nNot counted: ${leftOut}.\n`,
				counted: { name: SECTION, leftOut },
			};
		}
		const counted = strainsCounted(keptOf(mesh, day));
		return {
			section: formatStrains(day, counted),
			counted: sharedStrains(day, counted),
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return {
			section: `## ${HEADING}, ${day}\n\nNot counted this time: ${why}\n`,
			counted: { name: SECTION, leftOut: "it wasn't counted this time" },
		};
	}
}

/** What a machine gave: its day, or why it gave none. */
export type Read = ReadOf<StrainsOfDay>;

/** A kind's day as a row of a machine's file says it. */
function kindIn(row: Record<string, unknown>): KindOfDay {
	const kind = { ...NONE };
	for (const figure of FIGURES) kind[figure] = amount(row[figure]);
	return kind;
}

/**
 * The day `day` in `answer`, the text of a machine's file, or why it
 * holds none that may be read, in fixed words that never say a value.
 */
export function dayIn(answer: string, day: string): StrainsOfDay | string {
	const read = rowsIn(answer, day, SECTION);
	if (typeof read === "string") return read;
	const kinds: Partial<Record<Kind, KindOfDay>> = {};
	for (const one of read.rows) {
		if (one.day !== day || one.kind === "day") continue;
		const kind = kindOf(`strain/${String(one.kind)}`);
		kinds[kind] = added(kinds[kind] ?? NONE, kindIn(one));
	}
	return kinds;
}

/**
 * The realm's day as a report: a row a kind over every machine that
 * gave its day, then a row a machine whose day holds anything, how
 * many gave a day of none, and the machines that gave no day with
 * why. `reads` is every machine asked.
 */
export function renderRealm(day: string, reads: readonly Read[]): string {
	const gave = reads.flatMap((read) => ("day" in read ? [read] : []));
	const none = reads.flatMap((read) => ("unread" in read ? [read] : []));
	const realm: Partial<Record<Kind, KindOfDay>> = {};
	for (const { day: one } of gave) {
		for (const [kind, of] of Object.entries(one)) {
			const named = kindOf(`strain/${kind}`);
			realm[named] = added(realm[named] ?? NONE, of);
		}
	}
	const all = total(realm);
	const some = gave
		.map(({ machine, day: one }) => ({ machine, sum: total(one) }))
		.filter(({ sum }) => FIGURES.some((figure) => sum[figure] > 0))
		.sort(
			(a, b) =>
				b.sum.sensed - a.sum.sensed || a.machine.localeCompare(b.machine),
		);
	const quiet = gave.length - some.length;
	return [
		`# Strains Sensed Across the Realm, ${day}`,
		"",
		`${gave.length} of the ${reads.length} machines asked gave their day. Each counts what its own sessions' harnesses sensed of themselves: ${all.sensed} strains were sensed, ${all.needed} became a need a cell took or a turn of the cell's own, ${all.within} of them within five minutes of being sensed, and a cell was started for ${all.started}.`,
		"",
		...opening("Kind"),
		...kindsRows(realm),
		row(`**All ${gave.length}**`, all),
		"",
		...opening("Machine"),
		...some.map(({ machine, sum }) => row(machine, sum)),
		"",
		...(quiet > 0
			? [`${quiet} of them gave a day with no strain sensed.`, ""]
			: []),
		...gaveNone(none),
	].join("\n");
}

/** The realm's `day` as a report, its `machines` each asked through `ask`. */
export async function strainsOfRealm(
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
export function strainsRealmSection(
	day: string,
	listed: Listed = readyHere,
	ask?: AskMachine,
): Promise<string> {
	return sectionOf(
		`Strains Sensed Across the Realm, ${day}`,
		listed,
		(machines) => strainsOfRealm(day, machines, ask),
	);
}

if (import.meta.main) {
	await runTold(
		"Usage: node scripts/strains-of-realm.ts [--day YYYY-MM-DD]",
		strainsOfRealm,
	);
}
