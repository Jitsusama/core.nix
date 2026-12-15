/**
 * The steps a session's harness believes in a word that a carry
 * failed, as its presence says them and as a reader takes them.
 */

/** The failed-carry steps a session's harness believes, where it names any. */
export function stepsToSay(steps: readonly string[] | undefined): {
	carryFailedSteps?: readonly string[];
} {
	return steps && steps.length > 0 ? { carryFailedSteps: steps } : {};
}

/** The most failed-carry steps a presence is read as naming. */
const MOST_STEPS = 16;

/**
 * The failed-carry steps a presence names: its strings, each a short
 * word of letters, digits and dashes, and no field where none is.
 */
export function stepsSaid(value: unknown): { carryFailedSteps?: string[] } {
	if (!Array.isArray(value)) return {};
	const steps = value
		.filter(
			(one): one is string =>
				typeof one === "string" && /^[a-z0-9-]{1,32}$/.test(one),
		)
		.slice(0, MOST_STEPS);
	return steps.length > 0 ? { carryFailedSteps: steps } : {};
}
