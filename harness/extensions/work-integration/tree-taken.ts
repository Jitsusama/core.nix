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
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { resolvedPath, type UseSigns } from "../../lib/core/work/in-use.ts";
import type { SweptTree } from "../../lib/core/work/sweep.ts";
import {
	type AgedPark,
	leaveFolders,
	leftTrees,
	takeAwayLeft,
} from "../../lib/core/work/tree-taken.ts";
import {
	readTakenNote,
	strikeReader,
} from "../../lib/core/work/tree-taken-file.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { readParked } from "../../lib/internal/session/park.ts";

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
 * Make again the folders of the `aged` parks that stood in a tree of
 * `taken`, take away those nothing waits on, and answer what the run's
 * line says of them: the folders made, first few named, how many
 * stand and the trees whose place went. Nothing where no folder was
 * made and none stands. Who stands in one is read afresh through
 * `busyAmong`, and a machine that can't say keeps every one. It never
 * throws: a run has taken what it took, and says what failed here.
 */
export async function tendLeftFolders(
	taken: readonly SweptTree[],
	aged: readonly AgedPark[],
	busyAmong: UseSigns["busyAmong"],
	how: { rows?: string; waits?: (session: string) => boolean } = {},
): Promise<Record<string, unknown>> {
	const rows = how.rows ?? treeTakenRows();
	try {
		const made =
			taken.length === 0 || aged.length === 0
				? []
				: leaveFolders(taken, aged, { now: Date.now(), rows });
		const trees = leftTrees(rows).map(resolvedPath);
		if (trees.length === 0) return {};
		const busy = await busyAmong?.(trees);
		const tended = takeAwayLeft(rows, {
			waits: how.waits ?? parkWaits,
			stoodIn: (tree) => busy === undefined || busy.has(resolvedPath(tree)),
		});
		return {
			treeTaken: {
				made: made.length,
				...(made.length === 0
					? {}
					: {
							folders: made.slice(0, MADE_NAMED).map((one) => one.folder),
						}),
				stand: tended.stand,
				went: tended.went,
			},
		};
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return { treeTaken: { failed: why } };
	}
}

/**
 * Tell a session that starts where the sweep took its tree what the
 * folder's file says, before its first turn and starting none, then
 * strike its name from the file. Only a session the file names is
 * told, so a reload or a second start says nothing again.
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
				content: note.words.join("\n"),
				display: true,
				details: { tree: note.tree, at: note.at },
			},
			{ triggerTurn: false },
		);
		strikeReader(folder, session);
	});
}
