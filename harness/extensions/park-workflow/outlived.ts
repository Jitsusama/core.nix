/**
 * Clearing what outlived the boot or the process that wrote it, and
 * saying which park markers went. A marker's going is not undone, and
 * it goes once: the first session to start after a boot takes every
 * marker of the boots before, and no later start has one left to
 * name. So each clearing's line, naming the boot it judged by and
 * every session whose marker went, is kept in a file beside the
 * markers, whichever session cleared them, and is said where that
 * session's words are read. On a Mac, which said no boot time until
 * 16 December 2026, the first clearing took every marker its earlier
 * boots had left.
 */

import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { hosted } from "../../lib/core/session/index.ts";
import {
	type Booted,
	machineBooted,
} from "../../lib/internal/machine/booted.ts";
import {
	clearOutlivedAwake,
	clearOutlivedParks,
	parkFolder,
} from "../../lib/internal/session/park.ts";
import { count } from "../../lib/ui/count.ts";

/** What a clearing is told beside its folder. */
export interface OutlivedAsks {
	/**
	 * Says a line on the starting session's screen, where it has one: a
	 * screen draws over standard error, so a line written there is lost.
	 */
	readonly screen?: (line: string) => void;
	/** When the machine booted; the machine's own answer unless given. */
	readonly booted?: Booted;
}

/** The file in the park `folder` that keeps each clearing's line. */
export function clearedLog(folder: string = parkFolder()): string {
	return join(folder, "cleared.log");
}

/**
 * A session as a log line may name it. A marker's name is a file's,
 * which whoever writes the folder chooses, so what is no part of a
 * session's id is not said raw into a log or a terminal.
 */
function named(session: string): string {
	return session.replace(/[^\w.-]/g, "?");
}

/**
 * What a clearing says of the `sessions` whose markers it took, judged
 * by a boot at `bootedAt`: only that each was written before that
 * time, the one thing read, and what follows for its session. The boot
 * is named so a time later than the machine's real boot, as a clock
 * stepped forward gives, shows in the line itself. It ends by naming
 * each session, or where `keptIn` is given, the file that does.
 */
export function clearedSaid(
	sessions: readonly string[],
	bootedAt?: number,
	keptIn?: string,
): string {
	const began =
		bootedAt === undefined ? "" : ` (${new Date(bootedAt).toISOString()})`;
	const which =
		keptIn === undefined
			? `They are: ${sessions.map(named).join(", ")}`
			: `They are named in ${keptIn}.`;
	return `park: cleared ${count(sessions.length, "park marker")} written before this boot began${began}. Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. ${which}`;
}

/** Keeps `line` in the folder's file, answering the file, or nothing. */
function kept(folder: string | undefined, line: string): string | undefined {
	const file = clearedLog(folder);
	try {
		appendFileSync(file, `${new Date().toISOString()} ${line}\n`);
		return file;
	} catch {
		// A folder that can't be written keeps nothing: the line is then
		// said whole wherever it is said.
		return undefined;
	}
}

/**
 * Clear the awake notes and park markers that outlived what wrote them,
 * keeping and saying which sessions' markers went. The notes go first:
 * their sweep never throws, so a marker sweep that fails still leaves
 * them true. The line naming each session goes to standard error where
 * that is a log; a screen is told the same with the file's name in the
 * sessions' place, or with the sessions where no file kept them.
 */
export function sweepOutlived(
	folder: string | undefined,
	asks: OutlivedAsks = {},
): void {
	const booted = asks.booted ?? machineBooted;
	clearOutlivedAwake(folder, booted);
	const cleared = clearOutlivedParks(folder, booted);
	if (cleared.length === 0) return;
	const at = booted();
	const line = clearedSaid(cleared, at);
	const file = kept(folder, line);
	asks.screen?.(file === undefined ? line : clearedSaid(cleared, at, file));
	// A screen draws over standard error; a host's is its log, and so is
	// that of a session with no screen.
	if (asks.screen === undefined || hosted() !== undefined) {
		process.stderr.write(`${line}\n`);
	}
}
