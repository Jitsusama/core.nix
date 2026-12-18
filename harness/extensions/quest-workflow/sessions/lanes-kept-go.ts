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
 * Where this realm keeps the record of the hypha the folder `name`
 * was named for, by the short id its name opens with; nothing where
 * its records read whole and it keeps none. It throws where they
 * can't be read: a keep named or taken then would go with no line
 * in a Journey this machine may well keep.
 */
async function recordNamedFor(
	name: string,
	questsRoot: () => Promise<string>,
): Promise<string | undefined> {
	const root = await questsRoot();
	const unread = whyQuestsUnread(root);
	if (unread !== undefined) throw new Error(unread);
	const [tag] = name.split("-");
	for (const store of storesOf(root)) {
		for (const { dir, doc } of discoverQuests(store).index.quests.values()) {
			if (doc.frontMatter.id.toLowerCase().endsWith(`-${tag}`)) return dir;
		}
	}
	return undefined;
}

/**
 * What a pass over `trees` does with what outlasts a folder set
 * aside: the keeps in `kept`, and the rows of who asked a folder
 * back. `places` are the folders a pass moves a session's folder to.
 */
export function keptHere(
	trees: string,
	places: readonly string[],
	kept: string,
	sight: KeptSight = {},
): (standsDown: LanesPassAsk["standsDown"]) => Promise<KeptPassed> {
	return async (standsDown) => {
		const keeps = await keepsGo({
			kept,
			lies: (name) => places.map((place) => join(place, name)).find(liesAt),
			journal: sight.journal ?? appendJourneyByPath,
			recordOf: (name) =>
				recordNamedFor(name, sight.questsRoot ?? questsRootNow),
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
