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
 * Whether a session lives is read from what this machine holds and
 * from no other machine (`lib/internal/quest/sessions/last-living.ts`):
 * the session records of every realm on it for the sessions it ran,
 * and a README's `started` for the rest. A tree a hypha with a living
 * session lists too is never named. And none is named where the
 * reading isn't whole, since what went unread may be the living
 * session or the hypha that lists any of them: a hypha left out of a
 * walk, a realm passed over, a registry that can't be listed, or a
 * record that wouldn't read and was touched inside the week. The
 * journal then says which, since a machine where the rule never names
 * a tree otherwise reads as one with no hypha left.
 */

import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	type TreeClaims,
	WORK_TREE_CLAIMS,
} from "../../../lib/core/work/events.ts";
import { SESSIONLESS_HYPHA_MS } from "../../../lib/core/work/sweep-numbers.ts";
import {
	everyRealmsDir,
	whyRealmsUnlisted,
} from "../../../lib/internal/paths.ts";
import {
	type DiscoveryResult,
	discoverQuests,
	discoverQuestsAfresh,
} from "../../../lib/internal/quest/discovery/discovery.ts";
import { lastLivingSession } from "../../../lib/internal/quest/sessions/last-living.ts";
import {
	type RecordsRead,
	readRecordsSeen,
} from "../../../lib/internal/quest/sessions/records-seen.ts";
import { anyLeftOut, liveQuests, storesOf } from "../claims.ts";

/** What the naming reads beside the hyphae, given in tests. */
export interface SessionlessSight {
	/** The session records this machine holds; every realm's by default. */
	readonly records?: () => Promise<RecordsRead> | RecordsRead;
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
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

/** Every realm's session records on this machine. */
function everyRealmsRecords(): Promise<RecordsRead> {
	return readRecordsSeen(
		everyRealmsDir("state", "quest-workflow").map((dir) =>
			join(dir, "sessions"),
		),
	);
}

/**
 * Why the reading of the hyphae in `walks`, the walks of `stores`,
 * isn't whole, or nothing.
 */
function whyHyphaeUnread(
	stores: readonly string[],
	walks: readonly DiscoveryResult[],
): string | undefined {
	if (anyLeftOut(stores, walks)) {
		return "a hypha was left out of the reading of the hyphae";
	}
	return whyRealmsUnlisted("data") ?? whyRealmsUnlisted("state");
}

/**
 * Why records unread, the latest touched at `unreadAt`, may hide a
 * session living since `since`, or nothing.
 */
function whyRecordsUnread(unreadAt: number, since: number): string | undefined {
	if (unreadAt < since) return undefined;
	return Number.isFinite(unreadAt)
		? `a session record that wouldn't read was touched at ${new Date(unreadAt).toISOString()}, inside the week`
		: "a registry of session records couldn't be listed or looked at";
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
	const unnamed = (why: string): string[] => {
		(sight.say ?? sayUnnamed)(why);
		return [];
	};
	const unread = whyHyphaeUnread(stores, walks);
	if (unread !== undefined) return unnamed(unread);
	const listing = [...liveQuests(walks)].filter(
		(entry) => (entry.doc.frontMatter.trees?.length ?? 0) > 0,
	);
	// Read once an ask, and only where a hypha lists a tree.
	if (listing.length === 0) return [];
	const since = (sight.now?.() ?? Date.now()) - SESSIONLESS_HYPHA_MS;
	const { seen, unreadAt } = await (sight.records ?? everyRealmsRecords)();
	// A record that wouldn't read may tell of a session on any hypha,
	// living when its file was last touched.
	const hidden = whyRecordsUnread(unreadAt, since);
	if (hidden !== undefined) return unnamed(hidden);
	const kept = new Set<string>();
	const left = new Set<string>();
	for (const entry of listing) {
		const { id, started, sessions, trees } = entry.doc.frontMatter;
		const last = lastLivingSession({ id, started, sessions }, seen);
		for (const tree of trees ?? []) {
			(last < since ? left : kept).add(tree.path);
		}
	}
	return [...left].filter((path) => !kept.has(path));
}
