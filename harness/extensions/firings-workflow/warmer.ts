/**
 * The cache warmer's count: each rest still going when a warm of its
 * cache should have been sent, and the warms sent in it.
 *
 * A rest runs from a run settling to whatever ends it: a run starting,
 * a compaction, a change of model or thinking level, a move in the
 * session's tree, a shutdown. As it begins, one timer is set for the
 * moment it comes to hold (`lib/internal/firings/rest.ts`): a little
 * after a warm falls due under the lifetime the session's last request
 * asked for. Where that timer runs on time the rest holds; where the
 * machine slept past it, or the rest ended first, it does not. The
 * timer keeps no process alive and does nothing but note that it ran
 * and what idle warming said of itself just then.
 *
 * A rest that holds is kept once, as it ends, with the warms the
 * session's log holds since that request. A session killed while it
 * rests is not counted. A reload ends no rest: idle warming carries on
 * across one, so the rest is carried in memory, in a cell of the
 * session's own, to the reloaded extension.
 *
 * The lifetime is read from the request as it went out, as idle
 * warming reads it (`compaction-workflow/warm.ts`): the session's own
 * turns are told from a summary or a side call by pi's `context`
 * event, which comes before each of them and nothing else.
 *
 * Where a rest was not warmed, the line says what idle warming said of
 * itself, asked over the bus `/compaction-status` asks on: as the warm
 * fell due, and as the rest ended where it said something else by
 * then, since what ended the rest also stops whatever warming was
 * under way. So a silence names its own cause: where a machine's pi
 * asks for a five-minute cache, that line reads "not warming: the
 * request did not ask for an hour's cache".
 *
 * It hurts nothing: no model is called, no entry is written to the
 * session and no message sent, no request is changed, all it says on
 * the bus is that ask, and nothing is waited on along a turn's path
 * but at a shutdown, when the process may be going. Whatever fails is
 * dropped.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { askCompactionStatus } from "../../lib/compaction/status.ts";
import { sessionCell } from "../../lib/core/session/index.ts";
import { cacheLifetimeOf } from "../../lib/internal/cache/cache-warming.ts";
import { firingsFolder, type Held } from "../../lib/internal/firings/kept.ts";
import {
	ranOnTime,
	restDueAt,
	WARMER,
	warmsSince,
} from "../../lib/internal/firings/rest.ts";
import {
	countHeld,
	silenceUntold,
} from "../../lib/internal/firings/silence.ts";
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

/** A rest under way, as a reload carries it. */
interface Rest {
	/** When the session's last request went out, by the wall clock. */
	readonly requestAt: number;
	/** How long the cache entry that request asked for lives. */
	readonly lifetimeMs: number;
	/** When the rest comes to hold, by the wall clock. */
	readonly dueAt: number;
	/** Whether it has: its timer ran, and on time. */
	held: boolean;
	/** What idle warming said of itself as it came to hold. */
	said?: string;
}

/** The count, as far as anything outside follows it. */
export interface WarmerCount {
	/** Settles once every rest judged so far is kept; for a test to wait on. */
	counted(): Promise<void>;
}

/** A rest as a reload carries it, with the session it is the rest of. */
interface Carried {
	readonly session: string;
	readonly rest: Rest;
}

/**
 * The rest a reloading session carries. A reload evaluates this module
 * afresh, so it is kept in the session's own cell, and taken once.
 */
const carried = (session: string) =>
	sessionCell<Carried>("agentic-harness.pi/firings-rest-carried", session);

/** What idle warming last said of itself, or nothing where it isn't loaded. */
function warmingSays(pi: ExtensionAPI): string | undefined {
	return askCompactionStatus(pi.events, [])
		.find((section) => section.id === WORKFLOW_SECTION)
		?.lines.find((line) => line.startsWith(WARMING_LINE))
		?.slice(WARMING_LINE.length);
}

/** What was said as the warm fell due, and after where that differs. */
function bothSaid(
	due: string | undefined,
	after: string | undefined,
): string | undefined {
	if (due === undefined || after === undefined || due === after) {
		return after ?? due;
	}
	return `${due}; then ${after}`;
}

/** The session's id, or nothing from a context that can no longer say. */
function sessionIdOf(ctx: ExtensionContext): string | undefined {
	try {
		return ctx.sessionManager.getSessionId();
	} catch {
		// A context the session replaced throws on use; it carries nothing.
		return undefined;
	}
}

/**
 * What a rest that held and ended now comes to, read while its context
 * still answers: nothing where the session can no longer say what it
 * logged.
 */
function judged(
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	rest: Rest,
): Held | undefined {
	try {
		const fired = warmsSince(ctx.sessionManager.getEntries(), rest.requestAt);
		const why = fired > 0 ? undefined : bothSaid(rest.said, warmingSays(pi));
		return {
			at: new Date().toISOString(),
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
	let timer: ReturnType<typeof setTimeout> | undefined;
	let keeping: Promise<void> = Promise.resolve();

	/** Leave off the rest under way, answering it. */
	const left = (): Rest | null => {
		const was = rest;
		rest = null;
		if (timer !== undefined) clearTimeout(timer);
		timer = undefined;
		return was;
	};

	/** Take up `watched` as the rest under way, to hold once its time comes. */
	const watch = (watched: Rest) => {
		left();
		rest = watched;
		if (watched.held) return;
		timer = setTimeout(
			() => {
				timer = undefined;
				if (rest !== watched) return;
				try {
					if (!ranOnTime(watched.dueAt, watched.lifetimeMs, Date.now())) {
						rest = null;
						return;
					}
					watched.held = true;
					watched.said = warmingSays(pi);
				} catch {
					// A timer's throw would end the process: whatever a
					// listener on the bus did, the rest still holds.
				}
			},
			Math.max(0, watched.dueAt - Date.now()),
		);
		timer.unref?.();
	};

	/** Judge the rest under way, if it held, and keep it off the turn's path. */
	const ends = (ctx: ExtensionContext): Promise<void> => {
		const ended = left();
		const row = ended?.held ? judged(pi, ctx, ended) : undefined;
		if (!row) return keeping;
		const folder = firingsFolder();
		keeping = keeping
			.then(() => countHeld(folder, row))
			.then(async (silence) => {
				if (!silence) return;
				if (!(await raiseSilence(silence, ctx))) {
					await silenceUntold(folder, silence.mechanism);
				}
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
		left();
		if (!asked || !IDLE_MODES.has(ctx.mode)) return;
		const dueAt = restDueAt(asked.at, asked.lifetimeMs, Date.now());
		if (dueAt === undefined) return;
		watch({
			requestAt: asked.at,
			lifetimeMs: asked.lifetimeMs,
			dueAt,
			held: false,
		});
	});

	// What ends a rest. None is waited on: a turn never waits for a count.
	pi.on("agent_start", async (_event, ctx) => void ends(ctx));
	pi.on("session_compact", async (_event, ctx) => void ends(ctx));
	pi.on("model_select", async (_event, ctx) => void ends(ctx));
	pi.on("thinking_level_select", async (_event, ctx) => void ends(ctx));
	pi.on("session_tree", async (_event, ctx) => void ends(ctx));
	pi.on("session_shutdown", async (event, ctx) => {
		const id = sessionIdOf(ctx);
		if (id !== undefined) carried(id).clear();
		if (event.reason === "reload") {
			// The session rests on: its rest goes to the reloaded extension.
			const going = left();
			if (id !== undefined && going) {
				carried(id).set({ session: id, rest: going });
			}
		} else {
			// The process may be going, so this one is waited on.
			await ends(ctx);
		}
		asked = null;
	});
	pi.on("session_start", async (event, ctx) => {
		left();
		asked = null;
		const id = sessionIdOf(ctx);
		if (id === undefined) return;
		const going = carried(id).get();
		carried(id).clear();
		if (event.reason !== "reload" || going?.session !== id) return;
		asked = { at: going.rest.requestAt, lifetimeMs: going.rest.lifetimeMs };
		watch(going.rest);
	});

	return { counted: () => keeping };
}
