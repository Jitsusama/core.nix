/**
 * The release a hypha asks of each tree it cut on this machine once
 * its work has ended: the one road for its sealing (`../../verbs/seal.ts`) and for
 * the machine's sweep of the trees of hyphae nobody will come back to
 * (`ended-trees-swept.ts`), so both ask a tree's provider the same
 * thing, by the same conditions (`../../verbs/tree-ended.ts`), and neither by a road
 * of its own.
 *
 * Only a tree the hypha scaffolded, whose record names this machine,
 * is asked after: an adopted tree is a reference the hypha does not
 * own, and another machine's stays listed for that machine. A tree is
 * left, with why, where a session stands within it, where no provider
 * applies, or where its provider refuses; one released has its record
 * dropped.
 *
 * An asker may leave a tree unjudged for a reason of its own
 * (`leaves`), may have a tree stay whose provider would not be told
 * its work has ended (`onlyEnded`), as the sweep does, and may ask
 * only what would be done (`listOnly`): then
 * no provider is asked to release, no record is dropped, and each tree
 * that would have gone to its provider is answered in `would`, with
 * why its provider would not be told its work has ended where it
 * would not.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { sessionsRead } from "../../../../lib/internal/quest/sessions/seat-sessions.ts";
import { treesHere } from "../../../../lib/internal/quest/workspace/tree-place.ts";
import {
	listTreesOnQuest,
	removeTreeFromQuest,
} from "../../../../lib/internal/quest/workspace/trees.ts";
import type { QuestSession, QuestTree } from "../../../../lib/quest/index.ts";
import type { QuestState } from "../../state.ts";
import {
	askedWhoElse,
	atItsEnd,
	keptForAnother,
	type PruneSaid,
	releaserOf,
	sessionsWithin,
	unsaidEnded,
	type Within,
	whyItStands,
} from "../../verbs/tree-ended.ts";

/** What the asker of a hypha's releases at its end may say beside it. */
export interface AtEndAsked {
	/** The asker giving up: the trees not yet reached are left standing. */
	signal?: AbortSignal;
	/**
	 * Why the asker leaves a tree unjudged, asked before anything is
	 * read of it, or nothing where it is to be judged. It may wait, as
	 * a sweep does between two takes.
	 */
	leaves?: (
		tree: QuestTree,
	) => Promise<string | undefined> | string | undefined;
	/** Judge each tree and release none. */
	listOnly?: boolean;
	/**
	 * Leave standing, with why, a tree whose provider would not be told
	 * its work has ended, where a sealing asks a plain release of it.
	 * For an asker nobody watches: a plain release removes a clean tree
	 * on a reading that failed or said too little to speak for it.
	 */
	onlyEnded?: boolean;
}

/** A tree that would have gone to its provider, at an ask that releases none. */
export interface TreeWould {
	path: string;
	/** Why its provider would not be told the tree's work has ended. */
	withheld?: string;
}

/** A tree left standing, and why. */
export interface TreeBlocked {
	path: string;
	reason: string;
	/** Set where the reason is what its provider said as it refused the release. */
	refused?: true;
}

/** What became of the trees a hypha cut on this machine. */
export interface TreesAtEnd {
	pruned: string[];
	blocked: TreeBlocked[];
	/** What the providers said they did beyond removing a tree. */
	said: PruneSaid[];
	/** The trees an ask that releases none would have released. */
	would: TreeWould[];
}

/** Read the loaded hypha's sessions list off disk. */
export function sessionsOnRecord(state: QuestState): QuestSession[] {
	if (!state.questDir) return [];
	try {
		const readme = join(state.questDir, "README.md");
		const text = readFileSync(readme, "utf8");
		const parsed = parseQuestFrontMatter(text);
		// A room's own sessions lie beside the README (seat-sessions.ts).
		return sessionsRead(state.questDir, parsed?.frontMatter.sessions ?? []);
	} catch {
		// Quest README missing or unreadable; treat as no
		// sessions so we don't accidentally block pruning.
		return [];
	}
}

/**
 * Ask the provider of each tree the loaded hypha scaffolded on this
 * machine to release it, its work having ended.
 */
export async function releaseTreesAtEnd(
	state: QuestState,
	{ signal, leaves, listOnly = false, onlyEnded = false }: AtEndAsked = {},
): Promise<TreesAtEnd> {
	const pruned: string[] = [];
	const blocked: TreeBlocked[] = [];
	const said: PruneSaid[] = [];
	const would: TreeWould[] = [];
	const answer = { pruned, blocked, said, would };
	if (!state.questDir) return answer;
	const listing = listTreesOnQuest(state.questDir);
	if (!listing.ok) return answer;
	// Only this machine's: another machine's trees, seen through a
	// shared quest, stay listed in the sealed README for that machine.
	for (const tree of treesHere(listing.trees)) {
		// Only auto-prune trees the tool scaffolded. Adopted trees, and
		// legacy or hand-registered trees with no origin marker, are
		// references the quest does not own, so concluding the quest
		// must never delete them; they are released deliberately with
		// tree-release.
		if (tree.origin !== "scaffolded") continue;
		// Stopped: the rest are left standing rather than each handed a
		// signal that has already fired.
		if (signal?.aborted) break;
		const left = await leaves?.(tree);
		if (signal?.aborted) break;
		if (left !== undefined) {
			blocked.push({ path: tree.path, reason: left });
			continue;
		}
		// Re-read the live session list immediately before each prune
		// rather than from one snapshot taken before the loop: the
		// awaits below yield the event loop, so another session can
		// attach into a tree we are about to prune and must be seen.
		const standing = () =>
			sessionsWithin(state, tree.path, () => sessionsOnRecord(state));
		// Its folder isn't taken from under a session that stands in
		// it, the sealing one included: its every next command would
		// fail. The road said is one that works.
		const keeps = (within: Within): boolean => {
			if (within.attached.length === 0) return false;
			blocked.push({ path: tree.path, reason: whyItStands(within) });
			return true;
		};
		const before = standing();
		if (keeps(before)) continue;
		const provider = releaserOf(tree);
		if (!provider) {
			blocked.push({ path: tree.path, reason: "no applicable provider" });
			continue;
		}
		// The machine is asked who else stands in the tree, which walks
		// every process and yields. So the stop and the quest's own
		// sessions are read again once it has answered, and nothing
		// yields between that read and the prune.
		const asked = await askedWhoElse(state, tree, provider, before);
		if (signal?.aborted) break;
		const within = standing();
		if (keeps(within)) continue;
		// Nor from under a live session of another quest that the
		// machine named there.
		const another = keptForAnother(asked);
		if (another !== undefined) {
			blocked.push({ path: tree.path, reason: another });
			continue;
		}
		// The quest's work is ending, so a provider may keep what the
		// tree holds uncommitted and remove it, and says here where.
		const end = atItsEnd(state, tree, provider, within, said, asked);
		if (onlyEnded && end.told.ended !== true) {
			end.settled();
			blocked.push({
				path: tree.path,
				reason: `its provider couldn't be told that its work has ended: ${end.withheld ?? "the word was withheld"}`,
			});
			continue;
		}
		if (listOnly) {
			end.settled();
			would.push({
				path: tree.path,
				...(end.withheld === undefined ? {} : { withheld: end.withheld }),
			});
			continue;
		}
		try {
			await provider.release({
				path: tree.path,
				...end.told,
				...(signal ? { signal } : {}),
			});
		} catch (error) {
			const message = error instanceof Error ? error.message : String(error);
			blocked.push({
				path: tree.path,
				reason: `${message}${unsaidEnded(end.withheld)}`,
				refused: true,
			});
			continue;
		} finally {
			end.settled();
		}
		// The worktree is gone; de-register it. If the frontmatter write
		// fails the tree is half-pruned (removed on disk, still listed),
		// so surface it for manual cleanup rather than reporting a clean
		// prune.
		const removal = removeTreeFromQuest(state.questDir, tree.path);
		if (!removal.ok) {
			blocked.push({
				path: tree.path,
				reason: `worktree removed but could not be de-registered: ${removal.reason}`,
			});
			continue;
		}
		pruned.push(tree.path);
	}
	return answer;
}
