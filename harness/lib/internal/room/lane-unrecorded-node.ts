/**
 * What the node says of the sessions that may be a folder's own,
 * where no record on the machine speaks for the folder
 * (`lane-unrecorded.ts`).
 *
 * Such a folder's session is one no record here speaks for, so the
 * node is asked of the folder itself: of each session a record
 * names for it or with a folder under it, and of each session
 * whose id ends as the folder's name does, since a start names a
 * folder by the end of its session's id (`lane.ts`). Those are the
 * ones the node lists, and the ones this machine keeps a log of:
 * the node lists the sessions it holds a presence of, and says a
 * session was carried from its record of ends, of one it may list
 * no longer, so its list alone would leave such a session unasked
 * of.
 *
 * One it says runs, is parked or was carried speaks for the folder,
 * as a session carried to another machine does while no process of
 * it stands here. One it lists as anything but ended speaks for the
 * folder too, whatever it says of how that one stands: it says how
 * a session stands of its own machine's alone, so of one it lists
 * on another machine, living or parked there, it says nothing, and
 * where two realms' nodes are asked one may say ended of a session
 * the other lists as living. And one it says nothing of speaks for
 * the folder where a handover on this machine marks it as carried
 * from here and not come back: the node keeps a leaving thirty
 * days, and says nothing of one whose start on the other machine
 * wasn't marked. Any other it says ended, or says nothing of,
 * doesn't.
 *
 * A node that doesn't say which sessions it knows, or how each
 * asked of stands, wasn't read, and neither was a handover that
 * can't be: that is thrown, and keeps the folder.
 *
 * Known wrong: a session parked or carried that no record here
 * names, that has no process here, and whose id doesn't end as its
 * folder's name does, as one that moved into a folder made for
 * another, is not found by this. Nor is one carried that the node
 * lists no longer and says nothing of, where this machine keeps no
 * log of it, as one whose log went to Drive ninety days after its
 * last write, or keeps no handover of it, as one whose hypha was
 * sealed since: the node has no ask that lists the ends it keeps.
 * And a handover is a file in a hypha's scratch, which a command
 * fenced to that hypha can remove, or unsay by an arrival's record
 * written beside it (`../carry/closed-here.ts`): the folder of a
 * session only a handover keeps is then read as nobody's.
 */

import { basename } from "node:path";
import type { Standing } from "../../core/work/node-stands.ts";
import { tailOf } from "./lane.ts";

/** A session the node lists, and whether it lists it as ended, which it never does one parked. */
export interface NodeKnown {
	readonly id: string;
	readonly ended: boolean;
}

/** The node, as a pass asks it. A string in an answer's place is why it wasn't read. */
export interface NodeAsked {
	/** Every session the node lists, on whatever machine. */
	readonly knows: () => Promise<readonly NodeKnown[] | string>;
	/** How each session asked of stands, every one answered. */
	readonly says: (
		ids: readonly string[],
	) => Promise<ReadonlyMap<string, Standing> | string>;
}

/** The standings that speak for a folder. */
const SPEAKS: readonly Standing[] = ["runs", "parked", "carried"];

/** The sessions this machine names that may be a folder's own. */
export interface NamedHere {
	/** Those a record names for the folder itself. */
	readonly own: readonly string[];
	/** Those a record names with a folder under it. */
	readonly below: readonly string[];
	/** The id of every session this machine keeps a log of. */
	readonly logged: readonly string[];
	/**
	 * How a handover on this machine marks the session as carried
	 * from it and not come back, or nothing where none does; a
	 * handover that can't be read throws.
	 */
	readonly left: (id: string) => string | undefined;
}

/**
 * Why the node speaks for a session of `folder`, or nothing where it
 * speaks for none: asked of `here.own` and `here.below`, and of the
 * sessions it lists and those of `here.logged` whose ids end as the
 * folder's name does. Throws why the node, or a handover, wasn't
 * read.
 */
export async function nodeSpeaksFor(
	folder: string,
	here: NamedHere,
	node: NodeAsked,
): Promise<string | undefined> {
	const known = await node.knows();
	if (typeof known === "string") throw new Error(known);
	const tail = tailOf(basename(folder));
	const ends = (id: string) => tailOf(id) === tail;
	const living = new Set(
		known.filter((one) => !one.ended).map((one) => one.id),
	);
	const ids = [
		...new Set([
			...here.own,
			...here.below,
			...known.map((one) => one.id).filter(ends),
			...here.logged.filter(ends),
		]),
	].sort();
	if (ids.length === 0) return undefined;
	const said = await node.says(ids);
	if (typeof said === "string") throw new Error(said);
	for (const id of ids) {
		const stands = said.get(id);
		if (stands === undefined) {
			throw new Error(`the node didn't say how session ${id} stands`);
		}
		const whose = here.own.includes(id)
			? "which a record names for it"
			: here.below.includes(id)
				? "which a record names with a folder under it"
				: "whose id ends as its name does";
		if (SPEAKS.includes(stands)) {
			const how =
				stands === "runs"
					? "runs"
					: stands === "parked"
						? "is parked"
						: "was carried to another machine";
			return `the node says session ${id}, ${whose}, ${how}`;
		}
		// The node says how a session stands of its own machine's alone:
		// one it lists as living may live on another, whatever it says.
		if (living.has(id)) {
			return `the node lists session ${id}, ${whose}, as one that hasn't ended`;
		}
		if (stands !== "unknown") continue;
		const left = here.left(id);
		if (left !== undefined) {
			return `the node says nothing of session ${id}, ${whose}, and ${left}`;
		}
	}
	return undefined;
}
