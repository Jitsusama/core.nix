/**
 * Firings Workflow Extension
 *
 * Has each harness mechanism count its own firings beside the times its
 * condition held, in one file for the machine, so a mechanism that
 * silently stops running is seen the day it stops: zero firings against
 * a condition that held raises one notice.
 *
 * The mechanisms counted: the cache warmer (`warmer.ts`).
 *
 * It only listens. It registers no tool and no command, adds nothing
 * to any prompt, writes no session entry, sends no message and calls
 * no model.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { registerWarmerCount } from "./warmer.ts";

export default function firingsWorkflow(pi: ExtensionAPI) {
	registerWarmerCount(pi);
}
