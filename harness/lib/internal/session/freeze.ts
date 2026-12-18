/**
 * What a session says on pi's bus around being frozen in place of
 * quitting to park, and how an extension lives through it.
 *
 * On a room a parked session asks its node to freeze it where it
 * stands (lib/mesh/own-freeze.ts). A frozen program is a parked one
 * kept warm, never a third state: its node ends it at any instant, for
 * memory or a harness laid, and the wake after that is a cold start
 * that must find all a quit would have left. So everything a park's
 * quit writes is written before the ask, and no `session_shutdown`
 * runs, since the process may run again.
 *
 * {@link SESSION_FREEZING} is said once the park's marker and presence
 * are written and before the node is asked. Whoever writes something
 * at `session_shutdown` that a start after a park reads writes it now,
 * by the function its shutdown calls, and hands what it waits on to
 * `before`: the freeze waits for all of it, and one that fails or
 * outlasts its bound falls to the quit, where the shutdown writes it.
 *
 * {@link SESSION_THAWED} is said as the same process runs again, its
 * environment and pid as at its first start. Whoever took something up
 * at a start after a park takes it up now, by the function its start
 * calls. The park watch then starts as at any start, which finds the
 * marker and says the session woke ({@link SESSION_WOKEN} in park.ts).
 *
 * {@link acrossFreeze} is the one way an extension joins both, so that
 * what runs is the very function its own handlers run and never a copy.
 * It hears for as long as the runtime that joined does: pi's bus
 * outlives a reload, whose next runtime joins for itself.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";

/** Said before a session asks its node to freeze it. */
export const SESSION_FREEZING = "session:freezing:v1";

/** Said as a frozen session runs again. */
export const SESSION_THAWED = "session:thawed:v1";

/** What {@link SESSION_FREEZING} carries. */
export interface Freezing {
	readonly session: string;
	readonly ctx: ExtensionContext;
	/** What the freeze waits on: each write a quit would have made. */
	readonly before: Promise<unknown>[];
}

/** What {@link SESSION_THAWED} carries. */
export interface Thawed {
	readonly session: string;
	readonly ctx: ExtensionContext;
	/** How long it stood frozen, as its own clock read it. */
	readonly frozenMs: number;
	/** What the thaw waits on before the park watch starts again. */
	readonly after: Promise<unknown>[];
}

function carries(data: unknown): data is { session: string; ctx: object } {
	return (
		typeof data === "object" &&
		data !== null &&
		"session" in data &&
		typeof data.session === "string" &&
		"ctx" in data &&
		typeof data.ctx === "object" &&
		data.ctx !== null
	);
}

/** Whether `data` is what {@link SESSION_FREEZING} carries. */
export function isFreezing(data: unknown): data is Freezing {
	return carries(data) && "before" in data && Array.isArray(data.before);
}

/** Whether `data` is what {@link SESSION_THAWED} carries. */
export function isThawed(data: unknown): data is Thawed {
	return (
		carries(data) &&
		"after" in data &&
		Array.isArray(data.after) &&
		"frozenMs" in data &&
		typeof data.frozenMs === "number"
	);
}

/**
 * What `step` comes to, begun now, in the order the bus calls its
 * listeners: a step that throws at once is a promise that rejects.
 */
function settled(step: () => unknown): Promise<unknown> {
	try {
		return Promise.resolve(step());
	} catch (error) {
		return Promise.reject(error);
	}
}

/** The part of pi's bus a freeze is heard on. */
export interface FreezeBus {
	on(channel: string, handler: (data: unknown) => void): () => void;
}

/** The part of pi an extension joins a freeze through. */
export interface Freezable {
	/** Its bus; a pi from before it had one says no freeze. */
	readonly events?: FreezeBus;
	on(name: "session_shutdown", handler: () => void): void;
}

/** What an extension does on either side of a freeze. */
export interface AcrossFreeze {
	/**
	 * Before the node is asked: what its `session_shutdown` writes that
	 * a start after a park reads, by the function that handler calls.
	 */
	readonly end?: (ctx: ExtensionContext, freezing: Freezing) => unknown;
	/**
	 * As it runs again: what its `session_start` takes up after a park,
	 * by the function that handler calls.
	 */
	readonly start?: (ctx: ExtensionContext, thawed: Thawed) => unknown;
}

/**
 * Have `part` run on either side of a freeze of `pi`'s session, until
 * that session's runtime ends: a reload's next one joins for itself,
 * and one left hearing would write for a runtime that is gone. What
 * either does is waited on, and what it throws is the freeze's or the
 * thaw's to hear, never the bus's. Answers how to stop hearing sooner.
 */
export function acrossFreeze(pi: Freezable, part: AcrossFreeze): () => void {
	const bus = pi.events;
	// A pi with no bus says no freeze, so nothing is heard.
	if (bus === undefined) return () => undefined;
	const unfreezing = bus.on(SESSION_FREEZING, (data) => {
		if (!isFreezing(data) || part.end === undefined) return;
		const { end } = part;
		data.before.push(settled(() => end(data.ctx, data)));
	});
	const unthawed = bus.on(SESSION_THAWED, (data) => {
		if (!isThawed(data) || part.start === undefined) return;
		const { start } = part;
		data.after.push(settled(() => start(data.ctx, data)));
	});
	const stop = () => {
		unfreezing();
		unthawed();
	};
	pi.on("session_shutdown", stop);
	return stop;
}
