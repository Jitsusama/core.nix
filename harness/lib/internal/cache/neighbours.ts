/**
 * Which live sessions on this machine warm their parked neighbours'
 * caches, said in a folder so one about to park can tell whether
 * another will keep its entry warm once its own process is gone.
 *
 * A pi host warms the carries of the conversations it parks, but
 * nothing warmed a parked session no host runs, so the idle clock had
 * to leave such a session its process for as long as its own warming
 * ran (kept-warm.ts): up to twelve hours of memory held for a cache.
 * A live session can send a parked neighbour's warm as well as its
 * own, since both go out through pi's model runtime on the same key
 * (extensions/compaction-workflow/warm-neighbours.ts). Each that does
 * touches a file named for it here every look, under the budget it
 * draws on, and takes it away as it shuts down. The idle clock parks
 * a session that keeps its cache warm once another's file is fresh
 * (lib/internal/session/idle-wait.ts).
 *
 * Only a file under the same budget counts: a session on another key
 * reads another cache and can't warm this one's entry.
 *
 * A warm that wrote the whole prompt again found no entry to read,
 * and costs dollars where a good one costs cents. One such miss may be
 * a warm that ran late; three within an hour on one budget say the
 * sessions here don't read each other's cache, whatever the budget's
 * name says. Each miss is said here too, and while three stand no
 * session of that budget looks or counts as looking, so the idle
 * clock holds each awake to warm itself, as before any looked.
 */

import {
	mkdirSync,
	readdirSync,
	rmSync,
	statSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { stateDir } from "../paths.ts";
import { nameFor } from "./warming-carry.ts";

/** How often a session looks for a parked neighbour's warm to send. */
export const NEIGHBOUR_LOOK_MS = 45_000;

/**
 * How lately a session must have looked for its word to stand: two
 * looks and half a minute, so one look late under load unsays nothing.
 */
export const NEIGHBOUR_FRESH_MS = 120_000;

/** A file a session that went without unsaying it left is swept after this. */
const LEFT_BEHIND_MS = 60 * 60_000;

/** How long a miss counts toward standing a budget's sessions down. */
export const STAND_DOWN_MS = 60 * 60_000;

/** How many misses within that time stand them down. */
const MISSES_TO_STAND_DOWN = 3;

/** The folder name for sessions that draw on the machine's default. */
const DEFAULT_BUDGET = "_default";

/** Where the sessions that warm their neighbours say so. */
export function neighboursDir(): string {
	return join(stateDir("compaction-workflow"), "warming-neighbours");
}

/** A budget as a folder's or a claim's name; no budget's name opens `_`. */
export function budgetName(drawsOn: string | null): string {
	return drawsOn === null ? DEFAULT_BUDGET : nameFor(drawsOn);
}

const folderOf = (dir: string, drawsOn: string | null) =>
	join(dir, budgetName(drawsOn));

/** Where a budget's misses are said; no budget's folder opens `_missed-`. */
const missesOf = (dir: string, drawsOn: string | null) =>
	join(dir, `_missed-${budgetName(drawsOn)}`);

/** The names in `folder` written within `withinMs` of `now`. */
function fresh(folder: string, now: number, withinMs: number): string[] {
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch {
		// Nothing has been said there yet.
		return [];
	}
	return names.filter((name) => {
		try {
			return now - statSync(join(folder, name)).mtimeMs <= withinMs;
		} catch {
			// Taken away as it was looked at, so it says nothing now.
			return false;
		}
	});
}

/** Say a warm `session` sent for a neighbour found no entry to read. */
export function saysMissed(
	session: string,
	drawsOn: string | null,
	dir: string = neighboursDir(),
	now: number = Date.now(),
): void {
	const folder = missesOf(dir, drawsOn);
	mkdirSync(folder, { recursive: true });
	const file = join(folder, `${now}-${nameFor(session)}`);
	writeFileSync(file, "");
	const at = new Date(now);
	utimesSync(file, at, at);
}

/** Whether enough warms missed lately that no session of `drawsOn` looks. */
export function stoodDown(
	drawsOn: string | null,
	dir: string = neighboursDir(),
	now: number = Date.now(),
): boolean {
	const misses = fresh(missesOf(dir, drawsOn), now, STAND_DOWN_MS);
	return misses.length >= MISSES_TO_STAND_DOWN;
}

/** Say `session`, drawing on `drawsOn`, looks for parked neighbours to warm. */
export function saysNeighbour(
	session: string,
	drawsOn: string | null,
	dir: string = neighboursDir(),
	now: number = Date.now(),
): void {
	const folder = folderOf(dir, drawsOn);
	const file = join(folder, nameFor(session));
	const at = new Date(now);
	try {
		utimesSync(file, at, at);
	} catch {
		// Not there yet, or its folder isn't: this is its first look.
		mkdirSync(folder, { recursive: true });
		writeFileSync(file, "");
		utimesSync(file, at, at);
	}
}

/** Take back `session`'s word as it stops looking. */
export function unsaysNeighbour(
	session: string,
	drawsOn: string | null,
	dir: string = neighboursDir(),
): void {
	rmSync(join(folderOf(dir, drawsOn), nameFor(session)), { force: true });
}

/**
 * Whether a session other than `session`, drawing on `drawsOn`, has
 * looked for parked neighbours lately. A folder that isn't there or
 * can't be listed says none has.
 */
export function neighbourLooks(
	session: string,
	drawsOn: string | null,
	dir: string = neighboursDir(),
	now: number = Date.now(),
): boolean {
	if (stoodDown(drawsOn, dir, now)) return false;
	const own = nameFor(session);
	return fresh(folderOf(dir, drawsOn), now, NEIGHBOUR_FRESH_MS).some(
		(name) => name !== own,
	);
}

/** Remove the files of sessions that went without taking theirs away. */
export function sweepNeighbours(
	drawsOn: string | null,
	dir: string = neighboursDir(),
	now: number = Date.now(),
): void {
	for (const folder of [folderOf(dir, drawsOn), missesOf(dir, drawsOn)]) {
		let names: string[];
		try {
			names = readdirSync(folder);
		} catch {
			// Nobody has said anything there yet, so there is nothing to sweep.
			continue;
		}
		for (const name of names) {
			const file = join(folder, name);
			try {
				if (now - statSync(file).mtimeMs > LEFT_BEHIND_MS)
					rmSync(file, { force: true });
			} catch {
				// Its session took it away first, which is the same end.
			}
		}
	}
}
