/**
 * A carry that lands its session parked takes the session's warming
 * from its pi (lib/internal/cache/taken-carry.ts): what is handed over
 * is what the shutdown would have written, naming the budget the
 * session draws on, the shutdown that follows writes nothing unless
 * the carry says the warming never went, and a carry that fails gives
 * the warming back.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../lib/internal/cache/calls.ts", async (original) => ({
	...(await original<object>()),
	callIsOn: async () => false,
}));

const { registerIdleWarming } = await import(
	"../../../extensions/compaction-workflow/warm.ts"
);
const { installHost } = await import("../../../lib/core/session/index.ts");
const { MAX_IDLE_WARMS } = await import(
	"../../../lib/internal/cache/cache-warming.ts"
);
const { keepsWarm } = await import("../../../lib/internal/cache/kept-warm.ts");
const { takeWarming } = await import(
	"../../../lib/internal/cache/taken-carry.ts"
);
const { readWarmingCarry, takeWarmingCarry, warmingCarryDir } = await import(
	"../../../lib/internal/cache/warming-carry.ts"
);

const WARM_AT = 54 * 60_000;
const OSPREY = "01a27d63-0000-7000-8000-000000osprey";
const hourly = { type: "ephemeral", ttl: "1h" };
const request = {
	model: "claude-opus-5-5",
	max_tokens: 128_000,
	stream: true,
	thinking: { type: "adaptive" },
	system: [{ type: "text", text: "You are pi.", cache_control: hourly }],
	messages: [{ role: "user", content: "go" }],
};

/** A session that has sent one request and settled, its warming begun. */
async function settled() {
	const on = new Map<string, (event: unknown, ctx: unknown) => unknown>();
	const heard = new Map<string, (data: unknown) => void>();
	const pi = {
		on: (name: string, handler: (event: unknown, ctx: unknown) => unknown) =>
			on.set(name, handler),
		appendEntry: () => {},
		events: {
			on: (channel: string, handler: (data: unknown) => void) => {
				heard.set(channel, handler);
				return () => heard.delete(channel);
			},
			emit: (channel: string, data: unknown) => heard.get(channel)?.(data),
		},
	};
	const model = { id: request.model, api: "anthropic-messages", provider: "a" };
	const usage = { input: 3, output: 1, cacheRead: 9, cacheWrite: 0 };
	const ctx = {
		mode: "tui",
		model,
		isIdle: () => true,
		hasPendingMessages: () => false,
		modelRegistry: {
			streamSimple: (_m: unknown, _c: unknown, o: { onPayload(): unknown }) => {
				o.onPayload();
				return { result: async () => ({ ...model, usage, content: [] }) };
			},
		},
		sessionManager: { getSessionId: () => OSPREY },
	};
	registerIdleWarming(pi as unknown as ExtensionAPI, {
		enabled: async () => true,
	});
	const send = async (payload: unknown) => {
		await on.get("context")?.({}, ctx);
		await on.get("before_provider_request")?.({ payload }, ctx);
		await on.get("agent_settled")?.({}, ctx);
	};
	await send(request);
	return {
		send,
		/** Taken by a carry that answers `went` at a shutdown, if it says how. */
		take: (went?: () => boolean, session = OSPREY) =>
			takeWarming(pi.events, session, went),
		/** A run starts, as a word handed over starts one. */
		runs: () => on.get("agent_start")?.({}, ctx),
		shutDown: () => on.get("session_shutdown")?.({ reason: "quit" }, ctx),
	};
}

/** What a pi host says of each conversation's environment, by its id. */
function hostedWith(env: Record<string, string>) {
	return installHost({
		kind: "pi-durable",
		key: "test/warm-taken",
		owner: { pid: process.pid, startedAt: 1 },
		holds: () => "idle",
		hints: () => ({}),
		close: () => {},
		stamp: () => {},
		env: () => ({
			get: (key) => env[key],
			set: () => {},
			delete: () => {},
			snapshot: () => ({ ...env }),
		}),
	});
}

/** Lets a warm that fell due go out and come back. */
async function warmed() {
	await vi.advanceTimersByTimeAsync(WARM_AT);
	for (let i = 0; i < 20; i++) await Promise.resolve();
}

beforeEach(() => {
	vi.useFakeTimers();
	vi.stubEnv("PI_CACHE_RETENTION", "long");
	vi.stubEnv("PI_BUDGET", "harbour");
});
afterEach(() => {
	keepsWarm();
	takeWarmingCarry(warmingCarryDir(), OSPREY);
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

describe("a session's warming, taken by a carry that lands it parked", () => {
	it("is the carry its shutdown would have written, and the shutdown then writes none", async () => {
		const sent = Date.now();
		const one = await settled();
		await warmed();

		const taken = one.take();

		expect(taken?.carry, "what was handed over").toEqual({
			sessionId: OSPREY,
			payload: request,
			// As every warm goes: a request nobody waits on.
			headers: { "x-pi-attended": null },
			provider: "a",
			modelId: request.model,
			at: sent,
			refreshedAt: sent + WARM_AT,
			warms: 1,
			drawsOn: "harbour",
		});
		vi.useRealTimers();
		await one.shutDown();
		expect(
			readWarmingCarry(warmingCarryDir(), OSPREY),
			"a second carry of one entry, on the machine left",
		).toBeNull();
	});

	it("sends no warm once it is taken", async () => {
		const one = await settled();
		const taken = one.take();
		expect(taken, "its warming was held").toBeDefined();

		await warmed();
		vi.useRealTimers();
		await one.shutDown();

		expect(
			readWarmingCarry(warmingCarryDir(), OSPREY),
			"nothing was warmed, and nothing is written",
		).toBeNull();
	});

	it("goes on from the warms it had once given back", async () => {
		const sent = Date.now();
		const one = await settled();
		await warmed();
		const taken = one.take();

		taken?.giveBack();
		await warmed();
		vi.useRealTimers();
		await one.shutDown();

		const carry = readWarmingCarry(warmingCarryDir(), OSPREY);
		expect(carry?.warms, "the warm before the taking, and the one after").toBe(
			2,
		);
		expect(carry?.refreshedAt, "when the second warm went").toBe(
			sent + 2 * WARM_AT,
		);
	});

	it("is not given back over a request sent since", async () => {
		const one = await settled();
		await warmed();
		const taken = one.take();
		const later = { ...request, messages: [{ role: "user", content: "on" }] };
		await one.send(later);

		taken?.giveBack();
		vi.useRealTimers();
		await one.shutDown();

		const carry = readWarmingCarry(warmingCarryDir(), OSPREY);
		expect(carry?.payload, "the request the session last sent").toEqual(later);
		expect(carry?.warms, "its own count of warms").toBe(0);
	});

	it("is not given back once a run has started, which holds no request yet", async () => {
		const one = await settled();
		await warmed();
		const taken = one.take(() => false);
		await one.runs();

		taken?.giveBack();
		await warmed();
		vi.useRealTimers();
		await one.shutDown();

		expect(
			readWarmingCarry(warmingCarryDir(), OSPREY),
			"a carry of an entry the run is writing past",
		).toBeNull();
	});

	it("is written by a shutdown that comes while the carry packs, where the carry says it never went", async () => {
		const sent = Date.now();
		const one = await settled();
		await warmed();
		one.take(() => false);

		vi.useRealTimers();
		await one.shutDown();

		const carry = readWarmingCarry(warmingCarryDir(), OSPREY);
		expect(carry?.refreshedAt, "the warming a session that stays keeps").toBe(
			sent + WARM_AT,
		);
		expect(carry?.warms, "with the warms it had").toBe(1);
	});

	it("is not written by a shutdown where the carry says it went along", async () => {
		const one = await settled();
		await warmed();
		one.take(() => true);

		vi.useRealTimers();
		await one.shutDown();

		expect(
			readWarmingCarry(warmingCarryDir(), OSPREY),
			"a second carry of one entry, on the machine left",
		).toBeNull();
	});

	it("is not written by a shutdown where the carry can't say, since two machines would warm it", async () => {
		const one = await settled();
		await warmed();
		one.take(() => {
			throw new Error("the done file can't be read");
		});

		vi.useRealTimers();
		await one.shutDown();

		expect(
			readWarmingCarry(warmingCarryDir(), OSPREY),
			"a carry nobody can say didn't go",
		).toBeNull();
	});

	it("is the end of a warming whose warms are done, and ends so again once given back", async () => {
		const one = await settled();
		for (let warm = 0; warm < MAX_IDLE_WARMS; warm++) await warmed();

		const taken = one.take();
		expect(taken?.carry.warms, "every warm it may send is sent").toBe(
			MAX_IDLE_WARMS,
		);
		taken?.giveBack();
		vi.useRealTimers();
		await one.shutDown();

		expect(
			readWarmingCarry(warmingCarryDir(), OSPREY)?.warms,
			"the end its shutdown writes, as before it was taken",
		).toBe(MAX_IDLE_WARMS);
	});

	it("names the budget its session draws on under a host, which no host holds where it lands", async () => {
		const uninstall = hostedWith({ PI_BUDGET: "quay" });
		try {
			const one = await settled();

			expect(
				one.take()?.carry.drawsOn,
				"the conversation's own budget, not the host's process's",
			).toBe("quay");
		} finally {
			uninstall();
		}
	});

	it("says a session that names no budget draws on none, so its file is dated all the same", async () => {
		vi.stubEnv("PI_BUDGET", "");
		const one = await settled();

		expect(one.take()?.carry.drawsOn, "no budget, said as that").toBeNull();
	});

	it("is nothing for another session's asking", async () => {
		const one = await settled();

		expect(
			one.take(undefined, "01a27d63-0000-7000-8000-0000000skiff"),
			"a warming that isn't the asker's",
		).toBeUndefined();
		expect(one.take(), "still its own session's to take").toBeDefined();
	});

	it("is nothing where requests are kept nowhere on disk", async () => {
		vi.stubEnv("PI_COMPACTION_KEEP_REQUEST", "off");
		const one = await settled();

		expect(one.take(), "a carry nothing may write").toBeUndefined();
	});

	it("is nothing for a session that has sent no request", async () => {
		const heard = new Map<string, (data: unknown) => void>();
		const events = {
			on: (channel: string, handler: (data: unknown) => void) => {
				heard.set(channel, handler);
				return () => heard.delete(channel);
			},
			emit: (channel: string, data: unknown) => heard.get(channel)?.(data),
		};
		registerIdleWarming(
			{
				on: () => undefined,
				appendEntry: () => {},
				events,
			} as unknown as ExtensionAPI,
			{ enabled: async () => true },
		);

		expect(
			takeWarming(events, OSPREY),
			"no carry to hand over",
		).toBeUndefined();
	});

	it("is nothing where nothing on the bus holds a warming", () => {
		expect(
			takeWarming({ emit: () => undefined }, OSPREY),
			"an ask nobody answered",
		).toBeUndefined();
		expect(takeWarming(undefined, OSPREY), "no bus at all").toBeUndefined();
	});
});
