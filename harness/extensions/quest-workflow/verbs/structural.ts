/**
 * Structural verbs: reparent (single or bulk), reclassify, bulk
 * conclude/retire, and undo. Fully pi-agnostic; the implementation
 * lives in agentic-harness.core.
 */

export { reclassify } from "../../../lib/core/quest/verbs/reclassify.ts";
export {
	bulkConcludeOrRetire,
	reparent,
	undo,
} from "../../../lib/core/quest/verbs/structural.ts";
