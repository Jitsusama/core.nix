/**
 * When a session last did anything, as its log says, which the park
 * watch counts idle time from so that a reload doesn't start it again.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";

/**
 * When the session last did anything, as its log says: the newest
 * message on its branch. A mesh note is no message, as it stirs nothing
 * once the session runs either.
 */
export function lastMessageAt(
	ctx: Pick<ExtensionContext, "sessionManager">,
): number | undefined {
	const branch = ctx.sessionManager.getBranch?.() ?? [];
	for (let at = branch.length - 1; at >= 0; at -= 1) {
		const entry = branch[at];
		if (entry?.type !== "message") continue;
		const when = Date.parse(entry.timestamp);
		return Number.isNaN(when) ? undefined : when;
	}
	return undefined;
}
