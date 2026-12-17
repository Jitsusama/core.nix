/**
 * When each live hypha last had a living session on this machine, and
 * so which of them somebody still works on: the one reading every rule
 * that asks goes by.
 *
 * Two rules ask. A hypha with no living session for a week keeps no
 * clean snapshot from the work sweep's idle rules
 * (`sessionless-claims.ts`), and work kept for an ended session stays
 * past its days while its hypha has one (`lib/core/work/kept-work/`).
 * Each read with a bound of its own would be two answers to one
 * question, so both go by {@link SESSIONLESS_HYPHA_MS}.
 *
 * Whether a session lives is read from what this machine holds and
 * from no other machine (`lib/internal/quest/sessions/last-living.ts`):
 * the session records of every realm on it for the sessions it ran,
 * and a README's `started` for the rest. The reading is whole or it
 * says why it isn't, since what went unread may be the living session
 * or the hypha it is on: a hypha left out of a walk, a realm passed
 * over, a registry that can't be listed, or a record that wouldn't
 * read and was touched inside the week.
 *
 * Known wrong, as the reading it is lifted from was: a session another
 * machine runs, and one with neither a window nor a host here, count
 * by when they started alone, so a hypha worked only so for over a
 * week reads as one nobody works on.
 */

import { join } from "node:path";
import type { LivingRead } from "../../../lib/core/work/kept-work/goes.ts";
import { SESSIONLESS_HYPHA_MS } from "../../../lib/core/work/sweep-numbers.ts";
import {
	everyRealmsDir,
	whyRealmsUnlisted,
} from "../../../lib/internal/paths.ts";
import {
	type DiscoveryResult,
	discoverQuests,
} from "../../../lib/internal/quest/discovery/discovery.ts";
import { lastLivingSession } from "../../../lib/internal/quest/sessions/last-living.ts";
import {
	type RecordsRead,
	readRecordsSeen,
} from "../../../lib/internal/quest/sessions/records-seen.ts";
import {
	anyLeftOut,
	liveQuests,
	storesOf,
	whyQuestsUnread,
} from "../claims.ts";

/** What the reading reads beside the hyphae, given in tests. */
export interface LivingSight {
	/** The session records this machine holds; every realm's by default. */
	readonly records?: () => Promise<RecordsRead> | RecordsRead;
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
}

/** A live hypha as the reading found it. */
export interface HyphaLast {
	readonly id: string;
	/** The path of each tree it lists. */
	readonly trees: readonly string[];
	/**
	 * When it last had a living session, in milliseconds since the
	 * epoch; beyond every moment for a date that can't be read.
	 */
	readonly last: number;
}

/**
 * The live hyphae read and the moment a session must have lived since
 * to count, or why the reading isn't whole.
 */
export type HyphaeLastRead =
	| { readonly hyphae: readonly HyphaLast[]; readonly since: number }
	| { readonly unread: string };

/** A live hypha's entry, as a walk of its store yields it. */
type LiveHypha =
	ReturnType<typeof liveQuests> extends Generator<infer Entry> ? Entry : never;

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
 * When each live hypha in `walks`, the walks of `stores`, that `asked`
 * picks last had a living session. No record is read where it picks
 * none, so an asker with nothing to judge costs the machine no reading.
 */
export async function hyphaeLastLiving(
	stores: readonly string[],
	walks: readonly DiscoveryResult[],
	sight: LivingSight = {},
	asked: (hypha: LiveHypha) => boolean = () => true,
): Promise<HyphaeLastRead> {
	const unread = whyHyphaeUnread(stores, walks);
	if (unread !== undefined) return { unread };
	const since = (sight.now?.() ?? Date.now()) - SESSIONLESS_HYPHA_MS;
	const picked = [...liveQuests(walks)].filter(asked);
	if (picked.length === 0) return { hyphae: [], since };
	const { seen, unreadAt } = await (sight.records ?? everyRealmsRecords)();
	// A record that wouldn't read may tell of a session on any hypha,
	// living when its file was last touched.
	const hidden = whyRecordsUnread(unreadAt, since);
	if (hidden !== undefined) return { unread: hidden };
	return {
		since,
		hyphae: picked.map((entry) => {
			const { id, started, sessions, trees } = entry.doc.frontMatter;
			return {
				id,
				trees: (trees ?? []).map((tree) => tree.path),
				last: lastLivingSession({ id, started, sessions }, seen),
			};
		}),
	};
}

/**
 * The live hyphae under `questsRoot`, in any realm, that have had a
 * living session within the week, read from the hyphae on disk, for a
 * sweep in a process of its own. A hypha that is sealed or regressed
 * is not live and so is never among them: nobody works on it.
 */
export async function livingHyphae(
	questsRoot: string,
	sight: LivingSight = {},
): Promise<LivingRead> {
	// Here a hypha that goes unread is one whose kept work goes, so a
	// root that isn't there, or a store that won't list, is no whole
	// reading of nobody: the sweep asked this before it began, and its
	// disk may have gone since.
	const unseen = whyQuestsUnread(questsRoot);
	if (unseen !== undefined) return { unread: unseen };
	const stores = storesOf(questsRoot);
	const read = await hyphaeLastLiving(
		stores,
		stores.map((store) => discoverQuests(store)),
		sight,
	);
	if ("unread" in read) return read;
	return {
		living: read.hyphae
			// Said this way round so a moment that is no number keeps.
			.filter((hypha) => !(hypha.last < read.since))
			.map(({ id, trees }) => ({ id, trees })),
	};
}
