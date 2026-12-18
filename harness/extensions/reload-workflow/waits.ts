/**
 * What a follower waits on that is not its own session's: a move
 * taken as it asked, and the first session on its machine to take
 * the version its install has now.
 */

import type { SessionContext } from "../../lib/core/session/index.ts";
import { standingTo } from "../../lib/internal/reload/first-back.ts";
import type { FollowState } from "../../lib/internal/session/code.ts";
import { versionOf } from "./says-first.ts";

/** Its reason for a move taken while git was asked what came in. */
export const MOVE_TAKEN_AS_ASKED = "a move waits, taken as git was asked";

/** Why the follower left a host's reload, which a move taken as the run ended held off. */
export const MOVE_TOOK_HOSTS = "a move waits, taken as the run ended";

/** Its reason for waiting on the session that went first. */
export const WAITS_ON_FIRST =
	"another session on this machine went first onto what its install has now, and this one reloads once that one has come back";

/**
 * Its reason for keeping the code it runs: the first to go did not
 * come back, for `why`.
 */
export function firstNotBack(why: string): string {
	return `the first session on this machine to reload onto what its install has now did not come back (${why}), so this one keeps the code it runs until that one comes back or its install has another version; /harness reload in its window reloads it all the same`;
}

/** How a follower says once why it isn't reloading (follow.ts `sayWhy`). */
type SayWhy = (
	reason: string,
	data?: Record<string, unknown>,
	state?: FollowState | null,
) => void;

/**
 * Whether `session`'s follower leaves its reload for now, asked each
 * time it would ask for one: another session went first onto what
 * its install has now and has not come back, so this one waits, or
 * the first did not come back, so this one stays
 * (lib/internal/reload/first-back.ts). It says which once, with the
 * first's session, and reads only: the first is whoever calls pi's
 * reload first (says-first.ts), and both read the version as `ctx`'s
 * live runtime names it, so neither waits on a word the other never
 * writes.
 */
export function behindFirst(
	ctx: SessionContext,
	session: string,
	sayWhy: SayWhy,
): () => boolean {
	return () => {
		const standing = standingTo(versionOf(ctx), session);
		if (standing.is === "wait") {
			sayWhy(WAITS_ON_FIRST, { first: standing.first.session });
			return true;
		}
		if (standing.is === "stay") {
			sayWhy(
				firstNotBack(standing.why),
				{ first: standing.first.session, went: standing.first.went },
				"cannot",
			);
			return true;
		}
		return false;
	};
}
