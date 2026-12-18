/**
 * The realm's waits on one named cell or machine for a UTC day, read
 * from every machine by whoever asks, with no cell on any of them
 * asked.
 *
 * Each machine counts its own waits (`waits-on-one.ts`) and writes
 * them where a run asked from another machine may read them
 * (`counts-shared.ts`). This asks each machine its node lists as
 * ready for the day's file, by a run of `cat` there in the one form
 * a session on a worker machine may ask a run in, reads its own
 * machine's file where it lies (asked first as a light read, which
 * a busy machine and one still being made ready take), and says the
 * machines side by side and their sum: the waits that day on a named
 * cell or machine for an act any cell could safely do, the hours
 * sessions stood in them, and the same for the acts one place must
 * do. Under them it sums each act's waits on the day itself, from
 * the machines whose files say them, and over the seven days each
 * machine's file holds: whoever keeps what an act waits on reads its
 * day there.
 *
 * What a machine answers is read as a stranger's: its section, its
 * day and every value are held to what such a count may hold
 * (`notHeld`), and an answer that fails is said as unread, with why,
 * never passed on. A machine that gave no file is said by what kept
 * it back (`whyNone`): it keeps none of the day, it had no room for
 * the read in time, or its node takes no such run. Questions are in
 * no sum: one put on the mesh is heard on every machine, so each
 * machine's count holds it.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/waits-of-realm.ts [--day YYYY-MM-DD]
 *
 * Without a day it reads the UTC day before today. The daily measure
 * run by a timer ends on the same reading as a section of its own
 * (`measure.ts`), so the realm's day is in the morning's report with
 * no cell reading it out.
 */

import { execFile } from "node:child_process";
import { readFileSync } from "node:fs";
import { hostname } from "node:os";
import { join } from "node:path";
import { COUNTS_IN_HOME, countsDir } from "../lib/internal/counts-folder.ts";
import { isRecord } from "../lib/internal/record.ts";
import { nodesMycelium } from "../lib/mesh/nodes-program.ts";
import { notHeld, wordsOf } from "./counts-shared.ts";
import { machinesListed } from "./runs-refused-there.ts";

const DAY_MS = 86_400_000;

/** The section each machine is asked for. */
const SECTION = "waits-on-one";

/**
 * How long one machine is waited on for its file: one with room
 * answers in two seconds, and a run waits its turn on a busy one.
 */
const ASKED_WITHIN_MS = 20_000;

/** How many machines are asked at once. */
const AT_ONCE = 16;

/** The largest answer read from a machine, in bytes. */
const ANSWER_MOST_BYTES = 1024 * 1024;

/** One machine's day, as its file says it. */
export interface MachinesDay {
	readonly sessions: number;
	readonly needless: number;
	readonly needlessHours: number;
	readonly onePlace: number;
	readonly onePlaceHours: number;
	/** Each act's waits and hours over the days the file holds. */
	readonly acts: readonly ActOver[];
	/** Each act's waits and hours on the day, where the file says them. */
	readonly actsOfDay: readonly ActOver[];
}

/** An act's waits over the days a machine's file holds. */
export interface ActOver {
	readonly act: string;
	readonly safely: string;
	readonly waits: number;
	readonly hours: number;
}

/** What a machine gave of a count: its day, or why it gave none. */
export type ReadOf<Day> =
	| { readonly machine: string; readonly day: Day }
	| { readonly machine: string; readonly unread: string };

/** What a machine gave: its day, or why it gave none. */
export type Read = ReadOf<MachinesDay>;

/** `value` as a count of things or of hours, nought where it is neither. */
export function amount(value: unknown): number {
	return typeof value === "number" && Number.isFinite(value) && value >= 0
		? value
		: 0;
}

/**
 * The rows of the count `section` in `answer`, the text of a
 * machine's file of `day`, with the day's own row, or why it holds
 * none that may be read. The reason is of fixed words and the
 * check's own, which name a column and a row and never a value.
 */
export function rowsIn(
	answer: string,
	day: string,
	section: string,
):
	| {
			readonly own: Record<string, unknown>;
			readonly rows: Record<string, unknown>[];
	  }
	| string {
	let file: unknown;
	try {
		file = JSON.parse(answer);
	} catch {
		return "its answer is no file of a count";
	}
	if (!isRecord(file) || file.section !== section || file.day !== day) {
		return "its answer is no count of this day";
	}
	if (!Array.isArray(file.rows)) return "its answer holds no rows";
	const why = notHeld(file.rows, wordsOf(section) ?? [], undefined);
	if (why !== undefined) return why;
	const rows = file.rows.filter(isRecord);
	const own = rows.find((row) => row.kind === "day" && row.day === day);
	return own === undefined
		? "its count holds no row of this day"
		: { own, rows };
}

/**
 * The day `day` in `answer`, the text of a machine's file, or why it
 * holds none that may be read ({@link rowsIn}).
 */
export function dayIn(answer: string, day: string): MachinesDay | string {
	const read = rowsIn(answer, day, SECTION);
	if (typeof read === "string") return read;
	const { own, rows: held } = read;
	const actsIn = (rows: readonly Record<string, unknown>[]) =>
		rows.flatMap((row) =>
			typeof row.act === "string" && typeof row.safely === "string"
				? [
						{
							act: row.act,
							safely: row.safely,
							waits: amount(row.waits),
							hours: amount(row.hours),
						},
					]
				: [],
		);
	return {
		sessions: amount(own.sessions),
		needless: amount(own.needless),
		needlessHours: amount(own["needless-hours"]),
		onePlace: amount(own["one-place"]),
		onePlaceHours: amount(own["one-place-hours"]),
		acts: actsIn(held.filter((row) => row.kind === "act")),
		actsOfDay: actsIn(
			held.filter((row) => row.kind === "day-act" && row.day === day),
		),
	};
}

/**
 * Each act's waits and hours summed over `lists`, a machine's each,
 * as a table under `said`, or no line where no list holds an act.
 */
function actsSummed(
	said: string,
	lists: readonly (readonly ActOver[])[],
): string[] {
	const acts = new Map<string, ActOver>();
	for (const act of lists.flat()) {
		const so = acts.get(act.act);
		acts.set(act.act, {
			...act,
			waits: (so?.waits ?? 0) + act.waits,
			hours: (so?.hours ?? 0) + act.hours,
		});
	}
	if (acts.size === 0) return [];
	return [
		said,
		"",
		"| Act | Could the waiting cell safely do it | Waits | Hours |",
		"| --- | --- | --- | --- |",
		...[...acts.values()]
			.sort((a, b) => b.hours - a.hours || a.act.localeCompare(b.act))
			.map(
				(act) =>
					`| ${act.act} | ${act.safely} | ${act.waits} | ${hours(act.hours)} |`,
			),
		"",
	];
}

/** `value` to two places, as a count's hours are said. */
function hours(value: number): number {
	return Math.round(value * 100) / 100;
}

/**
 * The realm's day as a report: a row a machine that gave its day,
 * their sum, each act's sum on the day and over the days the files
 * hold, and the machines that gave none with why. `reads` is every
 * machine asked.
 */
export function renderRealm(day: string, reads: readonly Read[]): string {
	const gave = reads.flatMap((read) => ("day" in read ? [read] : []));
	const none = reads.flatMap((read) => ("unread" in read ? [read] : []));
	const sum = (of: (one: MachinesDay) => number) =>
		hours(gave.reduce((total, read) => total + of(read.day), 0));
	const lines = [
		`# Waits on One Named Cell or Machine Across the Realm, ${day}`,
		"",
		`${gave.length} of the ${reads.length} machines asked gave their day. A wait is a thing a session's own line said it waited on; its hours are how long that line stood. Questions are in no sum: each machine's count holds every question its mesh heard.`,
		"",
		"| Machine | Sessions | Waits any cell could have ended | Hours | Waits one place must end | Hours |",
		"| --- | --- | --- | --- | --- | --- |",
		...[...gave]
			.sort(
				(a, b) =>
					b.day.needless - a.day.needless || a.machine.localeCompare(b.machine),
			)
			.map(
				({ machine, day: one }) =>
					`| ${machine} | ${one.sessions} | ${one.needless} | ${one.needlessHours} | ${one.onePlace} | ${one.onePlaceHours} |`,
			),
		`| **All ${gave.length}** | ${sum((one) => one.sessions)} | ${sum((one) => one.needless)} | ${sum((one) => one.needlessHours)} | ${sum((one) => one.onePlace)} | ${sum((one) => one.onePlaceHours)} |`,
		"",
	];
	const said = gave.filter((read) => read.day.actsOfDay.length > 0);
	lines.push(
		...actsSummed(
			`By act on ${day}, in the ${said.length} of them whose files say it:`,
			said.map((read) => read.day.actsOfDay),
		),
		...actsSummed(
			"By act, over the seven days each machine's file holds:",
			gave.map((read) => read.day.acts),
		),
	);
	return [...lines, ...gaveNone(none)].join("\n");
}

/**
 * The machines of `none`, which gave no day, as a report's last
 * lines: how many for each reason and which, or no line where every
 * machine gave its day.
 */
export function gaveNone(
	none: readonly { readonly machine: string; readonly unread: string }[],
): string[] {
	if (none.length === 0) return [];
	const by = new Map<string, string[]>();
	for (const { machine, unread } of none) {
		by.set(unread, [...(by.get(unread) ?? []), machine]);
	}
	return [
		"Gave no day:",
		"",
		...[...by].map(
			([why, machines]) =>
				`- ${machines.length}: ${why} (${machines.sort().join(", ")})`,
		),
		"",
	];
}

/**
 * The machines in `printed`, as `mycelium machines -o json` prints
 * them, that say they are ready, or undefined where it lists none.
 */
export function readyIn(printed: string | undefined): string[] | undefined {
	let answer: unknown;
	try {
		answer = JSON.parse(printed ?? "");
	} catch {
		return undefined;
	}
	const ok = isRecord(answer) ? answer.Ok : undefined;
	const machines = isRecord(ok) ? ok.Machines : undefined;
	if (!Array.isArray(machines)) return undefined;
	return machines.flatMap((machine) =>
		isRecord(machine) &&
		typeof machine.name === "string" &&
		machine.state === "ready"
			? [machine.name]
			: [],
	);
}

/** This machine's own file of `day` for `section`, or nothing where it keeps none. */
function ownFile(day: string, section: string): string | undefined {
	try {
		return readFileSync(join(countsDir(), day, `${section}.json`), "utf8");
	} catch {
		// Not counted here that day, or not offered.
		return undefined;
	}
}

/** Why a machine asked for its file gave none, in fixed words. */
export interface NoFile {
	readonly none: string;
}

/** A machine keeps no file of the day. */
const KEEPS_NONE = "it keeps no file of the day";

/** A run on a machine ended for no cause this knows. */
const NOT_READ = "its file could not be read there";

/** A machine gave no file, and what asked it can't say why. */
const GAVE_NONE = "it gave no file of the day, or no answer";

/**
 * What asks a machine for its file of a day: the file's text, why it
 * gave none, or nothing where the asker can't say why.
 */
export type AskMachine = (
	machine: string,
	day: string,
) => Promise<string | NoFile | undefined>;

/**
 * Why a run of `cat` on another machine gave no file, from how it
 * ended (`timedOut`, where it was stopped at the wait's end) and
 * what it wrote to its error stream, `said`: a machine whose
 * launcher says the run waits its turn had no room for it. The
 * reason is of fixed words: nothing the machine or its node wrote is
 * passed on.
 */
export function whyNone(timedOut: boolean, said: string): string {
	const within = `inside ${ASKED_WITHIN_MS / 1000} s`;
	if (timedOut) {
		return /: waits: /.test(said)
			? `it had no room for the read ${within}`
			: `it gave no answer ${within}`;
	}
	if (/\bNo such file or directory\b/.test(said)) return KEEPS_NONE;
	if (/\brefuses: being emptied\b/.test(said)) {
		return "it is being emptied and takes no run";
	}
	if (/\btolerates stepping\b/.test(said)) {
		return "it takes only a run that tolerates stepping, and took none from here";
	}
	if (/\bnowhere:/.test(said)) return "its node placed no run on it";
	return NOT_READ;
}

/**
 * The words that ask a read as one core's work, on a machine that is
 * stepping too: a read of one file is no heavy run, and it changes
 * nothing on a machine still being made ready.
 */
const LIGHT = ["--need", "cores=1", "--tolerate", "stepping"];

/**
 * What a machine gave when asked through `run`, first as a light
 * read and, where that ended for no cause this knows, again in the
 * one form every node takes: a node from before a worker could say
 * a run's cores or what it tolerates refuses the light words, each
 * in words of its own.
 */
export async function lightFirst(
	run: (more: readonly string[]) => Promise<string | NoFile>,
): Promise<string | NoFile> {
	const light = await run(LIGHT);
	return typeof light !== "string" && light.none === NOT_READ ? run([]) : light;
}

/**
 * What `machine` answers when asked for its file of `day` for the
 * count `section`, or why it gave none: a run of `cat` there, asked
 * as a light read first (`lightFirst`). This machine is asked
 * nothing: no run names the machine it is asked from.
 */
export function fileAsked(
	machine: string,
	day: string,
	section: string,
): Promise<string | NoFile> {
	if (machine === hostname()) {
		return Promise.resolve(ownFile(day, section) ?? { none: KEEPS_NONE });
	}
	const file = `${COUNTS_IN_HOME}/${day}/${section}.json`;
	return lightFirst(
		(more) =>
			new Promise((resolve) => {
				execFile(
					nodesMycelium(),
					[
						"run",
						"--need",
						`machine=${machine}`,
						...more,
						"--",
						"sh",
						"-c",
						`cat "$HOME/${file}"`,
					],
					{
						encoding: "utf8",
						maxBuffer: ANSWER_MOST_BYTES,
						timeout: ASKED_WITHIN_MS,
					},
					(failed, out, said) =>
						resolve(
							failed ? { none: whyNone(failed.killed === true, said) } : out,
						),
				);
			}),
	);
}

/**
 * Each of `machines`' day of the count `section`, a few asked at
 * once through `ask`, in the order they were given, each answer
 * read by `read`. A machine that gave no file is said unread by the
 * asker's own reason, or by one that covers every cause where the
 * asker gave none.
 */
export async function readEach<Day>(
	machines: readonly string[],
	day: string,
	section: string,
	read: (answer: string, day: string) => Day | string,
	ask: AskMachine = (machine, of) => fileAsked(machine, of, section),
): Promise<ReadOf<Day>[]> {
	const reads: ReadOf<Day>[] = [];
	const left = [...machines.entries()];
	const one = async (): Promise<void> => {
		for (let next = left.shift(); next; next = left.shift()) {
			const [at, machine] = next;
			const answer = await ask(machine, day);
			const gave =
				typeof answer === "string"
					? read(answer, day)
					: (answer?.none ?? GAVE_NONE);
			reads[at] =
				typeof gave === "string"
					? { machine, unread: gave }
					: { machine, day: gave };
		}
	};
	await Promise.all(Array.from({ length: AT_ONCE }, one));
	return reads;
}

/** Each of `machines`' day, asked through `ask`, in the order they were given. */
export function readRealm(
	machines: readonly string[],
	day: string,
	ask?: AskMachine,
): Promise<Read[]> {
	return readEach(machines, day, SECTION, dayIn, ask);
}

/** The machines this machine's node lists as ready, or undefined where it lists none. */
export type Listed = () => string[] | undefined;

/**
 * A realm's day as a section of the daily measure, under the heading
 * `title`: what `report` says of the machines `listed` gives, a
 * heading one step down. A node that lists no machines, or a reading
 * that throws, is said in the section's place: a day's measure is
 * worth more than one section of it.
 */
export async function sectionOf(
	title: string,
	listed: Listed,
	report: (machines: string[]) => Promise<string>,
): Promise<string> {
	try {
		const machines = listed();
		if (machines === undefined) {
			return `## ${title}\n\nThis machine's node lists no machines to ask.\n`;
		}
		return (await report(machines)).replace(/^#/, "##");
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `## ${title}\n\nNot read this time: ${why}\n`;
	}
}

/** The machines this machine's node lists as ready. */
export const readyHere: Listed = () => readyIn(machinesListed());

/**
 * A count's day over the realm, both ways it is said: `report`, of
 * the machines it is given, and `section`, of those `listed` gives,
 * as a section of the daily measure under `title`. Each machine is
 * asked for its file of the count `name`, read by `read`, and what
 * they gave is said by `render`.
 */
export function realmCount<Day>(
	name: string,
	title: (day: string) => string,
	read: (answer: string, day: string) => Day | string,
	render: (day: string, reads: readonly ReadOf<Day>[]) => string,
): {
	readonly report: (
		day: string,
		machines: readonly string[],
		ask?: AskMachine,
	) => Promise<string>;
	readonly section: (
		day: string,
		listed?: Listed,
		ask?: AskMachine,
	) => Promise<string>;
} {
	const report = async (
		day: string,
		machines: readonly string[],
		ask?: AskMachine,
	) => render(day, await readEach(machines, day, name, read, ask));
	return {
		report,
		section: (day, listed = readyHere, ask) =>
			sectionOf(title(day), listed, (machines) => report(day, machines, ask)),
	};
}

/**
 * The realm's `day` as a section of the daily measure: the machines
 * `listed` gives, each asked through `ask`.
 */
export function realmSection(
	day: string,
	listed: Listed = readyHere,
	ask?: AskMachine,
): Promise<string> {
	return sectionOf(
		`Waits on One Named Cell or Machine Across the Realm, ${day}`,
		listed,
		async (machines) => renderRealm(day, await readRealm(machines, day, ask)),
	);
}

const USAGE = "Usage: node scripts/waits-of-realm.ts [--day YYYY-MM-DD]";

/** The day a run was told, the day before `now` where it was told none, or nothing. */
export function dayTold(
	args: readonly string[],
	now: number,
): string | undefined {
	if (args.length === 0) {
		return new Date(now - DAY_MS).toISOString().slice(0, 10);
	}
	const [flag, day, ...more] = args;
	const dated =
		flag === "--day" &&
		day !== undefined &&
		more.length === 0 &&
		/^\d{4}-\d{2}-\d{2}$/.test(day) &&
		Number.isFinite(Date.parse(`${day}T00:00:00.000Z`));
	return dated ? day : undefined;
}

/**
 * Runs a command that reads a realm's day: prints what `report` says
 * of the day it was told and the machines this machine's node lists
 * as ready. It ends 2, saying `usage`, where it was told no day it
 * can take, and 1 where the node lists no machines.
 */
export async function runTold(
	usage: string,
	report: (day: string, machines: string[]) => Promise<string>,
): Promise<void> {
	const day = dayTold(process.argv.slice(2), Date.now());
	if (day === undefined) {
		console.error(usage);
		process.exit(2);
	}
	const machines = readyHere();
	if (machines === undefined) {
		console.error("This machine's node lists no machines to ask.");
		process.exit(1);
	}
	process.stdout.write(await report(day, machines));
}

if (import.meta.main) {
	await runTold(USAGE, async (day, machines) =>
		renderRealm(day, await readRealm(machines, day)),
	);
}
