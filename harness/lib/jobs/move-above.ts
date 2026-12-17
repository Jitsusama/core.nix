/**
 * A call that would hold the call it runs under, asking that one to
 * move to the background now.
 *
 * A call a script makes must answer the script, so it is never handed
 * off itself (hand-off.ts), and a long wait in one holds the session
 * through the script until the minute, when the script moves. Until
 * 17 December 2026 a sleep of ten seconds or more in such a call was
 * refused, in words that fit a call of the session's own: on one
 * machine that day five were, in four sessions, each a short pause
 * before a check, and each told to send with `background: true`, which
 * under a script runs in place. The script can move at once instead,
 * so the guard that finds the wait asks for that here, and the
 * script's call hears it for as long as its work runs.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";

/** Said on the bus by a call that would hold the one it runs under. */
const JOBS_MOVE_ABOVE = "jobs:move-above:v1";

/** What is said: who asks, why, and where a call that hears answers. */
interface MoveAsked {
	/** The asking call's id, which opens with the id of each call above. */
	readonly under: string;
	/** Why, as the moved call's answer opens: `A call it made sleeps`. */
	readonly why: string;
	/** Called, before `emit` returns, by a call above that took it. */
	readonly taken: () => void;
}

function isMoveAsked(data: unknown): data is MoveAsked {
	return (
		typeof data === "object" &&
		data !== null &&
		"under" in data &&
		typeof data.under === "string" &&
		"why" in data &&
		typeof data.why === "string" &&
		"taken" in data &&
		typeof data.taken === "function"
	);
}

/**
 * Ask the call that `under` runs beneath to move to the background now,
 * for the reason `why` words. Answers whether one took it: a call above
 * that can be handed off and whose work still runs. With none, as in a
 * run that ends with its prompts, nothing moved.
 */
export function askMoveAbove(
	bus: Pick<EventBus, "emit">,
	under: string,
	why: string,
): boolean {
	let taken = false;
	const asked: MoveAsked = {
		under,
		why,
		taken: () => {
			taken = true;
		},
	};
	bus.emit(JOBS_MOVE_ABOVE, asked);
	return taken;
}

/**
 * Hear each ask from a call under the one numbered `toolCallId`, which
 * pi numbers beneath it, and take it with `move`. Returns a disposer.
 */
export function onMoveAsked(
	bus: EventBus,
	toolCallId: string,
	move: (why: string) => void,
): () => void {
	return bus.on(JOBS_MOVE_ABOVE, (data) => {
		if (!isMoveAsked(data)) return;
		if (!data.under.startsWith(`${toolCallId}/`)) return;
		move(data.why);
		data.taken();
	});
}
