/**
 * The session a presence carries on from: where pi rolled a session's
 * log over into a fresh one, the fresh session is the same peer under
 * a new session id, and its presence names the one it rolled from.
 *
 * A presence is kept by session, and so is what others keep of a
 * peer, as a node keeps a cell's senses. The fresh session's peer
 * takes the old one's presence as its own and forgets it, so without
 * this nothing ties the two: a reader sees one session go and another
 * come, lets go of what it kept for the first and takes the second's
 * anew. Named here, the reader can hand the one's to the other.
 *
 * One session and never a chain: a log knows the one it rolled from
 * alone. It is said at each start on the fresh log the roll wrote,
 * whether or not the old session's presence still stands. A session
 * forked from that log says none: it lives beside the fresh one.
 */

/** What a presence says of the session it carries on from. */
export interface CarriesOn {
	/** The session whose log rolled into this one's; missing where none did. */
	readonly rolled_from?: string;
}

/**
 * The session `value` names as the one before `session`: a string,
 * not empty, and another than its own. No more of an id's shape is
 * held. Asked as a peer is made, of what its log says, and of a
 * presence read from disk.
 */
export function rolledFromSaid(value: unknown, session: unknown): CarriesOn {
	return typeof value === "string" && value !== "" && value !== session
		? { rolled_from: value }
		: {};
}
