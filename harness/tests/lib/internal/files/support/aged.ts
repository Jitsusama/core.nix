/**
 * What the tests of the caches of compiled code share: a file last
 * read and written so long ago, which is all a pass over a cache goes
 * by, and the rule that takes any name unused for a day and bounds
 * nothing else. Each test keeps its cache in a scratch folder of its
 * own (`tests/support/firings-scratch.ts`).
 */

import { lutimesSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import type { LeastUsedRule } from "../../../../../lib/internal/files/least-used.ts";

const HOUR = 60 * 60 * 1000;

/** A rule that takes any name unused for a day, and bounds nothing else. */
export const UNUSED_A_DAY: LeastUsedRule = {
	idleMs: 24 * HOUR,
	mostBytes: Number.MAX_SAFE_INTEGER,
	usedLatelyMs: HOUR,
	everyMs: HOUR,
	most: { entries: Number.MAX_SAFE_INTEGER, bytes: Number.MAX_SAFE_INTEGER },
	named: () => true,
};

/** Date `path` as read and written so long ago, itself and no link's end. */
export function dated(
	path: string,
	readAgo: number,
	writtenAgo = readAgo,
): void {
	const now = Date.now();
	lutimesSync(path, new Date(now - readAgo), new Date(now - writtenAgo));
}

/**
 * A file at `path`, in folders made for it, holding `holds` and last
 * read and written so long ago.
 */
export function agedFile(
	path: string,
	readAgo: number,
	writtenAgo = readAgo,
	holds = "compiled",
): string {
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, holds);
	dated(path, readAgo, writtenAgo);
	return path;
}
