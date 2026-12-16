/**
 * The terminal window a presence names, so the desktop can find the
 * window a session runs in: read from disk only where it has a
 * handle's shape, since a reader hands it to the terminal's driver as
 * it stands.
 */

import type { TerminalSessionHandle } from "../terminal/index.ts";

/** Whether a value read from a presence file is a terminal handle. */
function isTerminalHandle(value: unknown): value is TerminalSessionHandle {
	if (typeof value !== "object" || value === null) return false;
	const one = value as Record<string, unknown>;
	return (
		typeof one.driverId === "string" &&
		typeof one.kind === "string" &&
		typeof one.hostId === "string" &&
		typeof one.value === "string" &&
		(one.scope === undefined || typeof one.scope === "string")
	);
}

/** The terminal a presence read from disk names, or nothing where it is no handle. */
export function terminalSaid(value: unknown): {
	terminal?: TerminalSessionHandle;
} {
	return isTerminalHandle(value) ? { terminal: value } : {};
}
