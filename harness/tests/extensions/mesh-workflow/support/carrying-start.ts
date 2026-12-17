/**
 * What the end-to-end cases of a carry and the checkout its session
 * was started in share: where a machine cuts its trees, and the one
 * session a file's cases carry, with its done file, its arrival on
 * another machine, what such a checkout must hold where it lands, and
 * what a case leaves to be taken away.
 */

import { lstatSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import { arrive } from "../../../../lib/internal/carry/arrive.ts";
import type { ReadsCredentials } from "../../../../lib/internal/carry/credential-files.ts";
import {
	doneFileOf,
	handoverOf,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { closeLanded } from "../../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../../lib/internal/machine/machine.ts";
import { questsDir } from "../../../../lib/internal/paths.ts";
import { sessionRegistryDir } from "../../../../lib/internal/quest/sessions/loaded.ts";
import { questWorkspacesRoot } from "../../../../lib/internal/quest/workspace/workspace-root.ts";
import {
	recordedTrees,
	treeRecordDir,
} from "../../../../lib/internal/work-records.ts";
import { fakeClock } from "../../../lib/internal/carry/support/arriving.ts";
import {
	exec,
	folder,
	removeAll,
} from "../../../lib/internal/carry/support/machines.ts";
import { git } from "../../../support/git-fixture.ts";

/**
 * A carry's read for a credential that names no file, so a case that
 * isn't about that read goes the one way on every machine, with a
 * gitleaks in its system's own profile or none.
 */
export const namesNone = (): ReadsCredentials => async () => undefined;

/** Where the work tool cuts its trees under `home`, on either machine. */
export const treesOf = (home: string) => join(home, "state", "work", "trees");

/**
 * The session `session` of `quest` that a file's cases carry from this
 * machine, and the folders those cases make.
 */
export function carriedStart(session: string, quest: string) {
	const made: string[] = [];
	/** This machine's handover folder for the hypha. */
	const handover = () =>
		handoverOf(questWorkspacesRoot(), quest, thisMachine());
	/** The hypha's scratch folder on this machine. */
	const scratch = () => join(questWorkspacesRoot(), quest);
	return {
		made,
		handover,
		scratch,
		/** The done file its carry left in this machine's handover. */
		done: () => readHandover(doneFileOf(handover(), session)),
		/** The trees this machine's records hold. */
		recorded: () => recordedTrees(treeRecordDir()),
		/**
		 * Its arrival from this machine's handover on the machine whose
		 * home is `arriving`: whether it went through whole.
		 */
		arrivedAt: (arriving: string): Promise<boolean> =>
			arrive({
				exec,
				from: handover(),
				session,
				home: arriving,
				scratch: scratch(),
				clock: fakeClock(),
				say: () => {},
				timed: () => undefined,
				takeNotes: async (_quest, notes) => notes.length,
				inUse: () => undefined,
				sessions: folder(made, "store"),
				trees: treesOf(arriving),
				records: join(arriving, "state", "work", "cut"),
			}),
		/**
		 * Holds the checkout at `placed` to what its session left in it:
		 * the commit `head` on its branch, its change never committed and
		 * its file never added.
		 */
		cameAsLeft: async (placed: string, head: string): Promise<void> => {
			expect(await git(placed, "rev-parse", "HEAD"), "its commit came").toBe(
				head,
			);
			expect(
				await git(placed, "rev-parse", "--abbrev-ref", "HEAD"),
				"on its branch",
			).toBe("topic");
			expect(
				readFileSync(join(placed, "README.md"), "utf8"),
				"with its change never committed",
			).toBe("changed, never committed\n");
			expect(
				readFileSync(join(placed, "draft.txt"), "utf8"),
				"and its file never added",
			).toBe("never added\n");
			expect(
				lstatSync(join(placed, ".git")).isDirectory(),
				"a clone of its own, and no worktree of a checkout there",
			).toBe(true);
		},
		/** Takes away what a case left: the session's hold, the records and its folders. */
		cleared: (): void => {
			// A carried hold stays until its session's close lands.
			closeLanded(session);
			for (const kept of [
				sessionRegistryDir(),
				treeRecordDir(),
				questsDir(),
				questWorkspacesRoot(),
			])
				rmSync(kept, { recursive: true, force: true });
			removeAll(made);
		},
	};
}
