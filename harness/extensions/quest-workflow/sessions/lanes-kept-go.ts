/**
 * What outlasts a folder set aside, at the machine's sweep, as this
 * machine reads itself for it: the keeps of git work past the days
 * nothing takes them for, named and a day or more later taken
 * (`lib/internal/room/lane-aside-keep-goes.ts` has the rule), and
 * the rows of who asked a folder back, dropped once the folder lies
 * nowhere (`lib/internal/room/lane-asked-back.ts`).
 *
 * It is the pass's own, made under the pass's lock and never by a
 * pass that only lists or stands down (`lanes-swept.ts`). It lies
 * apart from that file since it changes for another reason: what a
 * pass does with a folder, against what it does once the folder is
 * gone.
 *
 * A keep's lines are written in the Journey of the hypha its notes
 * name. A keep made before its notes named one is said in the
 * Journey of the hypha its folder was named for, read from this
 * realm's records by the short id a folder's name opens with; where
 * this machine keeps no such record, the pass's line alone names
 * the keep. Where its records can't be read that isn't known, and
 * the keep stays, as no folder is judged then (`lanes-swept.ts`).
 */

import { join } from "node:path";
import { stateDir } from "../../../lib/internal/paths.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { liesAt } from "../../../lib/internal/room/lane.ts";
import { keepsGo } from "../../../lib/internal/room/lane-aside-keep-goes.ts";
import { staleRowsDropped } from "../../../lib/internal/room/lane-asked-back.ts";
import type {
	KeptPassed,
	LanesPassAsk,
} from "../../../lib/internal/room/lanes-pass.ts";
import { storesOf, whyQuestsUnread } from "../claims.ts";
import { questsRootNow } from "../config.ts";

/** The folder, in the room's work folder, that a folder is moved into before it is taken. */
export const ASIDE = ".lanes-ended";

/** The folder, beside that one, that a folder holding more than a capture keeps is set aside in. */
export const OVER_ASIDE = ".lanes-aside";

/** The folder, beside those two, that the git work of a folder set aside is kept in. */
export const KEPT = ".lanes-kept";

/** The file that keeps which sessions asked for which folders back, beside the list. */
export const ASKED_BACK = "sweep-lanes-back.json";

/** What the taking reads of this machine, its own unless a test says. */
export interface KeptSight {
	/** The folder this realm keeps its hyphae's records in. */
	readonly questsRoot?: () => Promise<string>;
	/** The file of who asked for which folder back. */
	readonly backAt?: string;
	readonly journal?: (record: string, line: string) => boolean;
	readonly now?: () => number;
}

/**
 * Where this realm keeps each hypha's record, by the short id a
 * folder made for it is named with, in lower case: read once for a
 * pass, since each reading walks every record. It throws where the
 * records can't be read: a keep named or taken then would go with
 * no line in a Journey this machine may well keep.
 */
async function recordsByTag(
	questsRoot: () => Promise<string>,
): Promise<Map<string, string>> {
	const root = await questsRoot();
	const unread = whyQuestsUnread(root);
	if (unread !== undefined) throw new Error(unread);
	const records = new Map<string, string>();
	for (const store of storesOf(root)) {
		for (const { dir, doc } of discoverQuests(store).index.quests.values()) {
			const tag = doc.frontMatter.id.toLowerCase().split("-").at(-1) ?? "";
			if (!records.has(tag)) records.set(tag, dir);
		}
	}
	return records;
}

/**
 * What a pass over `trees` does with what outlasts a folder set
 * aside: the keeps in the room's `work` folder, and the rows of who
 * asked a folder back. The two folders a pass moves a session's
 * folder to, and the keeps' own, are named here and nowhere a caller
 * could name one short.
 */
export function keptHere(
	trees: string,
	work: string,
	sight: KeptSight = {},
): (standsDown: LanesPassAsk["standsDown"]) => Promise<KeptPassed> {
	const places = [join(work, OVER_ASIDE), join(work, ASIDE)];
	const kept = join(work, KEPT);
	return async (standsDown) => {
		let records: Promise<Map<string, string>> | undefined;
		const keeps = await keepsGo({
			kept,
			lies: (name) => places.map((place) => join(place, name)).find(liesAt),
			journal: sight.journal ?? appendJourneyByPath,
			recordOf: async (name) => {
				records ??= recordsByTag(sight.questsRoot ?? questsRootNow);
				return (await records).get(name.split("-")[0] ?? "");
			},
			standsDown,
			now: sight.now ?? Date.now,
		});
		const rows = staleRowsDropped(
			sight.backAt ?? join(stateDir("work"), ASKED_BACK),
			trees,
			places,
		);
		return { place: kept, keeps, rows };
	};
}
