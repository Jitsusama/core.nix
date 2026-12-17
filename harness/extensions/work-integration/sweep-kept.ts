/**
 * What a sweep says of the trees it kept: the commonest reasons and the
 * trees a lock kept, in its line of the log, and beside that line one
 * file naming every one of them.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { HeldTree } from "../../lib/core/work/broker.ts";
import type {
	RuleKept,
	SweepSaid,
} from "../../lib/core/work/folders-listed.ts";
import { resolvedPath } from "../../lib/core/work/in-use.ts";
import type { SweepOutcome } from "../../lib/core/work/sweep.ts";
import {
	ENDED_KEPT,
	IDLE_KEPT,
	verdictDates,
	verdictsIn,
} from "../../lib/core/work/sweep-idle-kept.ts";
import { PROVIDED_KEPT } from "../../lib/core/work/sweep-idle-provided.ts";
import { OTHERS_KEPT } from "../../lib/core/work/sweep-slow-keeps.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";

/** How many of the commonest reasons for keeping a tree a log line names. */
const KEPT_REASONS_NAMED = 8;

/** How many trees a log line names that a lock kept, each with its lock. */
const HELD_NAMED = 10;

/**
 * A tree's record lock held past the wait, in file-lock's words, the
 * lock's path before them, which may hold spaces.
 */
const LOCK_HELD = /^.+ has been held for over (\d+)s by .*$/s;

/**
 * A tree's record lock that changed hands too often to let the sweep in,
 * in file-lock's words, the lock's path before them.
 */
const LOCK_BUSY = /^.+ changed hands \d+ times in the (\d+)s since .*$/s;

/** The file beside the sweep's log that names every tree a run kept. */
const KEPT_FILE = "sweep-kept.json";

/**
 * The sweep's memories of trees it kept, each a file beside its lock,
 * with the rule that writes it as a listing names it.
 */
const RULES = [
	[IDLE_KEPT, "the idle rule"],
	[PROVIDED_KEPT, "its provider's idle rule"],
	[OTHERS_KEPT, "its provider's ended rule"],
	[ENDED_KEPT, "the ended rule"],
] as const;

/** Those memories' files. */
const MEMORIES = RULES.map(([name]) => name);

/** A time as the file says it, or none where no clock wrote it. */
function dated(ms: number | undefined): string | undefined {
	const at = new Date(ms ?? Number.NaN);
	return Number.isNaN(at.getTime()) ? undefined : at.toISOString();
}

/**
 * Write, beside the sweep's log in `dir`, the one file naming every
 * tree in the kept count of `run`, dated and ended as it says: its
 * folder, why in the run's own words, each memory of the sweep's that
 * holds a reading of it and when that was made, the sessions its
 * records name, as `recorded` recalls them, and the quests that list
 * it, which are in `claimedBy` only while live. So whoever rules a
 * backlog tree by tree has more than the log line's counts.
 *
 * Only what the run already holds: no git is asked and no tree is
 * walked, so whether a tree has unsaved work is said by its why
 * alone. A reading may have lapsed since it was made, and a tree with
 * no quests may be one whose quests were left unread: `read` counts
 * the records and the claimed folders the run had, none where the
 * quests' answer was in doubt. Replaced whole by each run; a file
 * that can't be written costs only the file, and is answered in words
 * for the run's journal.
 */
export function writeKept(
	dir: string,
	run: { readonly at: number; readonly end: string },
	kept: SweepOutcome["kept"],
	recorded: () => readonly HeldTree[],
	claimedBy: ReadonlyMap<string, readonly string[]> = new Map(),
): string | undefined {
	try {
		const memories = MEMORIES.map((name) => ({
			in: name.replace(/\.json$/, ""),
			dates: verdictDates(join(dir, name)),
		}));
		// By each folder as the disk resolves it, as the sweep weighs
		// them: two records at one folder each name their sessions.
		const records = recorded();
		const sessions = new Map<string, string[]>();
		for (const tree of records) {
			const known = resolvedPath(tree.path);
			const named = [...(sessions.get(known) ?? []), ...(tree.sessions ?? [])];
			sessions.set(known, [...new Set(named)].sort());
		}
		const quests = new Map<string, string[]>();
		for (const [path, ids] of claimedBy) {
			const known = resolvedPath(path);
			quests.set(known, [...(quests.get(known) ?? []), ...ids]);
		}
		const rows = kept.map(({ path, why }) => {
			const known = resolvedPath(path);
			// Most memories key a tree as the disk resolves it, one as named.
			const remembered = memories.flatMap((memory) => {
				const at = dated(memory.dates.get(known) ?? memory.dates.get(path));
				return at === undefined ? [] : [{ in: memory.in, at }];
			});
			const held = sessions.get(known) ?? [];
			const live = quests.get(known) ?? [];
			return {
				path,
				why,
				...(remembered.length === 0 ? {} : { remembered }),
				...(held.length === 0 ? {} : { sessions: held }),
				...(live.length === 0 ? {} : { liveQuests: live }),
			};
		});
		writeWhole(
			join(dir, KEPT_FILE),
			JSON.stringify({
				at: new Date(run.at).toISOString(),
				end: run.end,
				read: { records: records.length, claims: claimedBy.size },
				kept: rows,
			}),
		);
		return undefined;
	} catch (error) {
		// A full disk or records that won't read: the log line still counts
		// what was kept, and the last file stands under its own date.
		const why = error instanceof Error ? error.message : String(error);
		return `its file of the trees it kept was not written: ${why}`;
	}
}

/**
 * What the file {@link writeKept} left beside the sweep's log in `dir`
 * says: when its run began, how it ended, and each tree it kept with
 * why; or, in words, why none of that can be read.
 */
export function readKept(dir: string): SweepSaid | string {
	try {
		const read: unknown = JSON.parse(
			readFileSync(join(dir, KEPT_FILE), "utf8"),
		);
		const { at, end, kept } = (read ?? {}) as Record<string, unknown>;
		if (
			typeof at !== "string" ||
			typeof end !== "string" ||
			!Array.isArray(kept)
		) {
			return "it isn't a sweep's file of the trees it kept";
		}
		const rows = kept.flatMap((row: unknown) => {
			const { path, why } = (row ?? {}) as Record<string, unknown>;
			return typeof path === "string" && typeof why === "string"
				? [{ path, why }]
				: [];
		});
		return { at, end, kept: rows };
	} catch (error) {
		// No sweep has run here yet, or its file is torn.
		return error instanceof Error ? error.message : String(error);
	}
}

/**
 * Every tree the sweep's memories beside its lock in `dir` hold as
 * judged and kept: its folder, the rule whose memory holds it, when
 * that rule judged it and why where the memory keeps one. A memory
 * that can't be read holds none, as the sweep reads it. Nothing says
 * here whether a verdict still stands: that takes git in the tree.
 */
export function readRemembered(dir: string): RuleKept[] {
	return RULES.flatMap(([name, by]) =>
		[...verdictsIn(join(dir, name))].map(([path, { at, why }]) => ({
			path,
			by,
			at,
			...(why === undefined ? {} : { why }),
		})),
	);
}

/** The first trees a lock kept, with its words, or nothing when none. */
export function held(kept: SweepOutcome["kept"]): {
	held?: { path: string; why: string }[];
} {
	const locked = kept
		.filter((one) => LOCK_HELD.test(one.why) || LOCK_BUSY.test(one.why))
		.slice(0, HELD_NAMED)
		.map(({ path, why }) => ({ path, why }));
	return locked.length === 0 ? {} : { held: locked };
}

/**
 * The commonest reasons trees were kept, with how many each, so a log
 * line says what stands between the disk and its trees without naming
 * five hundred of them.
 */
export function commonest(whys: readonly string[]): Record<string, number> {
	const counts = new Map<string, number>();
	for (const said of whys) {
		// Reasons that name their tree's branch, lock or folder, each counted
		// as one reason: told apart by a path or a pid, a tree kept for its
		// record's lock would never be among the commonest, and went unseen.
		const why = said
			.replace(
				/^(nothing holds it, but )\S+( is not contained in trunk)/,
				"$1its branch$2",
			)
			.replace(
				LOCK_HELD,
				"its record's lock was held for over $1s by a process still running",
			)
			.replace(
				LOCK_BUSY,
				"its record's lock changed hands for $1s without the sweep getting a turn",
			)
			// The World provider's words for a tree whose src git can't read.
			.replace(/^git can't read .+$/s, "git can't read its folder");
		counts.set(why, (counts.get(why) ?? 0) + 1);
	}
	return Object.fromEntries(
		[...counts].sort(([, a], [, b]) => b - a).slice(0, KEPT_REASONS_NAMED),
	);
}
