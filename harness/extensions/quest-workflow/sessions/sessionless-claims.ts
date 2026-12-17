/**
 * Naming, for the working layer, the trees whose hyphae have had no
 * living session for a week: their claim keeps no clean snapshot.
 *
 * A live hypha claims every tree it lists until the tree is spent
 * (`../claims.ts`), and a snapshot so claimed was kept from the idle rules
 * for as long as the hypha stayed unsealed, whether or not anybody
 * still worked on it. A hypha lists every snapshot a review round of
 * its cut, and on 16 December the list of one benched a month named 75
 * that stood on a Mac. So, by XL4N3E's ruling of that day, a hypha with
 * no living session for a week ({@link SESSIONLESS_HYPHA_MS}) keeps no
 * clean snapshot pinned to a commit: its trees are named in
 * {@link TreeClaims.idleMayTakePinned}, and a snapshot among them is
 * judged as one nobody claims. Everything that keeps such a snapshot
 * still does: a change, a file git doesn't know or ignores, a commit
 * made there, a process standing in it, a use within the idle window.
 * A worktree on a branch among them stays claimed as before, and so
 * does every tree for the rules that judge an ended session's, which
 * may put a tree's work aside.
 *
 * Whether a session lives is read as every rule that asks reads it
 * (`living-hyphae.ts`), here of the hyphae that list a tree alone, so
 * a machine whose hyphae list none reads no record. A tree a hypha
 * with a living session lists too is never named. And none is named
 * where the reading isn't whole, since what went unread may be the
 * living session or the hypha that lists any of them. The journal
 * then says which, since a machine where the rule never names a tree
 * otherwise reads as one with no hypha left.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/events.ts";
import {
	type DiscoveryResult,
	discoverQuests,
	discoverQuestsAfresh,
} from "../../../lib/internal/quest/discovery/discovery.ts";
import { storesOf } from "../claims.ts";
import { hyphaeLastLiving, type LivingSight } from "./living-hyphae.ts";

/** What the naming reads beside the hyphae, given in tests. */
export interface SessionlessSight extends LivingSight {
	/** Hears why no tree was named, where the reading wasn't whole; the journal by default. */
	readonly say?: (why: string) => void;
}

/** Say on stderr, a host's journal or a unit's, why no tree was named. */
function sayUnnamed(why: string): void {
	process.stderr.write(
		`[sessionless-claims] no tree is named as a sessionless hypha's this sweep: ${why}\n`,
	);
}

/**
 * Answer the working layer's question about held trees with those a
 * snapshot is kept by no more, for an asker that offers the list and
 * waits: the records are read off the thread, from each store of hyphae
 * signed afresh. A reading that fails names none, and the journal says
 * why.
 */
export function answerSessionlessClaims(
	pi: ExtensionAPI,
	questsRoot: string,
	sight: SessionlessSight = {},
): void {
	pi.events.on(WORK_TREE_CLAIMS, (data: unknown) => {
		const claims = data as TreeClaims;
		const into = claims.idleMayTakePinned;
		if (into === undefined || claims.answering === undefined) return;
		const stores = storesOf(questsRoot);
		claims.answering.push(
			Promise.all(stores.map((store) => discoverQuestsAfresh(store)))
				.then((walks) => sessionlessIn(stores, walks, sight))
				.then(
					(paths) => {
						for (const path of paths) {
							if (!into.includes(path)) into.push(path);
						}
					},
					(error: unknown) => {
						const why = error instanceof Error ? error.message : String(error);
						(sight.say ?? sayUnnamed)(why);
					},
				),
		);
	});
}

/**
 * The trees the live hyphae under `questsRoot`, in any realm, keep no
 * snapshot by, read from the hyphae on disk, for a sweep in a process
 * of its own.
 */
export function sessionlessHyphaTrees(
	questsRoot: string,
	sight: SessionlessSight = {},
): Promise<string[]> {
	const stores = storesOf(questsRoot);
	return sessionlessIn(
		stores,
		stores.map((store) => discoverQuests(store)),
		sight,
	);
}

/**
 * The trees listed only by live hyphae in `walks`, the walks of
 * `stores`, that have had no living session for the bound, or none
 * where the reading of the hyphae or of the records isn't whole.
 */
async function sessionlessIn(
	stores: readonly string[],
	walks: readonly DiscoveryResult[],
	sight: SessionlessSight,
): Promise<string[]> {
	// Read once an ask, and only where a hypha lists a tree.
	const read = await hyphaeLastLiving(
		stores,
		walks,
		sight,
		(entry) => (entry.doc.frontMatter.trees?.length ?? 0) > 0,
	);
	if ("unread" in read) {
		(sight.say ?? sayUnnamed)(read.unread);
		return [];
	}
	const kept = new Set<string>();
	const left = new Set<string>();
	for (const { trees, last } of read.hyphae) {
		for (const path of trees) (last < read.since ? left : kept).add(path);
	}
	return [...left].filter((path) => !kept.has(path));
}
