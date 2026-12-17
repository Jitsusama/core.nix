/**
 * That a session's quest spent past a bar with nothing of it on a
 * machine the person works at, said on pi's bus so whoever keeps the
 * session's peer tells the quest's own web, and the sayer imports
 * none of the extension that does.
 *
 * The line is worded where the spend and the merges are read
 * (lib/mesh/past-the-bar.ts) and said here once, as its bar is first
 * crossed. It names its session, since a host carries many
 * conversations and only the one whose quest it is tells its web.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";

/** Said on the bus; the payload is a {@link PastBar}. */
export const SESSION_PAST_BAR = "session:past-bar:v1";

/** A quest's line, and the session on it that read it. */
export interface PastBar {
	readonly session: string;
	readonly quest: string;
	/** The line, whole, as lib/mesh/past-the-bar.ts words it. */
	readonly said: string;
}

/** Whether a payload is a {@link PastBar}. */
function isPastBar(data: unknown): data is PastBar {
	return (
		typeof data === "object" &&
		data !== null &&
		"session" in data &&
		typeof data.session === "string" &&
		"quest" in data &&
		typeof data.quest === "string" &&
		"said" in data &&
		typeof data.said === "string"
	);
}

/** Say on `bus` that `past`'s quest is past a bar with nothing live. */
export function sayPastBar(bus: Pick<EventBus, "emit">, past: PastBar): void {
	bus.emit(SESSION_PAST_BAR, past);
}

/** Hear each quest said past a bar on `bus`; answers how to stop. */
export function onPastBar(
	bus: Pick<EventBus, "on">,
	listener: (past: PastBar) => void,
): () => void {
	return bus.on(SESSION_PAST_BAR, (data) => {
		if (isPastBar(data)) listener(data);
	});
}
