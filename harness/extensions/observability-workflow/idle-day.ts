/**
 * A worker machine counts its own finished day of idle cells.
 *
 * The count of what idle cells cost is a section of the daily
 * measure, which a timer runs on a machine a person sits at. A worker
 * machine has no such timer, and is made by the hour, so nothing
 * counted its day: on 16 December 180 of the realm's idle sessions
 * were on 11 worker machines, and what waking them cost was read on
 * the one somebody ran the count on by hand.
 *
 * A cell kept to run the count on each machine is one more cell to
 * keep. So the sessions already there do it: a session that ends a
 * run where a closed UTC day of the last seven isn't counted starts
 * the count for the newest such day, apart from itself, and the count
 * writes the day's sums to one file (`idle-day/<day>.json` in this
 * package's state), from where a machine's day is taken home. Seven,
 * since that is how far back home asks a machine for its days: a
 * machine quiet for a day, or stopped and started again, still says
 * the days it slept through.
 *
 * A day being counted is claimed by a marker beside its file, so two
 * sessions ending together start one count. A marker half an hour old
 * was left by a count that died, and is taken over by one session
 * alone; after three starts a day is given up, since a count that
 * fails three times fails the same way a fourth. What a count prints
 * is kept beside the day (`<day>.log`), so one that failed says why.
 *
 * A session keeps the harness it began on, and one with a command
 * always out never begins again. So the day is counted by whichever
 * harness the first session to end a run after midnight runs, and an
 * older one writes none of the counts a newer close offers: on 17
 * December 2026 three machines with 123 live sessions between them
 * held no file of the day's asks, and nothing counted the day again.
 * So a count says beside its sums which sections its close offered
 * (`<day>.offered`), written or left out, and the day before today
 * is counted again by a session whose harness offers one the sign
 * doesn't name. Only that day: an older one keeps what it has.
 *
 * At home nothing here runs: the timer counts there.
 */

import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import {
	closeSync,
	mkdirSync,
	openSync,
	readFileSync,
	renameSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { stateDir } from "../../lib/internal/paths.ts";
import { CALL_VARIABLE } from "../../lib/internal/shell/reap.ts";
import { workerSocket } from "../../lib/mesh/worker-socket.ts";

const DAY_MS = 86_400_000;

/**
 * How long after a UTC day closes before it is counted: a run that
 * spans midnight has by then written its last call of the day.
 */
export const DAY_SETTLES_MS = 10 * 60_000;

/**
 * How old a marker of a count under way is before another session
 * takes it over: the count of a machine's day takes seconds, so one
 * this old belongs to a count that died.
 */
export const COUNTING_STALE_MS = 30 * 60_000;

/** How many closed days back a machine counts, as home asks for them. */
export const DAYS_BACK = 7;

/** How often a day's count is started before the day is given up. */
export const COUNT_STARTS_MOST = 3;

/** Where a machine keeps the sums of its `day`, a UTC date. */
export function idleDayPath(
	day: string,
	folder: string = stateDir("idle-day"),
): string {
	return join(folder, `${day}.json`);
}

/** Whether something stands at `path`, and when it was last written. */
function writtenAt(path: string): number | undefined {
	try {
		return statSync(path).mtimeMs;
	} catch {
		// Nothing stands there, or it can't be read: either way no file
		// of a day is had from it.
		return undefined;
	}
}

/** The marker that says the sums at `path` are being counted. */
export function countingMarker(path: string): string {
	return `${path}.counting`;
}

/** Where what the count of the sums at `path` printed is kept. */
export function countLog(path: string): string {
	return path.replace(/\.json$/, ".log");
}

/**
 * The sections a close offers where a run asked from another machine
 * reads them, each written or left out by `idle-cells.ts --sums`;
 * tests/scripts/idle-cells-day.test.ts holds the two equal.
 */
export const CLOSE_OFFERS: readonly string[] = [
	"waits-on-one",
	"asks-reached",
	"asks-of-cells",
	"strains-sensed",
];

/** The sign beside the sums at `path` of the sections their count offered. */
export function offeredSign(path: string): string {
	return path.replace(/\.json$/, ".offered");
}

/**
 * Say beside the sums at `path` which sections their count's close
 * offered: those `said` names as written or as left out, a line each.
 */
export function sayOffered(path: string, said: string): void {
	const offered = [...said.matchAll(/^- ([a-z-]+): (?:written|left out)/gm)];
	writeFileSync(
		offeredSign(path),
		offered.map(([, section]) => `${section}\n`).join(""),
	);
}

/** Whether the count of the sums at `path` offered every section a close offers. */
function offeredAll(path: string): boolean {
	try {
		const said = new Set(readFileSync(offeredSign(path), "utf8").split("\n"));
		return CLOSE_OFFERS.every((section) => said.has(section));
	} catch {
		// No sign: an older harness counted it, or its count died first.
		return false;
	}
}

/** How often the count a marker claims was started; none where it can't be read. */
function startsSaid(marker: string): number {
	try {
		const starts = Number(readFileSync(marker, "utf8").trim());
		return Number.isInteger(starts) && starts > 0 ? starts : 0;
	} catch {
		// No marker, or one that can't be read: no start is known of.
		return 0;
	}
}

/**
 * The newest closed UTC day of the last {@link DAYS_BACK} before
 * `now` that `folder` holds no sums of and that isn't given up, or
 * nothing where each is counted. The day before `now` is left until
 * it has settled, and is not counted while its sums stand with no
 * sign that their close offered what a close offers.
 */
export function dayToCount(now: number, folder: string): string | undefined {
	const today = Math.floor(now / DAY_MS) * DAY_MS;
	const settled = now - today >= DAY_SETTLES_MS;
	for (let back = settled ? 1 : 2; back <= DAYS_BACK; back += 1) {
		const day = new Date(today - back * DAY_MS).toISOString().slice(0, 10);
		const path = idleDayPath(day, folder);
		const counted =
			writtenAt(path) !== undefined && (back > 1 || offeredAll(path));
		if (counted) continue;
		if (startsSaid(countingMarker(path)) >= COUNT_STARTS_MOST) continue;
		return day;
	}
	return undefined;
}

/**
 * Claim the count of the sums at `path`: true where this call made
 * the marker, or took over one a dead count left; false where a
 * count is under way, another session took the marker over first or
 * it can't be made. The marker says how often the count was started
 * and is dated `now`, the clock the claim was asked by.
 */
export function claimCount(path: string, now: number): boolean {
	const marker = countingMarker(path);
	const left = writtenAt(marker);
	const starts = startsSaid(marker);
	try {
		if (left !== undefined) {
			if (now - left < COUNTING_STALE_MS) return false;
			// A rename takes it for one session alone: a second that saw it
			// stale finds nothing to rename, and claims nothing.
			const taken = `${marker}.${randomUUID()}`;
			renameSync(marker, taken);
			rmSync(taken, { force: true });
		}
		mkdirSync(dirname(path), { recursive: true });
		writeFileSync(marker, `${starts + 1}\n`, { flag: "wx" });
		utimesSync(marker, now / 1000, now / 1000);
		return true;
	} catch {
		// Another session made or took it first, or the folder can't be
		// written: this one counts nothing, and the next run's end asks.
		return false;
	}
}

/** The script that counts a day, as this package ships it. */
const SCRIPT = fileURLToPath(
	new URL("../../scripts/idle-cells.ts", import.meta.url),
);

/**
 * Start the count of `day` apart from this session, and leave it:
 * `script` run by this very node, what it prints kept in `log`.
 */
export function startCount(
	day: string,
	log: string = countLog(idleDayPath(day)),
	script: string = SCRIPT,
): void {
	const out = openSync(log, "a");
	try {
		const count = spawn(
			process.execPath,
			[
				"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
				script,
				"--day",
				day,
				"--sums",
			],
			{ detached: true, stdio: ["ignore", out, out] },
		);
		// A count that can't start leaves its marker, which goes stale.
		count.on("error", () => undefined);
		count.unref();
	} finally {
		closeSync(out);
	}
}

/** What the count's start is made of, so a case can stand in for each. */
export interface CountsItsDay {
	readonly env?: NodeJS.ProcessEnv;
	readonly now?: () => number;
	readonly folder?: string;
	readonly start?: (day: string, log: string) => void;
}

/**
 * Have this session, on a worker machine, start the count of a closed
 * day nothing has counted as a run of its own ends, one day each.
 * Never a pi that a session's command started: it is told the worker
 * socket too, and ends with its command, and its count with it,
 * leaving a claim nothing counts under for half an hour.
 */
export function countsItsDay(pi: ExtensionAPI, made: CountsItsDay = {}): void {
	const env = made.env ?? process.env;
	if (workerSocket(env) === undefined || env[CALL_VARIABLE]) return;
	const now = made.now ?? Date.now;
	const folder = made.folder ?? stateDir("idle-day");
	const start = made.start ?? startCount;
	pi.on("agent_end", () => {
		try {
			const day = dayToCount(now(), folder);
			if (day === undefined) return;
			const path = idleDayPath(day, folder);
			if (claimCount(path, now())) start(day, countLog(path));
		} catch {
			// A count is never worth a run's end: the next one asks again.
		}
	});
}
