/** What the trigger reads from a turn's answer: its cost, and how it ended. */

/** What a turn cost beyond its cache reads, from its usage, if it says. */
export function overheadOf(message: unknown): number | null {
	const usage = (
		message as { usage?: { cost?: { total?: unknown; cacheRead?: unknown } } }
	)?.usage;
	const cost = usage?.cost;
	if (typeof cost?.total !== "number") return null;
	return Math.max(
		0,
		cost.total - (typeof cost.cacheRead === "number" ? cost.cacheRead : 0),
	);
}

/**
 * Whether a turn ended without completing, by pi's outcome where it
 * gives one and by the assistant message's stop reason where it does
 * not.
 */
export function didNotComplete(event: {
	readonly message: unknown;
	readonly outcome?: string;
}): boolean {
	if (event.outcome === "error" || event.outcome === "aborted") return true;
	const stopReason = (event.message as { stopReason?: unknown })?.stopReason;
	return stopReason === "error" || stopReason === "aborted";
}

/** The tokens a turn wrote to the cache, from its usage, if it says. */
export function cacheWriteOf(message: unknown): number | null {
	const written = (message as { usage?: { cacheWrite?: unknown } })?.usage
		?.cacheWrite;
	return typeof written === "number" ? written : null;
}
