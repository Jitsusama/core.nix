/**
 * Clearing what outlived the boot or the process that wrote it, and
 * saying which park markers went. A marker's going is not undone, so
 * the host's log names each session whose marker a boot ended: the
 * session itself resumes from its log, and the line is how anyone
 * learns it was parked. On a Mac, which said no boot time until 16
 * December 2026, the first clearing took every marker its earlier
 * boots had left.
 */

import {
	clearOutlivedAwake,
	clearOutlivedParks,
} from "../../lib/internal/session/park.ts";
import { count } from "../../lib/ui/count.ts";

/** A host's log: standard error, which a screen draws over. */
function toStandardError(line: string): void {
	process.stderr.write(`${line}\n`);
}

/** What the log says of the markers a clearing took, by session. */
export function clearedSaid(sessions: readonly string[]): string {
	return `park: cleared ${count(sessions.length, "park marker")} written before this boot, whose holders went with it; each session resumes from its log: ${sessions.join(", ")}`;
}

/**
 * Clear the awake notes and park markers that outlived what wrote them,
 * saying through `say` which sessions' markers went. The notes go
 * first: their sweep never throws, so a marker sweep that fails still
 * leaves them true.
 */
export function sweepOutlived(
	folder: string | undefined,
	say: (line: string) => void = toStandardError,
): void {
	clearOutlivedAwake(folder);
	const cleared = clearOutlivedParks(folder);
	if (cleared.length > 0) say(clearedSaid(cleared));
}
