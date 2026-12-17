/**
 * The row a review held for the person's say may be shown to them
 * on: what a refusal of a post carries so a publish can lay it, and
 * what that refusal says once it is laid. The rule that decides a
 * post is `../posting.ts`; this is only what it hands on.
 */

import { choiceBidFrom } from "../../../lib/mesh/biddings.ts";

/**
 * The row a review held for the person's say may be shown to them
 * on, where a refusal names one.
 */
export interface HeldRow {
	/** Why it is held: they asked to see it first, or asked for none. */
	readonly held: "asked" | "unexpected";
	/** The change, spelled as a bidding on it is: its page, else its label. */
	readonly change: string;
	/** Who wrote the change, as its host names them. */
	readonly author: string;
	/** What the refusal says once the review is shown on the row. */
	readonly why: string;
	/** What a first read of the change says: that a publish shows it. */
	readonly read: string;
	/**
	 * When they pressed to post, where what would be posted is not what
	 * they were shown before it: the row is said again, once for that
	 * press, though it stands.
	 */
	readonly pressed?: number;
}

/**
 * What a refusal says, in the place of why nobody is read as behind
 * the session, once the review is shown to the person on a row.
 */
export const NOBODY_BID =
	"Nobody is behind this session, by what its log holds and what its node says of its start, and nothing the person bid or arranged lets this post go, so nothing is posted here yet.";

/**
 * `row` as a refusal names it, or nothing where a press on it could
 * bid nothing: a change spelled past what a bidding holds.
 */
export function rowFor(row: HeldRow): { row?: HeldRow } {
	return choiceBidFrom({ change: row.change, mode: "post" }) === undefined
		? {}
		: { row };
}
