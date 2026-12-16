/**
 * A refused ordered carry, kept in the session's log.
 */

/** One refusal as the session's log keeps it, read by no model. */
export interface RefusalKept {
	/** The machine it would have gone to, as its order named it. */
	readonly to: string;
	/** Why it was refused, on one line, credentials out of sight. */
	readonly why: string;
	/** When it was kept, as an ISO string. */
	readonly at: string;
}
