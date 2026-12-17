/**
 * When a worker's session is told its node's worker socket can't be
 * reached, split from worker-link.ts, which holds the link.
 *
 * A node that starts again, as it does for each new build it follows,
 * takes its socket away for some seconds, and the link opens it again
 * by itself, losing nothing: what wasn't answered goes again. Told at
 * the first failed connection, every session on a machine showed two
 * entries a restart, one that the node couldn't be reached and one, six
 * seconds or a minute on, that it answered again (three restarts on one
 * cloud machine on 16 December, each in every session's log there). So
 * a session is told only once the node has stayed out of reach for
 * {@link UNREACHED_GRACE_MS}, at the failed connection that finds it
 * so, and never by a clock of its own: a node that answers at the
 * attempt the grace ends on is told of nothing.
 */

/**
 * How long a node may stay out of reach, from the first connection it
 * failed, before its session is told.
 */
export const UNREACHED_GRACE_MS = 75_000;

const SECOND_MS = 1000;

/** What a link keeps of a node it can't reach. */
export interface Unreached {
	/**
	 * A connection failed before it reached the node, with `code`: the
	 * words to tell the session now, or none while the grace runs or
	 * once it was told.
	 */
	failed(code: string): string | undefined;
	/**
	 * The node took the session's presence: whether the session was told
	 * it couldn't be reached, and so is owed the word that it was.
	 */
	reached(): boolean;
}

/** Keeps how long the node at `socket` has been out of reach. */
export function createUnreached(
	socket: string,
	graceMs: number = UNREACHED_GRACE_MS,
): Unreached {
	// When the first connection failed since the node last took a
	// presence, on a clock no change of the machine's time moves.
	let since: number | undefined;
	let told = false;
	return {
		failed(code) {
			const now = performance.now();
			since ??= now;
			if (told || now - since < graceMs) return undefined;
			told = true;
			const seconds = Math.round((now - since) / SECOND_MS);
			return `the node's worker socket at ${socket} couldn't be reached for ${seconds} s (${code}), so it keeps trying`;
		},
		reached() {
			const was = told;
			since = undefined;
			told = false;
			return was;
		},
	};
}
