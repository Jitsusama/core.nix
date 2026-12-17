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
	const folder = folderOf(dir, drawsOn);
	const own = nameFor(session);
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch {
		// No session on this budget has looked yet.
		return false;
	}
	return names.some((name) => {
		if (name === own) return false;
		try {
			return now - statSync(join(folder, name)).mtimeMs <= NEIGHBOUR_FRESH_MS;
		} catch {
			// Taken away as it was looked at: that session stopped looking.
			return false;
		}
	});
}

/** Remove the files of sessions that went without taking theirs away. */
export function sweepNeighbours(
	drawsOn: string | null,
	dir: string = neighboursDir(),
	now: number = Date.now(),
): void {
	const folder = folderOf(dir, drawsOn);
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch {
		// Nobody has said anything yet, so there is nothing to sweep.
		return;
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
