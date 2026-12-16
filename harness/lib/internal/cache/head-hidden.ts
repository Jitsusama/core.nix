/**
 * The declarations a session's requests leave out.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/** The session entry that keeps the names a session's head left out. */
export const HIDDEN_ENTRY = "head-hidden";

/** The names `owner` hides: the code's own, read from no session yet. */
export function hiddenAtHead(
	_pi: Pick<ExtensionAPI, "on" | "appendEntry">,
	_owner: string,
	names: readonly string[],
): () => string[] {
	return () => [...names];
}
