/**
 * Naming, for the working layer, the trees whose hyphae have had no
 * living session for a week: their claim keeps no clean snapshot.
 *
 * A live hypha claims every tree it lists until the tree is spent
 * (`../claims.ts`), and a snapshot so claimed was kept from the idle rules
 * for as long as the hypha stayed unsealed, whether or not anybody
 * still worked on it. A hypha lists every snapshot a review round of
 * its cut, and on 16 December the list of one benched a month kept 75
 * on a Mac. So, by XL4N3E's ruling of that day, a hypha with no living
 * session for a week ({@link SESSIONLESS_HYPHA_MS}) keeps no
 * clean snapshot pinned to a commit: its trees are named in
 * {@link TreeClaims.idleMayTakePinned}, and a snapshot among them is
 * judged as one nobody claims. Everything that keeps such a snapshot
 * still does: a change, a file git doesn't know, a commit made there,
 * a process standing in it, a use within the idle window. A worktree
 * on a branch among them stays claimed as before, and so does every
 * tree for the rules that judge an ended session's, which may put a
 * tree's work aside.
 *
 * Whether a session lives is read from what this machine holds and
 * from no other machine (`lib/internal/quest/sessions/last-living.ts`):
 * its own session records for the sessions it ran, and a README's
 * `started` for the rest. A tree a hypha with a living session lists
 * too is never named, and none is where a hypha was left out of the
 * reading, since that one may list any of them.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { hosted } from "../../../lib/core/session/host.ts";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/events.ts";
import { SESSIONLESS_HYPHA_MS } from "../../../lib/core/work/sweep-numbers.ts";
import {
	type DiscoveryResult,
	discoverQuests,
	discoverQuestsAfresh,
	questsWalked,
} from "../../../lib/internal/quest/discovery/discovery.ts";
import {
	lastLivingSession,
	type RecordSeen,
} from "../../../lib/internal/quest/sessions/last-living.ts";
import { anyLeftOut, liveQuests, storesOf } from "../claims.ts";
import { loadRecords } from "./records.ts";

/** What the naming reads beside the hyphae, given in tests. */
export interface SessionlessSight {
	/** The session records this machine holds; those on disk by default. */
	readonly records?: () => readonly RecordSeen[];
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
}

/**
 * Answer the working layer's question about held trees with those a
 * snapshot is kept by no more, for an asker that offers the list. On a
 * host an asker that waits is answered from each store signed afresh,
 * and one that doesn't from the last walks, where every store has one.
 */
export function answerSessionlessClaims(
	pi: ExtensionAPI,
	questsRoot: string,
	sight: SessionlessSight = {},
): void {
	pi.events.on(WORK_TREE_CLAIMS, (data: unknown) => {
		const claims = data as TreeClaims;
		const into = claims.idleMayTakePinned;
		if (into === undefined) return;
		const stores = storesOf(questsRoot);
		const name = (walks: readonly DiscoveryResult[]): void => {
			for (const path of sessionlessIn(stores, walks, sight)) {
				if (!into.includes(path)) into.push(path);
			}
		};
		if (hosted() && claims.answering !== undefined) {
			claims.answering.push(
				Promise.all(stores.map((store) => discoverQuestsAfresh(store))).then(
					name,
				),
			);
			return;
		}
		// A store this host never walked may hold a hypha with a living
		// session that lists any of them.
		if (stores.every(questsWalked)) {
			name(stores.map((store) => discoverQuests(store)));
		}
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
): string[] {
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
 * where a hypha was left out of a walk.
 */
function sessionlessIn(
	stores: readonly string[],
	walks: readonly DiscoveryResult[],
	sight: SessionlessSight,
): string[] {
	if (anyLeftOut(stores, walks)) return [];
	const since = (sight.now?.() ?? Date.now()) - SESSIONLESS_HYPHA_MS;
	// Read once an ask, and only where a hypha lists a tree.
	let seen: readonly RecordSeen[] | undefined;
	const kept = new Set<string>();
	const left = new Set<string>();
	for (const entry of liveQuests(walks)) {
		const { id, started, sessions, trees } = entry.doc.frontMatter;
		if (trees === undefined || trees.length === 0) continue;
		seen ??= (sight.records ?? loadRecords)();
		const last = lastLivingSession({ id, started, sessions }, seen);
		for (const tree of trees) (last < since ? left : kept).add(tree.path);
	}
	return [...left].filter((path) => !kept.has(path));
}
