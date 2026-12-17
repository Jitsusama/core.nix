/**
 * A live session warms the caches of its parked neighbours: sessions
 * on this machine that no pi host runs and that hold no process, whose
 * hour's cache entry nothing else would keep.
 *
 * A session writes its warming's carry as it parks
 * (lib/internal/cache/warming-carry.ts). A pi host warms the carries of
 * its own conversations (host/engine/parked-warming.ts); one written by
 * a session under no host says the budget it drew on and bears the
 * time its entry was last refreshed. Every such live session looks at
 * the folder each 45 seconds, and where a carry of its own budget
 * falls due, 54 minutes after that time, it sends the carry's request
 * again with a one-token cap through its own model runtime, as the
 * parked session would have: the same endpoint and key, so the same
 * cache. The warm is kept for the parked session's next start to
 * record in its own log, and the carry is written again with the
 * warm's time, so the next falls due from it, up to the same count
 * the session's own warming keeps (`MAX_IDLE_WARMS`).
 *
 * Any number of sessions look, and one sends: each takes a claim file
 * named for the carry, its time and the budget before it reads the
 * carry, and only the one that made the file goes on. A send that
 * failed on the way gives its claim back for the next look, of any
 * session, while the entry can still be warm. A carry that can't be
 * warmed keeps its claim, so nobody reads it again.
 *
 * It warms only a session its marker says is parked, so one its person
 * quit is left to lapse, and stops for a carry whose session woke
 * while the warm was out: that session took the carry as it started,
 * and nothing is written in its place. No warm goes while a call is
 * on, as with a session's own (lib/internal/cache/calls.ts).
 *
 * Each look also says this session looks (lib/internal/cache/neighbours.ts),
 * which is what lets the idle clock park a neighbour that keeps its
 * cache warm. A conversation a pi host runs doesn't look.
 *
 * A warm that wrote the prompt again found no entry to read. That
 * ends the carry's warming, as it does a session's own, and it may
 * mean this session's key reads another cache than its neighbours'
 * for all the budget's name says. So the session stands down for an
 * hour: it takes its word back, and the idle clock holds its
 * neighbours awake again unless another still looks. It says the miss
 * as well, and three said within an hour stand every session of the
 * budget down (lib/internal/cache/neighbours.ts), so keys that read
 * no common cache cost a few misses an hour rather than one a session.
 */

import { mkdir, open, readdir, rm, stat } from "node:fs/promises";
import { join } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { budgetDrawnOn } from "../../lib/budget/record.ts";
import { hosted } from "../../lib/core/session/index.ts";
import {
	cacheLifetimeOf,
	LONG_CACHE_LIFETIME_MS,
	MAX_IDLE_WARMS,
	prefixMissed,
	replayable,
	warmDeadline,
	warmingDelayMs,
	warmingPayload,
} from "../../lib/internal/cache/cache-warming.ts";
import { callIsOn } from "../../lib/internal/cache/calls.ts";
import {
	budgetName,
	NEIGHBOUR_LOOK_MS,
	STAND_DOWN_MS,
	saysMissed,
	saysNeighbour,
	stoodDown,
	sweepNeighbours,
	unsaysNeighbour,
} from "../../lib/internal/cache/neighbours.ts";
import {
	addPendingWarmOff,
	CARRY_SUFFIX,
	nameFor,
	pendingWarmsDir,
	readWarmingCarryOff,
	type WarmingCarry,
	warmingCarryDir,
	writeWarmingCarryOff,
} from "../../lib/internal/cache/warming-carry.ts";
import { isStaleContext } from "../../lib/internal/errors/stale.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { isParked } from "../../lib/internal/session/park.ts";
import { keepingRequests } from "./kept-request.ts";
import { IDLE_MODES, warmingSwitchedOn } from "./warm.ts";

/** A claim nobody's carry answers to any more is swept after this. */
const CLAIM_KEPT_MS = 2 * 60 * 60_000;

/** What a neighbour's warm cost, as the spend ledger reads a side call. */
interface WarmReply {
	readonly provider: string;
	readonly model: string;
	readonly responseModel?: string;
	readonly usage: { readonly cacheWrite: number };
}

/** How a neighbour's warm went; `again` where another try could go better. */
export type NeighbourSent =
	| { readonly ok: true; readonly message: WarmReply }
	| { readonly ok: false; readonly reason: string; readonly again: boolean };

/** What one look at the parked neighbours' carries works from. */
export interface NeighbourLook {
	/** The session looking, which never warms its own carry. */
	readonly session: string;
	/** The budget it draws on, null for the machine's default. */
	readonly drawsOn: string | null;
	readonly carries: string;
	readonly pending: string;
	readonly claims: string;
	readonly parked: (session: string) => boolean;
	readonly send: (carry: WarmingCarry) => Promise<NeighbourSent>;
	readonly enabled: () => Promise<boolean>;
	readonly callOn: () => Promise<boolean>;
	/** A warm it sent wrote the prompt again: it found no entry to read. */
	readonly missed?: () => void;
	readonly now?: () => number;
}

/** Where the claims on carries' warms are kept. */
export function claimsDir(): string {
	return join(stateDir("compaction-workflow"), "warming-claims");
}

/** When a file was last written, or nothing where it is gone. */
async function writtenAt(file: string): Promise<number | undefined> {
	try {
		return (await stat(file)).mtimeMs;
	} catch {
		// Gone: its session started and took it.
		return undefined;
	}
}

/** Make `file`, and say whether this call was the one that made it. */
async function claimed(file: string): Promise<boolean> {
	try {
		await (await open(file, "wx")).close();
		return true;
	} catch {
		// There already: another session sends this warm, or one did.
		return false;
	}
}

/**
 * Look once at the carries under `look.carries` and send each warm
 * that is due, of this budget and claimed by nobody else. Answers how
 * many it sent.
 */
export async function warmNeighbours(look: NeighbourLook): Promise<number> {
	const now = look.now ?? Date.now;
	const delayMs = warmingDelayMs(LONG_CACHE_LIFETIME_MS);
	if (delayMs === undefined || !(await look.enabled())) return 0;
	let names: string[];
	try {
		names = await readdir(look.carries);
	} catch {
		// No session here has parked yet, so there is nothing to warm.
		return 0;
	}
	const own = `${nameFor(look.session)}${CARRY_SUFFIX}`;
	let sent = 0;
	let missed = false;
	const heard: NeighbourLook = {
		...look,
		missed: () => {
			missed = true;
			look.missed?.();
		},
	};
	for (const name of names) {
		if (!name.endsWith(CARRY_SUFFIX) || name === own) continue;
		const file = join(look.carries, name);
		const at = await writtenAt(file);
		if (at === undefined) continue;
		const dueAt = at + delayMs;
		if (now() < dueAt) continue;
		if (now() > warmDeadline(dueAt, LONG_CACHE_LIFETIME_MS)) continue;
		const session = name.slice(0, -CARRY_SUFFIX.length);
		if (!look.parked(session)) continue;
		// A warm sends a whole conversation up the line a call needs.
		if (await look.callOn()) return sent;
		const claim = join(
			look.claims,
			`${name}.${Math.floor(at)}.${budgetName(look.drawsOn)}`,
		);
		await mkdir(look.claims, { recursive: true });
		if (!(await claimed(claim))) continue;
		if (await warmOne(heard, { session, file, at, claim }, now)) sent += 1;
		// Its key may read no neighbour's cache: it sends no more this look.
		if (missed) return sent;
	}
	return sent;
}

/** Send one claimed carry's warm and keep what it did; whether it went. */
async function warmOne(
	look: NeighbourLook,
	due: {
		readonly session: string;
		readonly file: string;
		readonly at: number;
		readonly claim: string;
	},
	now: () => number,
): Promise<boolean> {
	const carry = await readWarmingCarryOff(look.carries, due.session).catch(
		() => null,
	);
	// One a host warms on, one of another budget, one with its warms
	// done or with no hour's cache: not this session's, and its claim
	// stays so nobody of this budget reads it again.
	if (
		!carry ||
		carry.drawsOn !== look.drawsOn ||
		carry.warms >= MAX_IDLE_WARMS ||
		cacheLifetimeOf(carry.payload) !== LONG_CACHE_LIFETIME_MS
	)
		return false;
	const sentAt = now();
	const reply = await look.send(carry);
	if (!reply.ok) {
		if (reply.again) await rm(due.claim, { force: true });
		return false;
	}
	const missed = prefixMissed(reply.message.usage);
	if (missed) look.missed?.();
	// Kept before the carry, since it was paid for whatever follows.
	await addPendingWarmOff(look.pending, carry.sessionId, {
		provider: reply.message.provider,
		model: reply.message.responseModel ?? reply.message.model,
		usage: reply.message.usage,
		warm: carry.warms + 1,
		sinceRequestMs: sentAt - carry.at,
		sentAt,
		parked: true,
		byNeighbour: look.session,
	});
	// Its session woke while the warm was out and took the carry, or
	// parked again and wrote another: the carry is that session's.
	if ((await writtenAt(due.file)) !== due.at || !look.parked(due.session))
		return true;
	await writeWarmingCarryOff(look.carries, {
		...carry,
		refreshedAt: sentAt,
		warms: missed ? MAX_IDLE_WARMS : carry.warms + 1,
	});
	return true;
}

/** Remove claims on warms long since due, whoever made them. */
export async function sweepClaims(
	dir: string = claimsDir(),
	now: number = Date.now(),
): Promise<void> {
	let names: string[];
	try {
		names = await readdir(dir);
	} catch {
		// No warm has been claimed yet, so there is nothing to sweep.
		return;
	}
	for (const name of names) {
		const file = join(dir, name);
		const at = await writtenAt(file);
		if (at !== undefined && now - at > CLAIM_KEPT_MS)
			await rm(file, { force: true });
	}
}

/**
 * Send a neighbour's carry again with a one-token cap through this
 * session's own model runtime, which resolves the model's endpoint
 * and key as this session's turns do.
 */
async function sendThrough(
	ctx: ExtensionContext,
	carry: WarmingCarry,
): Promise<NeighbourSent> {
	try {
		const model = ctx.modelRegistry.find(carry.provider, carry.modelId);
		if (!model) {
			const reason = `no model ${carry.provider}/${carry.modelId}`;
			return { ok: false, reason, again: false };
		}
		const replay = replayable(carry.payload, model.api);
		if (!replay.ok) return { ...replay, again: false };
		const message = await ctx.modelRegistry
			.streamSimple(
				model,
				{ messages: [] },
				{
					headers: carry.headers,
					sessionId: carry.sessionId,
					maxTokens: 1,
					maxRetries: 0,
					onPayload: () => warmingPayload(carry.payload),
				},
			)
			.result();
		if (message.stopReason === "error" || message.stopReason === "aborted") {
			const reason = message.errorMessage ?? message.stopReason;
			return { ok: false, reason, again: true };
		}
		return { ok: true, message };
	} catch (error) {
		const reason = error instanceof Error ? error.message : String(error);
		return { ok: false, reason, again: !isStaleContext(error) };
	}
}

/** The id of the session `ctx` belongs to, or nothing once it is replaced. */
function sessionOf(ctx: ExtensionContext): string | undefined {
	try {
		return ctx.sessionManager.getSessionId();
	} catch {
		// A context the session replaced throws on use; it names nothing.
		return undefined;
	}
}

/**
 * Have this session look for parked neighbours to warm for as long as
 * it lives, unless a pi host runs it or it ends with its run.
 */
export function registerNeighbourWarming(pi: ExtensionAPI): void {
	let timer: ReturnType<typeof setInterval> | undefined;
	let looking = false;
	let looks = 0;
	let said: { session: string; drawsOn: string | null } | undefined;
	let standsDownUntil = 0;

	const unsay = () => {
		if (said) unsaysNeighbour(said.session, said.drawsOn);
		said = undefined;
	};

	const stop = (gone: boolean) => {
		if (timer !== undefined) clearInterval(timer);
		timer = undefined;
		if (gone) unsay();
	};

	const look = async (ctx: ExtensionContext) => {
		const session = sessionOf(ctx);
		if (session === undefined || looking) return;
		if (Date.now() < standsDownUntil) return;
		looking = true;
		try {
			const drawsOn = budgetDrawnOn(process.env);
			const enabled = async () =>
				keepingRequests() && (await warmingSwitchedOn());
			// Stopped while it asked: a look under way says nothing after.
			if (!(await enabled()) || timer === undefined) return;
			if (stoodDown(drawsOn)) {
				unsay();
				return;
			}
			said = { session, drawsOn };
			saysNeighbour(session, drawsOn);
			looks += 1;
			// Once in eighty looks, about an hour, what others left behind goes.
			if (looks % 80 === 1) {
				sweepNeighbours(drawsOn);
				await sweepClaims();
			}
			await warmNeighbours({
				session,
				drawsOn,
				carries: warmingCarryDir(),
				pending: pendingWarmsDir(),
				claims: claimsDir(),
				parked: (other) => isParked(other),
				send: (carry) => sendThrough(ctx, carry),
				enabled,
				callOn: () => callIsOn(),
				missed: () => {
					standsDownUntil = Date.now() + STAND_DOWN_MS;
					saysMissed(session, drawsOn);
					unsay();
				},
			});
		} catch {
			// A look that broke costs a neighbour at most a dearer wake, and
			// a rejection from a timer would take pi down.
		} finally {
			looking = false;
		}
	};

	pi.on("session_start", async (_event, ctx) => {
		stop(false);
		if (hosted() || !IDLE_MODES.has(ctx.mode)) return;
		timer = setInterval(() => void look(ctx), NEIGHBOUR_LOOK_MS);
		timer.unref?.();
		void look(ctx);
	});
	pi.on("session_shutdown", async (event) => {
		// A reload starts looking again within the second, so its word stays.
		stop(event.reason !== "reload");
	});
}
