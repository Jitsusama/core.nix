/**
 * This machine's copy of a hypha sealed as home sealed it, for the
 * look that finds one open with nobody alive whose home says it ended
 * (`hypha-state.ts`).
 *
 * A seal at home changes home's record and removes home's scratch. The
 * share that would carry the README that ended it stops for every
 * machine at once, so a worker machine that held a copy keeps it
 * `active` for good: eight stood so on one worker from 9 to 17
 * December 2026, each read as a hypha left open (FYMMHQ). Whatever the
 * share does of it later, a copy it missed is sealed here, by the
 * machine that holds it: its status and priority as a seal leaves
 * them, and its open documents sealed.
 *
 * Nothing is removed. A seal by a session removes the scratch it
 * worked in and knows; home's seal knew nothing of what a worker held,
 * and of the eight one tree held twelve commits on no remote and one
 * record four days of Journey that never reached home. So the copy's
 * Journey names what still stands on this machine, its scratch folder
 * and each tree, for whoever accounts for the machine's disk: a sealed
 * hypha's are what a sweep may take by its own rule, an open one's not.
 *
 * Where it is wrong: home's word is one ask old, so a hypha opened
 * again at home in the same minute is sealed here once and reads as
 * sealed until its README next crosses. Nothing is kept for undo: the
 * look is no session's act, and the Journey says what it did.
 */

import {
	sealQuestDocuments,
	setQuestPriorityByDir,
	setQuestStatusByDir,
} from "../../../lib/core/quest/lifecycle.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";

/** A status that seals a hypha. */
export type SealedAs = "concluded" | "retired";

/** The seal `status` names, or nothing where it names a hypha still open. */
export function sealedAs(status: string | undefined): SealedAs | undefined {
	return status === "concluded" || status === "retired" ? status : undefined;
}

/** This machine's copy of a hypha, as the look found it. */
export interface CopyHere {
	/** The folder its record is in. */
	readonly dir: string;
	/** Where its scratch folder lies, where it may have one. */
	readonly scratch?: string;
	/** The trees its README lists, by path. */
	readonly trees: readonly string[];
}

/** What is said of the folders of a sealed copy that still stand here. */
function standingSaid(
	scratch: string | undefined,
	trees: readonly string[],
): string {
	const said: string[] = [];
	if (scratch !== undefined) said.push(`its scratch folder ${scratch}`);
	if (trees.length === 1) said.push(`its tree ${trees[0]}`);
	if (trees.length > 1) said.push(`its trees ${trees.join(", ")}`);
	return said.length === 0
		? "This machine holds no scratch folder or tree of it."
		: `Nothing was removed; still standing on this machine: ${said.join("; ")}.`;
}

/** Whether the README of the copy in `dir` took the status `as`. */
function tookStatus(dir: string, as: SealedAs): boolean {
	try {
		return setQuestStatusByDir(dir, as).ok;
	} catch {
		// Its folder went between the look's read and this write, as a
		// share taking the copy back does: nothing is left here to seal.
		return false;
	}
}

/**
 * Seal `copy` as home's record reads, `as`, and say in its Journey what
 * this machine still holds for it, by whether a folder `stands`.
 * Answers what was said, or nothing where its README took no write.
 */
export async function sealCopyAsHome(
	copy: CopyHere,
	as: SealedAs,
	stands: (path: string) => Promise<boolean> | boolean,
): Promise<string | undefined> {
	if (!tookStatus(copy.dir, as)) return undefined;
	setQuestPriorityByDir(copy.dir, "someday");
	sealQuestDocuments(copy.dir, as);
	const scratch =
		copy.scratch !== undefined && (await stands(copy.scratch))
			? copy.scratch
			: undefined;
	const trees: string[] = [];
	for (const tree of copy.trees) {
		if (await stands(tree)) trees.push(tree);
	}
	const said =
		`Sealed on this machine as home's record reads ${as}: the README that ` +
		`ended it never crossed here. ${standingSaid(scratch, trees)}`;
	appendJourneyByPath(copy.dir, said);
	return said;
}
