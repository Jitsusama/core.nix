/**
 * A session woken where the sweep took its tree is told so, and each
 * sweep tends the folders it made again for such sessions.
 *
 * A park past its days keeps its tree no more (`use-signs.ts`), and the
 * sweep that takes the tree makes the park's folder again, holding one
 * file (`lib/core/work/tree-taken.ts`). Here that is joined to a run:
 * the folders are made as the run ends, counted in its line and taken
 * away once nothing waits on them; and a session that starts in one is
 * told the file's words before its first turn. Told at every session's
 * start rather than by the park's own watch, since the file is the
 * sweep's, and a session a room's node or a host woke starts where no
 * watch for parks runs.
 *
 * The words are said as read from the file, and held to the lines a
 * sweep writes, since a file by that name could be anyone's. They are
 * not held to the sweep's rows, which a session in a fence of its own
 * may not read.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { resolvedPath, type UseSigns } from "../../lib/core/work/in-use.ts";
import type { SweptTree } from "../../lib/core/work/sweep.ts";
import {
	type AgedPark,
	type LeftAsks,
	leaveFolders,
	leftTrees,
	takeAwayLeft,
} from "../../lib/core/work/tree-taken.ts";
import {
	readTakenNote,
	strikeReader,
	TREE_TAKEN,
} from "../../lib/core/work/tree-taken-file.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { parkedSessions, readParked } from "../../lib/internal/session/park.ts";
import { cutTreeDir } from "../../lib/internal/work-records.ts";

/** The kind the telling is kept under in a session's log. */
export const TREE_TAKEN_TOLD = "work-tree-taken";

/** How many of the folders a run made again its line names. */
const MADE_NAMED = 5;

/** The file of rows, beside the sweep's log, of the folders made again. */
export function treeTakenRows(): string {
	return join(stateDir("work"), "tree-taken.json");
}

/**
 * Whether a session may still be woken where it parked: its marker
 * stands, so its park has neither ended nor been cleared by a boot,
 * and so does the log it starts again from.
 */
function parkWaits(session: string): boolean {
	const park = readParked(session);
	return park !== undefined && existsSync(park.sessionFile);
}

/**
 * Whether a session parked still, of any age, stands in `tree`, by the
 * markers of this boot: one told there and parked again keeps the
 * folder, as its next wake starts in it. The markers are listed once,
 * when first asked.
 */
function parkedInReader(): (tree: string) => boolean {
	let folders: string[] | undefined;
	return (tree) => {
		folders ??= parkedSessions().flatMap((session) => {
			const park = readParked(session);
			return park !== undefined && existsSync(park.sessionFile)
				? [resolvedPath(park.cwd)]
				: [];
		});
		const top = resolvedPath(tree);
		return folders.some((one) => one === top || one.startsWith(`${top}/`));
	};
}

/** What {@link tendLeftFolders} goes by, each its machine's own unless given. */
export interface Tending {
	rows?: string;
	waits?: LeftAsks["waits"];
	parkedIn?: LeftAsks["parkedIn"];
	/** The folders the work tool's own trees are cut in. */
	within?: readonly string[];
}

/**
 * Make again the folder of each of the `aged` parks whose own is gone,
 * where a tree of `taken` held it or it lay among the work tool's own
 * trees, take away those nothing waits on, and answer what the run's
 * line says of them: the folders made, first few named, those that
 * couldn't be made, how many stand and the trees whose place went.
 * Nothing where no folder was wanted and none stands. Who stands in
 * one is read afresh through `busyAmong`, only once no park waits in
 * it, and a machine that can't say keeps every one. It never throws:
 * a run has taken what it took, and says what failed here.
 */
export async function tendLeftFolders(
	taken: readonly SweptTree[],
	aged: readonly AgedPark[],
	busyAmong: UseSigns["busyAmong"],
	how: Tending = {},
): Promise<Record<string, unknown>> {
	const rows = how.rows ?? treeTakenRows();
	try {
		const left =
			aged.length === 0
				? { made: [], unmade: [] }
				: leaveFolders(taken, aged, {
						now: Date.now(),
						rows,
						within: how.within ?? [cutTreeDir()],
						log: join(stateDir("work"), "sweep.log"),
					});
		if (left.unmade.length === 0 && leftTrees(rows).length === 0) return {};
		const tended = await takeAwayLeft(rows, {
			waits: how.waits ?? parkWaits,
			parkedIn: how.parkedIn ?? parkedInReader(),
			stoodIn: async (trees) => {
				const busy = await busyAmong?.(trees.map(resolvedPath));
				return busy === undefined
					? undefined
					: new Set(trees.filter((tree) => busy.has(resolvedPath(tree))));
			},
		});
		const named = (folders: readonly string[]) => folders.slice(0, MADE_NAMED);
		return {
			treeTaken: {
				made: left.made.length,
				...(left.made.length === 0
					? {}
					: { folders: named(left.made.map((one) => one.folder)) }),
				...(left.unmade.length === 0
					? {}
					: { unmade: left.unmade.length, unmadeAt: named(left.unmade) }),
				stand: tended.stand,
				went: tended.went,
			},
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return { treeTaken: { failed: why } };
	}
}

/** What the words read from the file are said under, so they read as that. */
const READ_FROM = `Read from ${TREE_TAKEN} in this session's folder, which the work tool's sweep writes where a parked session's tree has gone:`;

/**
 * Tell a session that starts where the sweep took its tree what the
 * folder's file says, before its first turn and starting none, then
 * strike its name from the file. Only a session the file names is
 * told, so a reload or a second start says nothing again. Where a run
 * began before this start was reached, as a wake's may, the words are
 * steered into it, since ones only stored then would be read after it.
 */
export function tellTakenTrees(pi: ExtensionAPI): void {
	pi.on("session_start", (_event, ctx) => {
		const session = ctx?.sessionManager?.getSessionId?.();
		const folder = ctx?.cwd;
		if (session === undefined || folder === undefined) return;
		const note = readTakenNote(folder);
		if (note === undefined || !note.sessions.includes(session)) return;
		pi.sendMessage(
			{
				customType: TREE_TAKEN_TOLD,
				content: [READ_FROM, ...note.words].join("\n"),
				display: true,
				details: { tree: note.tree, at: note.at },
			},
			ctx.isIdle?.() === false
				? { triggerTurn: true, deliverAs: "steer" }
				: { triggerTurn: false },
		);
		strikeReader(folder, session);
	});
}
