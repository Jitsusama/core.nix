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
 *
 * A marker goes for naming another boot's token, or, naming none, for
 * being written before this boot began
 * (`lib/internal/session/park-marker.ts`); the line names this boot by
 * both, as far as each reads, and beside each session the other boot's
 * token its marker named. A session with none beside it went by its
 * file's time. So a token that moved under live parks, as a Mac's might
 * at a wake nobody has read, shows as markers of one boot cleared by
 * another with no reboot between.
 */

import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { hosted } from "../../lib/core/session/index.ts";
import { currentBootToken } from "../../lib/internal/boot-token.ts";
import {
	type Booted,
	machineBooted,
} from "../../lib/internal/machine/booted.ts";
import {
	clearOutlivedAwake,
	clearOutlivedParks,
	parkFolder,
} from "../../lib/internal/session/park.ts";
import type { BootToken } from "../../lib/internal/session/park-marker.ts";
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
	/** This boot's token; the machine's own unless given. */
	readonly token?: BootToken;
}

/** The boot a clearing judged by, as far as the machine said it. */
export interface JudgedBoot {
	/** Its token, which judged each marker that named one. */
	readonly token?: string;
	/** When it began, which judged each marker that named none. */
	readonly at?: number;
}

/** A session whose marker a clearing took. */
export interface Cleared {
	readonly session: string;
	/** The other boot's token its marker named, where it named one. */
	readonly boot?: string;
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
 * by `boot`: only that each was made before this boot, the one thing
 * read, and what follows for its session. The boot is named by its
 * token and by when it began, as far as each was read, so a time later
 * than the machine's real boot, as a clock stepped forward gives,
 * shows in the line itself; that time judged only a marker naming no
 * token. It ends by naming each session, with the boot its marker named
 * where it named one, or where `keptIn` is given, the file that does.
 */
export function clearedSaid(
	sessions: readonly Cleared[],
	boot: JudgedBoot = {},
	keptIn?: string,
): string {
	const by = [
		...(boot.token === undefined ? [] : [named(boot.token)]),
		...(boot.at === undefined
			? []
			: [`begun ${new Date(boot.at).toISOString()}`]),
	];
	const began = by.length === 0 ? "" : ` (${by.join(", ")})`;
	const which =
		keptIn === undefined
			? `They are: ${sessions.map(clearedNamed).join(", ")}`
			: `They are named in ${keptIn}.`;
	return `park: cleared ${count(sessions.length, "park marker")} made before this boot${began}. Their sessions are parked no more; each resumes from its log, and its park keeps no tree from the sweep. ${which}`;
}

/** One cleared session as the line names it. */
function clearedNamed({ session, boot }: Cleared): string {
	return boot === undefined
		? named(session)
		: `${named(session)} (named boot ${named(boot)})`;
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
	const token = asks.token ?? currentBootToken;
	clearOutlivedAwake(folder, booted);
	const cleared: Cleared[] = [];
	clearOutlivedParks(folder, { token, booted }, (session, boot) =>
		cleared.push(boot === undefined ? { session } : { session, boot }),
	);
	if (cleared.length === 0) return;
	const boot = { token: token(), at: booted() };
	const line = clearedSaid(cleared, boot);
	const file = kept(folder, line);
	asks.screen?.(file === undefined ? line : clearedSaid(cleared, boot, file));
	// A screen draws over standard error; a host's is its log, and so is
	// that of a session with no screen.
	if (asks.screen === undefined || hosted() !== undefined) {
		process.stderr.write(`${line}\n`);
	}
}
