/**
 * The cache warmer's count: each rest that outlasted the moment its
 * first warm could go out, and the warms sent in it.
 *
 * A rest runs from a run settling to whatever ends it: a run starting,
 * a compaction, a change of model or thinking level, a move in the
 * session's tree, a shutdown. It is judged once, as it ends, by
 * `lib/internal/firings/rest.ts`: held where it outlasted the latest
 * moment the first warm could go out under the lifetime the session's
 * last request asked for, fired by the warms the session's log holds
 * since that request. No timer is kept, so a session killed while it
 * rests is not counted.
 *
 * The lifetime is read from the request as it went out, as idle
 * warming reads it (`compaction-workflow/warm.ts`): the session's own
 * turns are told from a summary or a side call by pi's `context`
 * event, which comes before each of them and nothing else.
 *
 * Where a rest was not warmed, the line says what idle warming last
 * said of itself, asked over the bus `/compaction-status` asks on, so
 * a silence names its own cause: where a machine's pi asks for a
 * five-minute cache, that line reads "not warming: the request did not
 * ask for an hour's cache".
 *
 * It hurts nothing: no model is called, no entry is written to the
 * session and no message sent, no request is changed, and nothing is
 * waited on along a turn's path but at a shutdown, when the process may
 * be going. Whatever fails is dropped.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { askCompactionStatus } from "../../lib/compaction/status.ts";
import { cacheLifetimeOf } from "../../lib/internal/cache/cache-warming.ts";
import { firingsFolder, type Held } from "../../lib/internal/firings/kept.ts";
import {
	type Clocks,
	type Rest,
	restHeld,
	WARMER,
	warmsSince,
} from "../../lib/internal/firings/rest.ts";
import { countHeld } from "../../lib/internal/firings/silence.ts";
import { raiseSilence } from "./notice.ts";

/** Modes whose sessions sit idle between runs; a subagent ends with its run. */
const IDLE_MODES: ReadonlySet<string> = new Set(["tui", "rpc"]);

/** The status section idle warming's line is in, and how the line opens. */
const WORKFLOW_SECTION = "compaction-workflow";
const WARMING_LINE = "idle warming: ";

/** The session's last own request: when it went out and what cache it asked for. */
interface Asked {
	readonly at: number;
	readonly lifetimeMs: number;
}

/** The count, as far as anything outside follows it. */
export interface WarmerCount {
	/** Settles once every rest judged so far is kept; for a test to wait on. */
	counted(): Promise<void>;
}

const clocks = (): Clocks => ({ wall: Date.now(), steady: performance.now() });

/** What idle warming last said of itself, or nothing where it isn't loaded. */
function warmingSays(pi: ExtensionAPI): string | undefined {
	return askCompactionStatus(pi.events, [])
		.find((section) => section.id === WORKFLOW_SECTION)
		?.lines.find((line) => line.startsWith(WARMING_LINE))
		?.slice(WARMING_LINE.length);
}

/**
 * What a rest that ended now comes to, read while its context still
 * answers: nothing where it did not hold, or where the session can no
 * longer say what it logged.
 */
function judged(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	rest: Rest,
): Held | undefined {
	const now = clocks();
	if (!restHeld(rest, now)) return undefined;
	try {
		const fired = warmsSince(ctx.sessionManager.getEntries(), rest.requestAt);
		const why = fired > 0 ? undefined : warmingSays(pi);
		return {
			at: new Date(now.wall).toISOString(),
			mechanism: WARMER,
			fired,
			session: ctx.sessionManager.getSessionId(),
			...(why !== undefined && { why }),
		};
	} catch {
		// A context the session replaced throws on use: its rest is not
		// counted, since nothing says what was logged in it.
		return undefined;
	}
}

/** Count the cache warmer's firings; see the module comment. */
export function registerWarmerCount(pi: ExtensionAPI): WarmerCount {
	let turnPending = false;
	let asked: Asked | null = null;
	let rest: Rest | null = null;
	let keeping: Promise<void> = Promise.resolve();

	/** Judge the rest under way, if any, and keep it off the turn's path. */
	const ends = (ctx: ExtensionContext): Promise<void> => {
		const ended = rest;
		rest = null;
		const row = ended ? judged(pi, ctx, ended) : undefined;
		if (!row) return keeping;
		keeping = keeping
			.then(() => countHeld(firingsFolder(), row))
			.then((silence) => {
				if (silence) raiseSilence(silence, ctx);
			})
			// Whatever went wrong, the count is all that is lost.
			.catch(() => undefined);
		return keeping;
	};

	pi.on("context", async () => {
		turnPending = true;
		return undefined;
	});
	pi.on("before_provider_request", async (event) => {
		if (!turnPending) return;
		turnPending = false;
		const lifetimeMs = cacheLifetimeOf(event.payload);
		asked = lifetimeMs === undefined ? null : { at: Date.now(), lifetimeMs };
	});
	pi.on("agent_end", async () => {
		turnPending = false;
	});
	pi.on("agent_settled", async (_event, ctx) => {
		if (!asked || !IDLE_MODES.has(ctx.mode)) return;
		const now = clocks();
		rest = {
			requestAt: asked.at,
			lifetimeMs: asked.lifetimeMs,
			settledWall: now.wall,
			settledSteady: now.steady,
		};
	});

	// What ends a rest. None is waited on: a turn never waits for a count.
	pi.on("agent_start", async (_event, ctx) => void ends(ctx));
	pi.on("session_compact", async (_event, ctx) => void ends(ctx));
	pi.on("model_select", async (_event, ctx) => void ends(ctx));
	pi.on("thinking_level_select", async (_event, ctx) => void ends(ctx));
	pi.on("session_tree", async (_event, ctx) => void ends(ctx));
	// The process may be going, so this one is waited on.
	pi.on("session_shutdown", async (_event, ctx) => {
		await ends(ctx);
		asked = null;
	});
	pi.on("session_start", async () => {
		rest = null;
		asked = null;
	});

	return { counted: () => keeping };
}
