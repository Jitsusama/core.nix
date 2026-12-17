/**
 * Firings Workflow Extension
 *
 * Counts how often a harness mechanism fired beside the times its
 * condition held, in one file for the machine, so a mechanism that
 * silently stops running shows as a zero: no firing against a
 * condition that held three times in a day raises one notice.
 *
 * The mechanisms counted: the cache warmer (`warmer.ts`), the
 * compaction classifier (`classifier.ts`), and the judge and the need
 * of a line the person typed (`line-need.ts`).
 *
 * It registers no tool and no command, adds nothing to any prompt,
 * writes no session entry, sends no message and calls no model. It
 * listens to pi's events, sets one timer a rest, and asks idle
 * warming's status on the bus.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { registerClassifierCount } from "./classifier.ts";
import { registerLineNeedCount } from "./line-need.ts";
import { registerWarmerCount } from "./warmer.ts";

export default function firingsWorkflow(pi: ExtensionAPI) {
	registerWarmerCount(pi);
	registerClassifierCount(pi);
	registerLineNeedCount(pi);
}
