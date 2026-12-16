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
 * What it can't see is said in the section itself: only this
 * machine's record is read, so a run asked on another machine of a
 * third is counted on neither row here, and a run refused at another
 * machine's socket before any link carried it is in no record yet.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   node scripts/runs-by-pair.ts [--day YYYY-MM-DD]
 */

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

const DAY_MS = 86_400_000;

/** How a pair's runs ended, by count. */
export interface PairRow {
	readonly from: string;
	readonly on: string;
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

/** A day's runs by pair, and why those that didn't run didn't. */
export interface RunsReport {
	readonly rows: readonly PairRow[];
	/** Each reason a run that began failed, with its count. */
	readonly failed: ReadonlyMap<string, number>;
	/** Each reason the node's log says it refused a run, with its count. */
	readonly refused: ReadonlyMap<string, number> | undefined;
	/** Lines of the record that were no run's line. */
	readonly unread: number;
}

/** A machine made by number: its name ends in a dash and eight digits or more. */
const MADE = /-\d{8,}$/;

/** A machine as a row names it. */
export function named(machine: string): string {
	return MADE.test(machine) ? "a made machine" : machine;
}

/**
 * A reason as it is counted: each machine made by number, each quoted
 * word and each number said as a placeholder, so one refusal met on
 * thirty machines is one line, cut where a line of the report ends.
 */
export function reason(why: string): string {
	const said = why
		.replace(/\s+/g, " ")
		.replace(/[\w.-]+-\d{8,}/g, "MADE")
		.replace(/"[^"]*"/g, '"…"')
		.replace(/\d+/g, "N")
		.trim();
	return said.length > 140 ? `${said.slice(0, 139)}…` : said;
}

/** Count the runs in `record` that began from `since` up to `until`. */
export function runsByPair(
	record: string,
	since: number,
	until: number,
): Omit<RunsReport, "refused"> {
	const rows = new Map<string, PairRow>();
	const began = new Map<string, PairRow>();
	const failed = new Map<string, number>();
	let unread = 0;
	for (const line of record.split("\n")) {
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
		const key = `${from}\n${on}`;
		const row = rows.get(key) ?? {
			from,
			on,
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
			a.on.localeCompare(b.on),
	);
	return { rows: sorted, failed, unread };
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

/** What a line of the node's log says of a run refused, before its reason. */
const REFUSED = /(?:a run is refused|run: refused a run [^:]*): (.*)$/;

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
			"| From | On | Began | Ended 0 | Asker let go | 126 | Other exit | Stopped | Failed | No end | Acts |",
			"|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
		);
		for (const row of report.rows) {
			lines.push(
				`| ${row.from} | ${row.on} | ${row.began} | ${row.ok} | ${row.letGo} | ${row.fenced} | ${row.exited} | ${row.stopped} | ${row.failed} | ${row.open} | ${row.acts} |`,
			);
		}
		lines.push("");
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
	if (report.unread > 0) {
		lines.push(`${report.unread} lines of the record were no run's line.`, "");
	}
	lines.push(
		"Known wrong: only this machine's record is read, so a run asked on another machine of a third is on no row; 126 is read as the far fence refusing the folder, which any command ending 126 looks like; a refusal at another machine's socket is in no record here; the log says a kind of refusal 60 times an hour at most.",
		"",
	);
	return lines.join("\n");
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

/** The node's log from `since` up to `until`, where the journal gives it. */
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
				"--output=cat",
				"--no-pager",
			],
			{ encoding: "utf8", maxBuffer: 256 * 1024 * 1024, stdio: "pipe" },
		);
	} catch {
		return undefined;
	}
}

/**
 * The section for the UTC day that ended last before `now`, read from
 * this machine: its record of runs through `read`, its node's log
 * through `log`.
 */
export function runsSection(
	now: number,
	read: () => string | undefined = () =>
		existsSync(recordPath()) ? readFileSync(recordPath(), "utf8") : undefined,
	log: (since: number, until: number) => string | undefined = nodesLog,
): string {
	const until = Math.floor(now / DAY_MS) * DAY_MS;
	const since = until - DAY_MS;
	const day = new Date(since).toISOString().slice(0, 10);
	const record = read();
	if (record === undefined) {
		return `## Runs Across Machines, ${day}\n\nThis machine keeps no record of runs: no mycelium node has run one here.\n`;
	}
	const said = log(since, until);
	return formatRuns(
		{
			...runsByPair(record, since, until),
			refused: said === undefined ? undefined : refusedByReason(said),
		},
		day,
	);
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
