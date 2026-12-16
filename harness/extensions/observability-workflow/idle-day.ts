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
 * keep. So the sessions already there do it: the first to end a run
 * after a UTC day has closed, on a machine where that day isn't
 * counted, starts the count for it once, apart from itself, and the
 * count writes the day's sums to one file (`idle-day/<day>.json` in
 * this package's state), from where a machine's day is taken home. A
 * file being counted is claimed by a marker beside it, so two
 * sessions ending together start one count; a marker left by a count
 * that died is taken over once it is half an hour old.
 *
 * A machine where no session ends a run after a day closed counts
 * that day when one next does, and at home nothing here runs: the
 * timer counts there.
 */

import { spawn } from "node:child_process";
import { closeSync, mkdirSync, openSync, rmSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { stateDir } from "../../lib/internal/paths.ts";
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

/**
 * The UTC day before `now`, where it has settled and `folder` holds
 * no sums of it; nothing where it is counted or too fresh to be.
 */
export function dayToCount(now: number, folder: string): string | undefined {
	const today = Math.floor(now / DAY_MS) * DAY_MS;
	if (now - today < DAY_SETTLES_MS) return undefined;
	const day = new Date(today - DAY_MS).toISOString().slice(0, 10);
	return writtenAt(idleDayPath(day, folder)) === undefined ? day : undefined;
}

/** The marker that says the sums at `path` are being counted. */
export function countingMarker(path: string): string {
	return `${path}.counting`;
}

/**
 * Claim the count of the sums at `path`: true where this call made
 * the marker, or took over one a dead count left; false where a
 * count is under way or the marker can't be made.
 */
export function claimCount(path: string, now: number): boolean {
	const marker = countingMarker(path);
	const left = writtenAt(marker);
	if (left !== undefined) {
		if (now - left < COUNTING_STALE_MS) return false;
		rmSync(marker, { force: true });
	}
	try {
		mkdirSync(dirname(path), { recursive: true });
		closeSync(openSync(marker, "wx"));
		return true;
	} catch {
		// Another session made it first, or the folder can't be written:
		// this one counts nothing, and the next run's end asks again.
		return false;
	}
}

/** The script that counts a day, as this package ships it. */
const SCRIPT = fileURLToPath(
	new URL("../../scripts/idle-cells.ts", import.meta.url),
);

/** Start the count of `day` apart from this session, and leave it. */
function startCount(day: string): void {
	const count = spawn(
		process.execPath,
		[
			"--disable-warning=MODULE_TYPELESS_PACKAGE_JSON",
			SCRIPT,
			"--day",
			day,
			"--sums",
		],
		{ detached: true, stdio: "ignore" },
	);
	// A count that can't start leaves its marker, which goes stale.
	count.on("error", () => undefined);
	count.unref();
}

/** What the count's start is made of, so a case can stand in for each. */
export interface CountsItsDay {
	readonly env?: NodeJS.ProcessEnv;
	readonly now?: () => number;
	readonly folder?: string;
	readonly start?: (day: string) => void;
}

/**
 * Have this session, on a worker machine, start the count of the day
 * before as a run of its own ends, where nothing has counted it.
 */
export function countsItsDay(pi: ExtensionAPI, made: CountsItsDay = {}): void {
	const env = made.env ?? process.env;
	if (workerSocket(env) === undefined) return;
	const now = made.now ?? Date.now;
	const folder = made.folder ?? stateDir("idle-day");
	const start = made.start ?? startCount;
	pi.on("agent_end", () => {
		try {
			const day = dayToCount(now(), folder);
			if (day === undefined) return;
			if (claimCount(idleDayPath(day, folder), now())) start(day);
		} catch {
			// A count is never worth a run's end: the next one asks again.
		}
	});
}
