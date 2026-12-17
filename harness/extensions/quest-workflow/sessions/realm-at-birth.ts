/**
 * The realm a hypha made now is stamped with and how that realm came,
 * read from this machine as the hypha is made: the realm of the hypha
 * above it or of the session that makes it, and the starter's word
 * that chose it, from that hypha's own line or from the session's own
 * presence (lib/internal/quest/fields/realm-chosen.ts).
 *
 * The presence is read from its file on disk and not from the mesh's
 * peer in memory, so a hypha made before its session's first presence
 * is on disk says no word, and reads as one whose realm was taken.
 */

import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { sessionRealmName } from "../../../lib/internal/machine/realm.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import type { QuestIndex } from "../../../lib/internal/quest/discovery/discovery.ts";
import {
	chosenByHere,
	type RealmAtBirth,
	realmAtBirth,
} from "../../../lib/internal/quest/fields/realm-chosen.ts";
import { currentSessionId } from "../verbs/shared.ts";

/**
 * What the hypha made now below `parent`, by the session of `ctx`,
 * says of its realm: the realm, and the line that says how it came
 * where a starter chose it. A session that can't be named chose none.
 */
export async function realmMadeIn(
	index: QuestIndex,
	parent: string | null,
	ctx: ExtensionContext,
): Promise<RealmAtBirth> {
	const session = currentSessionId(ctx, undefined);
	const chosenBy =
		session === undefined
			? undefined
			: await chosenByHere(
					join(stateDir("mesh-workflow"), "presence"),
					session,
				);
	return realmAtBirth(
		parent === null ? undefined : index.quests.get(parent)?.doc.frontMatter,
		{ realm: sessionRealmName(), chosenBy },
	);
}
