/**
 * How the starts this machine's sessions asked for went, for each
 * harness laid: how many were begun, how many came up, and what
 * became of the rest.
 *
 * A session on a worker machine takes a harness its node laid by
 * having the node start its pi again, and each step of the harness
 * starts every resting session again. This reads every session log
 * written to in the hours asked about, the entry each session wrote as
 * it asked and the mark the pi that came up wrote
 * (`lib/internal/reload/came-up.ts`), and changes nothing. Node runs
 * it as it stands, stripping the types:
 *
 *   node scripts/restarts-came-up.ts [--hours N] [--json] [folder]
 *
 * Without `--hours` it reads the last 24, and without a folder the
 * one this account's sessions keep their logs in. It prints a line for
 * each harness, then each start that went wrong by its session and
 * time; with `--json` it prints both as one line of JSON, for a
 * program. A harness no pi wrote a mark on is said as not read, and
 * as `read` false in the data: one from before the mark writes none. Exits 2 where it was asked
 * wrongly, and 0 otherwise: starts that failed are a count, not a
 * failure of this program.
 */

import { createReadStream, type Dirent, readdirSync, statSync } from "node:fs";
import { basename, join } from "node:path";
import { createInterface } from "node:readline";
import { sessionsDir } from "../extensions/spend-workflow/indexer.ts";
import {
	countByLaid,
	type LaidCount,
	type Restart,
	RestartsRead,
	sayCount,
} from "../lib/internal/reload/came-up.ts";

const HOUR_MS = 3_600_000;

/** The hours read where none are named. */
const HOURS = 24;

/** A start that went wrong, by the session whose log says it. */
export interface Wrong extends Restart {
	/** The session, by its id as its log is named for it. */
	readonly session: string;
}

/** What a machine's logs said of the starts asked since a time. */
export interface Counted {
	/** The time read from, as an ISO time. */
	readonly since: string;
	/** How many logs were read. */
	readonly logs: number;
	/**
	 * Each harness's count, with whether it is `read`: where no pi that
	 * came up on it wrote its mark, its other numbers say nothing.
	 */
	readonly laid: readonly (LaidCount & { readonly read: boolean })[];
	/** Each start on a harness that is read that didn't come up on it. */
	readonly wrong: readonly Wrong[];
}

/** Every session log under `folder` written to at or after `since`. */
function logsSince(folder: string, since: number): string[] {
	let entries: Dirent[];
	try {
		entries = readdirSync(folder, { withFileTypes: true });
	} catch {
		// A folder that isn't there holds no logs.
		return [];
	}
	const logs: string[] = [];
	for (const entry of entries) {
		const path = join(folder, entry.name);
		if (entry.isDirectory()) {
			logs.push(...logsSince(path, since));
		} else if (entry.name.endsWith(".jsonl")) {
			try {
				if (statSync(path).mtimeMs >= since) logs.push(path);
			} catch {
				// Gone between the listing and the look: nothing to read.
			}
		}
	}
	return logs;
}

/** The starts one log asked for. */
async function restartsIn(log: string, now: number): Promise<Restart[]> {
	const read = new RestartsRead();
	const lines = createInterface({
		input: createReadStream(log, { encoding: "utf8" }),
		crlfDelay: Number.POSITIVE_INFINITY,
	});
	for await (const line of lines) read.take(line);
	return read.done(now);
}

/** The session a log is named for: what follows the time in its name. */
function sessionOf(log: string): string {
	const name = basename(log, ".jsonl");
	return name.slice(name.indexOf("_") + 1);
}

/** Count the starts asked at or after `since` in the logs under `folder`. */
export async function countFolder(
	folder: string,
	since: number,
	now: number,
): Promise<Counted> {
	const logs = logsSince(folder, since);
	const all: Wrong[] = [];
	for (const log of logs) {
		const session = sessionOf(log);
		for (const restart of await restartsIn(log, now)) {
			if (Date.parse(restart.asked) >= since) all.push({ ...restart, session });
		}
	}
	const laid = countByLaid(all).map((one) => ({
		...one,
		read: one["came-up"] > 0,
	}));
	const read = new Set(laid.filter((one) => one.read).map((one) => one.laid));
	const wrong = all
		.filter((one) => read.has(one.laid))
		.filter((one) => one.became !== "came-up" && one.became !== "coming")
		.sort((a, b) => a.asked.localeCompare(b.asked));
	return {
		since: new Date(since).toISOString(),
		logs: logs.length,
		laid,
		wrong,
	};
}

/** What was counted, as lines a person reads. */
export function describeCounted(counted: Counted): string[] {
	if (counted.laid.length === 0) {
		return [
			`No session asked to be started again since ${counted.since}, in ${counted.logs} logs read.`,
		];
	}
	return [
		...counted.laid.map(sayCount),
		...counted.wrong.map(
			(one) =>
				`  ${one.laid} ${one.became}: session ${one.session}, asked ${one.asked}`,
		),
	];
}

/** Read what `argv` asks for, print it, and answer the exit code. */
export async function main(
	argv: readonly string[],
	say: (line: string) => void = (line) => console.log(line),
	now: number = Date.now(),
): Promise<number> {
	let hours = HOURS;
	let folder: string | undefined;
	let json = false;
	for (let at = 0; at < argv.length; at++) {
		const arg = argv[at] ?? "";
		if (arg === "--json") json = true;
		else if (arg === "--hours") hours = Number(argv[++at]);
		else if (arg.startsWith("--")) hours = Number.NaN;
		else folder = arg;
	}
	if (!(hours > 0)) {
		console.error(
			"restarts-came-up: say it as [--hours N] [--json] [folder], N a number above 0.",
		);
		return 2;
	}
	const counted = await countFolder(
		folder ?? sessionsDir(),
		now - hours * HOUR_MS,
		now,
	);
	if (json) say(JSON.stringify(counted));
	else for (const line of describeCounted(counted)) say(line);
	return 0;
}

// Node's own word for having been started on this file, as the scripts
// beside this one ask it.
if (import.meta.main) process.exitCode = await main(process.argv.slice(2));
