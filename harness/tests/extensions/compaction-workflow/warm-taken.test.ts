/**
 * A carry that lands its session parked takes the session's warming
 * from its pi (lib/internal/cache/taken-carry.ts): what is handed over
 * is what the shutdown would have written, the shutdown that follows
 * writes nothing, and a carry that fails gives the warming back.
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
		take: () => takeWarming(pi.events, OSPREY),
		shutDown: () => on.get("session_shutdown")?.({ reason: "quit" }, ctx),
	};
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
