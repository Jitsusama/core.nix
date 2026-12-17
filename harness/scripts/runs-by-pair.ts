/**
 * The runs one machine asked of another, for the daily measure.
 *
 * Joel, 11 December 2026: "we need to support running commands across
 * machines connected to the mycelium. not being able to keeps
 * important shit from happening." Whether a command asked on one
 * machine runs on another was known only when a session hit a
 * refusal and said so. This counts it from what this machine's
 * mycelium node already keeps: its record of runs, a line as each
 * begins and a line as it ends, and the lines its log says of a run
 * it refused before one began.
 *
 * A row is a pair of machines, the one a run was asked from and the
 * one it ran on, with how many began and how each ended: 0, its
 * asker let go, 126 (the far fence refused the folder it began in),
 * any other exit, stopped, failed (the far machine refused it), or
 * no end kept. Then each reason a run failed or was refused, with
 * its count. A machine made by number is said as "a made machine",
 * so thirty of them are one row and no machine's name is kept.
 *
 * A run that reached its machine through a third is a row apart from
 * the same pair's direct runs, naming the third. Joel, 4 December
 * 2026: "mycelium cannot be a hub and spoke", so how much goes by a
 * hub is counted, not folded in. The asking node says the third as
 * `through`; on any other machine the line's own name tells it, since
 * a run is named for the node that placed it, and one placed by a
 * machine it neither came from nor ran on went through that machine.
 *
 * The record is one file nothing cuts: 27 days of it were 940 MB on
 * the person's machine on 16 December 2026, more than one string
 * holds, so the first read at home failed whole. It is read a piece
 * at a time, from near the day's first line, found by halving since
 * a line is kept as it happens, to the file's end; and a record that
 * can't be read is said in the section, never thrown at the measure.
 * A node that bounds its record sets the older part aside under the
 * same name with `.1` after: that is read first, the same way.
 *
 * A run another machine's own node refused, before any link carried
 * it or at its end of one, is in no record here. Each machine's node
 * counts those by day, each under a name that says why, and says the
 * counts with its record, which this machine's node hears: they are
 * read from its list of machines (`runs-refused-there.ts`), by
 * machine and by why, with what a node still says of each machine
 * that has left.
 *
 * What it can't see is said in the section itself: only this
 * machine's record is read, so a run asked on another machine of a
 * third is counted on neither row here, and a machine whose node
 * says no count of its refusals is told apart from one that refused
 * none.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/runs-by-pair.ts [--day YYYY-MM-DD]
 */

import { execFileSync } from "node:child_process";
import {
	closeSync,
	existsSync,
	fstatSync,
	openSync,
	readFileSync,
	readSync,
} from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import type { Counted, LeftOut } from "./counts-shared.ts";
import { RUNS_COUNT, runsCounted } from "./runs-counted.ts";
import {
	machineNames,
	machinesListed,
	type RefusedThere,
	refusedThere,
} from "./runs-refused-there.ts";

const DAY_MS = 86_400_000;

/** How much of the record one read takes, in bytes. */
const PIECE = 4 * 1024 * 1024;

/**
 * How long before a day's start its first line is looked for: two
 * lines kept a moment apart may lie out of order.
 */
const SLACK_MS = 60_000;

/** How a pair's runs ended, by count. */
export interface PairRow {
	readonly from: string;
	readonly on: string;
	/** The machine it was asked through, or nothing where it went direct. */
	readonly through: string;
	began: number;
	/** Of those that began, how many were a named act. */
	acts: number;
	ok: number;
	letGo: number;
	fenced: number;
	exited: number;
	stopped: number;
	failed: number;
	open: number;
}

/** A pair's row before any run of it is counted. */
export function noRuns(from: string, on: string, through: string): PairRow {
	return {
		from,
		on,
		through,
		began: 0,
		acts: 0,
		ok: 0,
		letGo: 0,
		fenced: 0,
		exited: 0,
		stopped: 0,
		failed: 0,
		open: 0,
	};
}

/** A day's runs by pair, and why those that didn't run didn't. */
export interface RunsReport {
	readonly rows: readonly PairRow[];
	/** Each reason a run that began failed, with its count. */
	readonly failed: ReadonlyMap<string, number>;
	/** Each reason the node's log says it refused a run, with its count. */
	readonly refused: ReadonlyMap<string, number> | undefined;
	/** Lines of the record that were no run's line. */
	readonly unread: number;
	/**
	 * What each machine's node says its own socket refused, or nothing
	 * where this machine's node listed no machines.
	 */
	readonly there?: RefusedThere | undefined;
}

/** A machine made by number: its name ends in a dash and eight digits or more. */
const MADE = /-\d{8,}$/;

/** A machine as a row names it. */
export function named(machine: string): string {
	return MADE.test(machine) ? "a made machine" : machine;
}

/**
 * A reason as it is counted: each quest's id, each machine made by
 * number, each quoted word and each number said as a placeholder, so
 * one refusal met on thirty machines or for thirty quests is one
 * line, cut where a line of the report ends. A quest's id is read
 * first, since the date in it would else read as a made machine's
 * number.
 */
export function reason(why: string): string {
	const said = why
		.replace(/\s+/g, " ")
		.replace(/\b(?:QEST|HYPH)-\d{8}-[A-Z0-9]+\b/g, "QUEST")
		.replace(/[\w.-]+-\d{8,}/g, "MADE")
		.replace(/"[^"]*"/g, '"…"')
		.replace(/\d+/g, "N")
		.trim();
	return said.length > 140 ? `${said.slice(0, 139)}…` : said;
}

/**
 * Count the runs among the record's `lines` that began from `since`
 * up to `until`.
 */
export function runsByPair(
	lines: Iterable<string>,
	since: number,
	until: number,
): Omit<RunsReport, "refused"> {
	const rows = new Map<string, PairRow>();
	const began = new Map<string, PairRow>();
	const failed = new Map<string, number>();
	let unread = 0;
	for (const line of lines) {
		if (line.trim() === "") continue;
		const said = parsed(line);
		const run = said?.run;
		if (said === undefined || typeof run !== "string") {
			unread++;
			continue;
		}
		if ("ended" in said) {
			const row = began.get(run);
			if (row === undefined) continue;
			began.delete(run);
			row.open--;
			const why = ended(row, said.ended);
			if (why !== undefined) failed.set(why, (failed.get(why) ?? 0) + 1);
			continue;
		}
		const at = Date.parse(String(said.at));
		if (!(at >= since && at < until)) continue;
		const from = named(String(said.from));
		const on = named(String(said.on));
		const through = wentThrough(run, said);
		const key = `${from}\n${on}\n${through}`;
		const row = rows.get(key) ?? noRuns(from, on, through);
		rows.set(key, row);
		row.began++;
		row.open++;
		if (typeof said.act === "string") row.acts++;
		began.set(run, row);
	}
	const sorted = [...rows.values()].sort(
		(a, b) =>
			b.began - a.began ||
			a.from.localeCompare(b.from) ||
			a.on.localeCompare(b.on) ||
			a.through.localeCompare(b.through),
	);
	return { rows: sorted, failed, unread };
}

/** What ends a run's name, after the machine whose node placed it. */
const PLACED_AT = /\.\d+$/;

/**
 * The machine the run `run` went through, as a row names it, where
 * its first line `said` tells one: the one its asking node says, or
 * the node that placed it, where it neither came from that machine
 * nor ran on it. Nothing where it went direct.
 */
function wentThrough(run: string, said: Record<string, unknown>): string {
	if (typeof said.through === "string") return named(said.through);
	if (!PLACED_AT.test(run)) return "";
	const placer = run.replace(PLACED_AT, "");
	return placer === said.from || placer === said.on ? "" : named(placer);
}

/** One line of the record, where it is a JSON object. */
function parsed(line: string): Record<string, unknown> | undefined {
	try {
		const said: unknown = JSON.parse(line);
		return typeof said === "object" && said !== null && !Array.isArray(said)
			? (said as Record<string, unknown>)
			: undefined;
	} catch {
		return undefined;
	}
}

/** Count how a run of `row` ended, answering why where it failed. */
function ended(row: PairRow, how: unknown): string | undefined {
	const said = typeof how === "object" && how !== null ? how : {};
	if ("Exited" in said) {
		if (said.Exited === 0) row.ok++;
		else if (said.Exited === 126) row.fenced++;
		else row.exited++;
		return undefined;
	}
	if ("Stopped" in said) {
		if (said.Stopped === "its asker let go") row.letGo++;
		else row.stopped++;
		return undefined;
	}
	row.failed++;
	return reason("Failed" in said ? String(said.Failed) : JSON.stringify(how));
}

/**
 * When the first whole line of `piece` that says a time was kept.
 * The piece is cut from the middle of the record, so what stands
 * before its first newline is the end of another line.
 */
function keptAt(piece: Buffer): number | undefined {
	let start = piece.indexOf(0x0a) + 1;
	if (start === 0) return undefined;
	for (;;) {
		const end = piece.indexOf(0x0a, start);
		if (end < 0) return undefined;
		const said = parsed(piece.toString("utf8", start, end));
		const at = Date.parse(String(said?.at));
		if (!Number.isNaN(at)) return at;
		start = end + 1;
	}
}

/**
 * Where in the record `file`, `size` bytes long, to read from so no
 * line kept from `since` on is missed: found by halving, since a
 * line is kept as it happens. A place whose lines say no time is
 * taken as late enough, so the read begins before it.
 */
function placeOf(
	file: number,
	size: number,
	since: number,
	piece: number,
): number {
	const buffer = Buffer.alloc(piece);
	let before = 0;
	let after = size;
	while (after - before > piece) {
		const middle = before + Math.floor((after - before) / 2);
		const got = readSync(file, buffer, 0, piece, middle);
		const at = keptAt(buffer.subarray(0, got));
		if (at !== undefined && at < since - SLACK_MS) before = middle;
		else after = middle;
	}
	return before;
}

/**
 * The lines of the record at `path` that were kept from `since` on,
 * and some before them, each read whole and `piece` bytes of the
 * file held at a time.
 */
function* linesSince(
	path: string,
	since: number,
	piece: number,
): Generator<string> {
	const file = openSync(path, "r");
	try {
		let place = placeOf(file, fstatSync(file).size, since, piece);
		// What stands before the first newline, read from the middle of
		// the file, is the end of a line kept before the day.
		let partial = place > 0;
		let rest = Buffer.alloc(0);
		const buffer = Buffer.alloc(piece);
		for (;;) {
			const got = readSync(file, buffer, 0, piece, place);
			if (got === 0) break;
			place += got;
			let start = 0;
			for (;;) {
				const end = buffer.subarray(0, got).indexOf(0x0a, start);
				if (end < 0) break;
				const line = Buffer.concat([rest, buffer.subarray(start, end)]);
				rest = Buffer.alloc(0);
				start = end + 1;
				if (partial) partial = false;
				else yield line.toString("utf8");
			}
			rest = Buffer.concat([rest, buffer.subarray(start, got)]);
		}
		if (!partial && rest.length > 0) yield rest.toString("utf8");
	} finally {
		closeSync(file);
	}
}

/** What a line of the node's log says of a run refused, before its reason. */
const REFUSED = /(?:a run is refused|run: refused a run [^:]*): (.*)$/;

/** The same, as the journal is asked for those lines alone. */
const SAYS_REFUSED = "a run is refused: |run: refused a run ";

/** Each reason the lines of `log` say a run was refused, with its count. */
export function refusedByReason(log: string): Map<string, number> {
	const reasons = new Map<string, number>();
	for (const line of log.split("\n")) {
		const why = REFUSED.exec(line)?.[1];
		if (why === undefined) continue;
		const said = reason(why);
		reasons.set(said, (reasons.get(said) ?? 0) + 1);
	}
	return reasons;
}

/** The section, as the measure's report holds it. */
export function formatRuns(report: RunsReport, day: string): string {
	const lines = [`## Runs Across Machines, ${day}`, ""];
	if (report.rows.length === 0) {
		lines.push("This machine's node began no run that day.", "");
	} else {
		lines.push(
			"| From | On | Through | Began | Ended 0 | Asker let go | 126 | Other exit | Stopped | Failed | No end | Acts |",
			"|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
		);
		for (const row of report.rows) {
			lines.push(
				`| ${row.from} | ${row.on} | ${row.through} | ${row.began} | ${row.ok} | ${row.letGo} | ${row.fenced} | ${row.exited} | ${row.stopped} | ${row.failed} | ${row.open} | ${row.acts} |`,
			);
		}
		const all = report.rows.reduce((sum, row) => sum + row.began, 0);
		const hub = report.rows.reduce(
			(sum, row) => sum + (row.through === "" ? 0 : row.began),
			0,
		);
		lines.push(
			"",
			`Through a third machine: ${hub} of the ${all} that began; the rest went direct.`,
			"",
		);
	}
	lines.push(...counted("Began and failed, by reason:", report.failed));
	lines.push(
		...(report.refused === undefined
			? ["Refused before a run began: this node's log couldn't be read.", ""]
			: counted(
					"Refused before a run began, by this node's log:",
					report.refused,
				)),
	);
	lines.push(...refusedAtTheirOwn(report.there));
	if (report.unread > 0) {
		lines.push(`${report.unread} lines of the record were no run's line.`, "");
	}
	lines.push(
		"Known wrong: only this machine's record is read, so a run asked on another machine of a third is on no row unless it went through this one; 126 is read as the far fence refusing the folder, which any command ending 126 looks like; a refusal by another machine's node is counted only where that node says its day's count, under the name it counted it by, which says why and nothing of what was asked; a machine that has left is counted only while another machine's node still holds the last count its link carried, and only the 64 that left most recently; a run this machine's own node refused a worker machine may be on both lists of refusals; the log says a kind of refusal 60 times an hour at most.",
		"",
	);
	return lines.join("\n");
}

/** The runs each machine's own node refused and why, as the section says them. */
function refusedAtTheirOwn(there: RefusedThere | undefined): string[] {
	if (there === undefined) {
		return [
			"Refused by a machine's own node before a run began: this machine's node listed no machines, so none is counted.",
			"",
		];
	}
	const left =
		there.left > 0
			? ` Machines that have left, whose count for that day a node still said: ${there.left}, counted above.`
			: "";
	return [
		...counted(
			"Refused by a machine's own node before a run began, by the machine that counted it and why:",
			new Map(
				there.by.map((one) => [`${one.machine}, ${one.says}`, one.count]),
			),
		),
		`Machines whose node counted that day: ${there.counted}. Machines that said no count for it: ${there.uncounted}, which is not counted, never none refused.${left}`,
		"",
	];
}

/** `reasons` as a list under `title`, most first, or that there were none. */
function counted(
	title: string,
	reasons: ReadonlyMap<string, number>,
): string[] {
	if (reasons.size === 0) return [`${title} none.`, ""];
	const most = [...reasons].sort(
		(a, b) => b[1] - a[1] || a[0].localeCompare(b[0]),
	);
	return [title, "", ...most.map(([why, count]) => `- ${count}: ${why}`), ""];
}

/** Where this account's node keeps its record of runs. */
function recordPath(): string {
	const state =
		process.env.XDG_STATE_HOME || join(homedir(), ".local", "state");
	return join(state, "mycelium", "runs.jsonl");
}

/**
 * Whether the journal, asked for the lines that match alone, ended
 * as it does where none matched: 1, having said nothing. A journal
 * it couldn't read ends 1 too, and says why.
 */
export function nothingMatched(failure: unknown): boolean {
	if (typeof failure !== "object" || failure === null) return false;
	const { status, stderr } = failure as { status?: unknown; stderr?: unknown };
	return status === 1 && String(stderr ?? "").trim() === "";
}

/**
 * The lines of the node's log from `since` up to `until` that say a
 * run was refused, where the journal gives them: a day of a busy
 * node's whole log is more than one answer holds.
 */
function nodesLog(since: number, until: number): string | undefined {
	const at = (ms: number) => `@${Math.floor(ms / 1000)}`;
	try {
		return execFileSync(
			"journalctl",
			[
				"--user",
				"--unit=mycelium",
				`--since=${at(since)}`,
				`--until=${at(until)}`,
				`--grep=${SAYS_REFUSED}`,
				"--case-sensitive=true",
				"--output=cat",
				"--no-pager",
			],
			{ encoding: "utf8", maxBuffer: 256 * 1024 * 1024, stdio: "pipe" },
		);
	} catch (failure) {
		return nothingMatched(failure) ? "" : undefined;
	}
}

/**
 * The lines of the record at `path` kept from `since` on, where one
 * is kept: the file a node set aside as it grew past its bound,
 * named for it with `.1` after, then the file itself.
 */
export function recordSince(
	path: string,
	since: number,
	piece: number = PIECE,
): Iterable<string> | undefined {
	const files = [`${path}.1`, path].filter((file) => existsSync(file));
	if (files.length === 0) return undefined;
	return (function* () {
		for (const file of files) yield* linesSince(file, since, piece);
	})();
}

/**
 * The realm this account's node settled its record for, as the node
 * keeps it beside the record, or undefined where it says none.
 */
export function nodesRealm(): string | undefined {
	try {
		const said = readFileSync(join(dirname(recordPath()), "realm"), "utf8");
		return said.trim() || undefined;
	} catch {
		// No node has settled a realm here, or its word can't be read.
		return undefined;
	}
}

/** A day's runs, read once for the measure and for its counts. */
export interface RunsOfDay {
	/** The measure's own section, each reason as its node wrote it. */
	readonly section: string;
	/** The count a run from another machine may read, or why there is none. */
	readonly counted: Counted | LeftOut;
	/** The machines this machine's node lists, none where it listed none. */
	readonly machines: ReadonlySet<string> | undefined;
}

/**
 * The runs of the UTC day that ended last before `now`, read from
 * this machine: the lines of its record of runs through `read`, its
 * node's log through `log`, its node's list of machines through
 * `listed`. A record that can't be read is said in the section, with
 * why, so the measure writes the rest of its day. The count is
 * offered only where `realm` says the record is the work realm's,
 * and never where the record wasn't read.
 */
export function runsOfDay(
	now: number,
	read: (since: number) => Iterable<string> | undefined = (since) =>
		recordSince(recordPath(), since),
	log: (since: number, until: number) => string | undefined = nodesLog,
	listed: () => string | undefined = machinesListed,
	realm: () => string | undefined = nodesRealm,
): RunsOfDay {
	const until = Math.floor(now / DAY_MS) * DAY_MS;
	const since = until - DAY_MS;
	const day = new Date(since).toISOString().slice(0, 10);
	const title = `## Runs Across Machines, ${day}\n\n`;
	const printed = listed();
	const machines = machineNames(printed);
	const unread = (said: string): RunsOfDay => ({
		section: `${title}${said}\n`,
		counted: {
			name: RUNS_COUNT,
			leftOut: "this machine's record of runs wasn't read",
		},
		machines,
	});
	let tally: Omit<RunsReport, "refused">;
	try {
		const lines = read(since);
		if (lines === undefined) {
			return unread(
				"This machine keeps no record of runs: no mycelium node has run one here.",
			);
		}
		tally = runsByPair(lines, since, until);
	} catch (failure) {
		const why = failure instanceof Error ? failure.message : String(failure);
		return unread(
			`This machine's record of runs couldn't be read, so no run of the day is counted: ${why}`,
		);
	}
	const said = log(since, until);
	const report: RunsReport = {
		...tally,
		refused: said === undefined ? undefined : refusedByReason(said),
		there: refusedThere(printed, day, named),
	};
	return {
		section: formatRuns(report, day),
		counted:
			realm() === "work"
				? runsCounted(report, day, machines)
				: {
						name: RUNS_COUNT,
						leftOut: "this machine's record of runs is not the work realm's",
					},
		machines,
	};
}

/** The measure's section alone, as {@link runsOfDay} reads it. */
export function runsSection(
	now: number,
	read?: (since: number) => Iterable<string> | undefined,
	log?: (since: number, until: number) => string | undefined,
	listed?: () => string | undefined,
): string {
	return runsOfDay(now, read, log, listed).section;
}

if (import.meta.main) {
	const index = process.argv.indexOf("--day");
	const day = index >= 0 ? process.argv[index + 1] : undefined;
	const now =
		day === undefined ? Date.now() : Date.parse(`${day}T00:00:00Z`) + DAY_MS;
	if (Number.isNaN(now)) {
		console.error("Usage: node scripts/runs-by-pair.ts [--day YYYY-MM-DD]");
		process.exit(2);
	}
	console.log(runsSection(now));
}
