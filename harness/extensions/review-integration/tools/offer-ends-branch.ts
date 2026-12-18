/**
 * What an act that ends a change asks before its branch goes: whether
 * a tool on this machine put the change up, and what its forge says
 * still stands on the branch or keeps it beyond this change.
 *
 * Apart from `offer-merge.ts` because a merge made here, a merge a
 * queue lands later (`../queued-ending.ts`) and a close
 * (`offer-close.ts`) all end a branch by these, and they change with
 * what makes a branch safe to end, not with a merge's guards.
 *
 * Each ends it in a checkout of the change's repository, and the
 * folder an act was asked in is often none: a session whose folder
 * is its hypha's scratch asks every act from there. In the week to
 * 18 December 2026 one machine's sessions closed some hundred changes
 * of one repository and seventy-two kept their branch, each for a
 * folder git said was no repository, with a checkout of it kept one
 * folder over. So the checkout is looked for where the machine's
 * writes to a host are run ({@link checkoutToEndIn}).
 */

import type { BoundTarget, Change } from "../../../lib/core/review/index.ts";
import {
	type BranchEnding,
	endMergedBranch,
	type MergedChange,
	namesRepo,
} from "../../../lib/core/work/merged-ending.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import {
	ownChangesBeside,
	proposedOnThisMachine,
} from "../../../lib/mesh/looks/own-changes.ts";
import { branchEndExec } from "../commands.ts";
import { sessionKey } from "../engine.ts";
import { checkoutPlacesFor } from "../host-writes.ts";
import type { hostedChange } from "./shared.ts";

type Hosted = NonNullable<ReturnType<typeof hostedChange>>;

/** The change's repository as its host names it: an owner, a slash, a name. */
const repositoryOf = (change: Hosted): string =>
	change.repo.key.slice(change.repo.key.indexOf(":") + 1);

/**
 * The checkout `change`'s branch is ended in: `named`, the one its
 * act was asked in, where git says its origin is the change's
 * repository, and else the first folder of the places this machine's
 * writes to a host look in (`../host-writes.ts`) of which git says
 * so. Where it says so of none, `named` as it was given, so the line
 * said of the branch is why that folder won't do.
 */
export async function checkoutToEndIn<Named extends string | undefined>(
	change: Hosted,
	named: Named,
): Promise<string | Named> {
	const repository = repositoryOf(change);
	const holds = async (folder: string): Promise<boolean> => {
		try {
			const origin = await branchEndExec("git", [
				"-C",
				folder,
				"remote",
				"get-url",
				"origin",
			]);
			return origin.code === 0 && namesRepo(origin.stdout, repository);
		} catch {
			// A git that can't run in a folder proves no checkout there.
			return false;
		}
	};
	if (named !== undefined && (await holds(named))) return named;
	for (const place of checkoutPlacesFor(sessionKey)) {
		// A place that can't be read names no folder: the next is asked.
		const folders = await place(change.repo).catch(() => []);
		for (const folder of folders) {
			if (folder !== named && (await holds(folder))) return folder;
		}
	}
	return named;
}

/**
 * End the branch the merged change proposed, on origin and in
 * `checkout` (lib/core/work/merged-ending.ts), or nothing where its
 * provider doesn't say a merged branch is the merge's to end, or the
 * change couldn't be read back to name it. It goes only for a change
 * this machine's record says a tool here proposed, with no open change
 * based on it or proposing it too, asked of the forge both ways; a
 * forge that can't be asked leaves it. The record is the one kept as a
 * change is proposed (lib/mesh/looks/own-changes.ts), so a session
 * with nothing keeping it ends no branch, and says so. `checkout` is
 * the folder the merge was asked in, and the branch is ended in the
 * checkout {@link checkoutToEndIn} finds by it.
 */
export async function endBranchOf(
	bound: BoundTarget,
	change: Hosted,
	read: Change | null,
	checkout: string | undefined,
): Promise<BranchEnding | undefined> {
	if (bound.capabilities.authoring?.endsMergedBranch !== true) return undefined;
	if (!read?.head) {
		// Not silence, which is for a host that ends no branch: this one
		// stays, and the line is what sends its reader back for it.
		return {
			remote: false,
			local: false,
			said: "Its branch stays, since the change couldn't be read again to name it.",
		};
	}
	return await endMergedBranch(
		branchEndExec,
		await checkoutToEndIn(change, checkout),
		endedChange(bound, change, read),
	);
}

/**
 * A change whose work has ended, merged or closed, as the act that
 * ended it knows it, read back as `read`: its branch, the head it
 * ended at, and what its forge is asked of what still stands on the
 * branch and of whether it is kept beyond this change.
 */
export function endedChange(
	bound: BoundTarget,
	change: Hosted,
	read: Change,
): MergedChange {
	const branch = read.head;
	const changes = bound.provider.changes;
	return {
		branch,
		head: read.headCommit,
		base: read.base,
		repo: repositoryOf(change),
		proposedHere:
			!!read.url &&
			proposedOnThisMachine(ownChangesBeside(stateDir("looks")), read.url),
		holding: async () => {
			if (!changes?.list) return undefined;
			try {
				const [based, proposing] = await Promise.all([
					changes.list(change.repo, { state: "open", base: branch }),
					changes.list(change.repo, { state: "open", head: branch }),
				]);
				return based.length + proposing.length;
			} catch {
				// Unread, so the branch stays: a change may stand on it.
				return undefined;
			}
		},
		kept: async () => {
			if (!changes?.list) return undefined;
			try {
				// One based on it is enough; of two proposing it, one is this.
				const [based, proposed] = await Promise.all([
					changes.list(change.repo, {
						state: "merged",
						base: branch,
						limit: 1,
					}),
					changes.list(change.repo, {
						state: "merged",
						head: branch,
						limit: 2,
					}),
				]);
				return (
					based.length > 0 || proposed.some((other) => other.url !== read.url)
				);
			} catch {
				// Unread, so the branch stays: it may be one that is kept.
				return undefined;
			}
		},
	};
}
