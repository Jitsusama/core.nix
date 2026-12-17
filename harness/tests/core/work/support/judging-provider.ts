/**
 * A stand-in for a provider of trees other than git's. It imports
 * nothing that runs, so a case on fake timers that runs no git takes
 * it without real git's timeouts.
 */

import type { TreeProvider } from "../../../../lib/core/work/broker.ts";

/**
 * A provider other than git's by the name `id`, which says whether
 * its trees are spent and calls each so, cutting and removing nothing.
 */
export function providerJudging(id: string): TreeProvider {
	return {
		id,
		specificity: 10,
		appliesTo: () => false,
		ensure: async () => ({ path: "" }),
		release: async () => {},
		whyKept: async () => undefined,
	};
}
