/**
 * A comment or a review typed in the shell, on a change the person
 * did not write. Nothing is refused yet: the cases that want it
 * stand first.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

/** Refuse a `gh pr comment` or `gh pr review` typed as a bash command. */
export function refuseShellPosts(pi: ExtensionAPI): void {
	pi.on("tool_call", async () => undefined);
}
