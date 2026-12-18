/**
 * What changes a request before it is kept and warmed, in the order
 * each runs: ended turns' thinking is trimmed, the last answered
 * request's end is marked, and the standing text is cut before the
 * session's folder on its first request, and on every later turn of
 * a session whose first went cut (`folder-cut.ts`), whose marker
 * takes only the room the other left. All three come
 * first of the workflow, so the summary written from the kept
 * request, and a warm, send the request as it went.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { registerFolderCut } from "./folder-cut.ts";
import { registerLastEnd } from "./last-end.ts";
import { registerThinkingTrim } from "./trim.ts";

/** Register each change to a request as it goes, in the order they run. */
export function registerAsItGoes(pi: ExtensionAPI): void {
	registerThinkingTrim(pi);
	registerLastEnd(pi);
	registerFolderCut(pi);
}
