/**
 * A session told the person has their say first is not freed of it by
 * putting its hypha down.
 *
 * On 18 December 2026 two sessions on one machine were each told by
 * mesh_end that the person has their say first. Each put its hypha
 * down with the hypha tool seconds on, said nothing of what was
 * undelivered and laid no row. One called mesh_end again nine seconds
 * later, was answered as a session on no hypha that leaves no
 * remains, and closed; both hyphae stood open with nobody at the tip.
 *
 * What a session was told is kept by the session and not by its hypha
 * (remains.ts), so the say follows the session: a call of mesh_end
 * after it put the hypha down is answered that the say still holds
 * it, with the road that is its own to take. No row is laid from off
 * the hypha it is for, since a session's presence says the rows of
 * the hypha it extends alone (extensions/mesh-workflow/wait.ts), so
 * the road is to extend the hypha again, where the end goes on as it
 * would have.
 *
 * Putting a hypha down stays free and is never refused: only the end
 * is held. The hold is over for good once another session extends
 * the hypha, whose work is then that session's to answer for, and it
 * holds nothing where the hypha is concluded or retired, or this
 * machine holds no record of it to extend.
 *
 * Apart from told-theirs.ts, which answers a session on the hypha it
 * was told on: this answers one that has left it.
 */

import type { QuestIndex } from "../internal/quest/discovery/discovery.ts";
import { isSealedStatus } from "../internal/quest/status.ts";
import { questAddress } from "./address.ts";
import { dropTold, rowLaid, toldOnAny } from "./remains.ts";
import { UNDELIVERED_SAID } from "./told-theirs.ts";

/** What is read of a session that may have put down a hypha it is held on. */
export interface PutDown {
	/** The folder of the machine's fallow record. */
	readonly dir: string;
	readonly session: string;
	/** The hypha it extends now, where it extends one. */
	readonly quest: string | undefined;
	/** How `hypha` stands on this machine ({@link hyphaStands}). */
	stands(hypha: string): Promise<"open" | "sealed" | "absent">;
	/** Whether a session other than this one extends `hypha` now. */
	extendedByAnother(hypha: string): Promise<boolean>;
}

/**
 * How `hypha` stands in `index`, every hypha this machine holds:
 * `sealed` once it is concluded or retired, `absent` where the
 * machine holds no record of it, and `open` otherwise, as also where
 * the hyphae could not be read: what is not known holds.
 */
export function hyphaStands(
	index: QuestIndex | undefined,
	hypha: string,
): "open" | "sealed" | "absent" {
	if (index === undefined) return "open";
	const kept = index.quests.get(hypha);
	if (kept === undefined) return "absent";
	return isSealedStatus(kept.doc.frontMatter.status) ? "sealed" : "open";
}

/** A time as the hour and minute of its UTC day, as «08:00Z». */
const clock = (at: string) => `${at.slice(11, 16)}Z`;

/**
 * What a call of mesh_end answers the session `of` where the person's
 * say holds it for a hypha it has put down: it was told the say is
 * theirs on a hypha it extends no longer, which stands open with no
 * other session extending it. Nothing where no such say holds it,
 * and the call goes on as it would. A session found freed because
 * another extends the hypha is told so no longer, so a tip that
 * leaves again holds it no more.
 */
export async function heldPutDown(of: PutDown): Promise<string | undefined> {
	const told = toldOnAny(of.dir, of.session);
	if (told === undefined || told.quest === of.quest) return undefined;
	if ((await of.stands(told.quest)) !== "open") return undefined;
	if (await of.extendedByAnother(told.quest)) {
		dropTold(of.dir, of.session);
		return undefined;
	}
	const hypha = questAddress(told.quest);
	const cause =
		told.named === "person" && told.held === undefined
			? `the record of ${hypha}, the hypha this session put down, says the person asked for its work, and nothing it holds is known to have reached them, so they have their say first, once, from one row.`
			: `this session was told that the person has their say first, once, from one row, on the work of ${hypha}, the hypha it has since put down, and nothing that hypha holds is known to have reached them.`;
	const again = `it again with the hypha tool (action \`extend\`, id ${hypha}), then call mesh_end again`;
	const laid = rowLaid(of.dir, of.session);
	const road =
		laid === undefined
			? `Extend ${again} ${UNDELIVERED_SAID}`
			: `The row laid for their say at ${clock(laid)} is read only from that hypha: extend ${again}, which reads whether they settled it.`;
	return `Nothing ended: ${cause} Putting a hypha down frees no end: their say holds this session while no other session extends ${hypha}. ${road}`;
}
