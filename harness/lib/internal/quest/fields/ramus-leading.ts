/**
 * The hypha that leads a ramus, and who the ramus's record names as
 * its asker once its close reads it: that hypha, while it stands.
 *
 * A ramus is a piece cut off a hypha, part of that hypha's work. Its
 * record named the person wherever it was made in a run on a line of
 * theirs, so its close was held for their word: on 18 December a
 * session's regress of a ramus under its own hypha rang on their
 * machine while their keys were in another session, and was taken
 * back 15 seconds on. Their say is on the hypha that leads it, which
 * a live ramus holds open, so a ramus is written as that hypha's as it
 * is made (extensions/quest-workflow/sessions/asker-at-birth.ts).
 *
 * A record written before that keeps the word, and no session can
 * correct one. So the close of a ramus reads `asker: person` as the
 * hypha that leads it, while that hypha stands: one that is sealed, or
 * that this machine holds no record of, has no session to be told what
 * became of its piece, and the ramus is read as its record says. Only
 * what closes a ramus reads it so (./asker.ts has the record's own
 * word, which a session is told of its own).
 */

import { FROM_PERSON, questAddress } from "../../../mesh/address.ts";
import type { QuestIndex } from "../discovery/discovery.ts";
import { isSealedStatus } from "../status.ts";
import { type AskerRead, askerRead } from "./asker.ts";

/** The kind a record keeps for a ramus. */
export const RAMUS_KIND = "subquest";

/**
 * The hypha that leads the ramus `id` in `index`, by the id its own
 * record says, where it stands: nothing for a hypha that is no ramus
 * or that none leads, and for one whose leading hypha is sealed or is
 * not in the index. The index finds a hypha that took another id by
 * the id it had, which a ramus made before then still names.
 */
export function standingLeadOf(
	index: QuestIndex,
	id: string,
): string | undefined {
	const said = index.quests.get(id)?.doc.frontMatter;
	if (said === undefined || said.kind !== RAMUS_KIND || !said.parent) {
		return undefined;
	}
	const leading = index.quests.get(said.parent)?.doc.frontMatter;
	return leading === undefined || isSealedStatus(leading.status)
		? undefined
		: leading.id;
}

/**
 * Who the record of the hypha `id` in `index` names as its asker, as
 * its close reads it: as {@link askerRead} does, but for a ramus that
 * names the person and whose leading hypha stands, which names that
 * hypha, by its address.
 */
export function askerAtClose(
	index: QuestIndex,
	id: string,
): AskerRead | undefined {
	const read = askerRead(index, id);
	if (read?.asker !== FROM_PERSON) return read;
	const leading = standingLeadOf(index, id);
	return leading === undefined
		? read
		: { asker: questAddress(leading), split: false };
}

/**
 * The hypha whose work the ramus `id` in `index` is as it closes, by
 * its id: the one that leads it, where it stands and the ramus's
 * record names it, the person or nobody as its asker. Nothing for a
 * ramus that names another cell, by its own line or by the cell its
 * work split from, whose say that cell has.
 */
export function ledAtClose(index: QuestIndex, id: string): string | undefined {
	const leading = standingLeadOf(index, id);
	const read = askerAtClose(index, id);
	return leading !== undefined &&
		read !== undefined &&
		!read.split &&
		read.asker.toUpperCase() === questAddress(leading)
		? leading
		: undefined;
}
