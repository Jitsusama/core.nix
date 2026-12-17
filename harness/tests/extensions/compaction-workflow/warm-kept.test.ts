/**
 * Idle warming says how long the session's cache entry lives by its
 * doing, for the idle clock to read before it ends the process, and
 * the carry it writes as the session parks says what a live neighbour
 * warms it on by: the budget it drew on, and when its entry was last
 * refreshed.
 */

import { statSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../lib/internal/cache/calls.ts", async (original) => ({
	...(await original<object>()),
	callIsOn: async () => false,
}));

const { registerIdleWarming } = await import(
	"../../../extensions/compaction-workflow/warm.ts"
);
const { keepsWarm, keptWarmUntil } = await import(
	"../../../lib/internal/cache/kept-warm.ts"
);
const { readWarmingCarry, warmingCarryDir } = await import(
	"../../../lib/internal/cache/warming-carry.ts"
);

const HOUR = 60 * 60_000;
const WARM_AT = 54 * 60_000;
const KESTREL = "01a27d63-0000-7000-8000-00000kestrel";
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
	const pi = {
		on: (name: string, handler: (event: unknown, ctx: unknown) => unknown) =>
			on.set(name, handler),
		appendEntry: () => {},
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
		sessionManager: { getSessionId: () => KESTREL },
	};
	registerIdleWarming(pi as unknown as ExtensionAPI, {
		enabled: async () => true,
	});
	await on.get("context")?.({}, ctx);
	await on.get("before_provider_request")?.({ payload: request }, ctx);
	await on.get("agent_settled")?.({}, ctx);
	return { park: () => on.get("session_shutdown")?.({ reason: "quit" }, ctx) };
}

beforeEach(() => {
	vi.useFakeTimers();
	vi.stubEnv("PI_CACHE_RETENTION", "long");
});
afterEach(() => {
	keepsWarm();
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

describe("what idle warming says of how long the cache lives", () => {
	it("says an hour from the last request as a run settles", async () => {
		const sent = Date.now();
		await settled();
		expect(keptWarmUntil(sent)).toBe(sent + HOUR);
	});

	it("says an hour from each warm it sends", async () => {
		const sent = Date.now();
		await settled();
		await vi.advanceTimersByTimeAsync(WARM_AT);
		for (let i = 0; i < 20; i++) await Promise.resolve();
		expect(keptWarmUntil(sent), "after the first warm").toBe(
			sent + WARM_AT + HOUR,
		);
	});
});

describe("the carry a session under no host writes as it parks", () => {
	beforeEach(() => vi.useRealTimers());

	it("says the machine's default where it draws on no budget", async () => {
		vi.stubEnv("PI_BUDGET", "");
		const before = Date.now();
		await (await settled()).park();

		const carry = readWarmingCarry(warmingCarryDir(), KESTREL);
		expect(carry?.drawsOn, "the budget it says").toBeNull();
		const file = join(warmingCarryDir(), `${KESTREL}.json.gz`);
		expect(statSync(file).mtimeMs, "the file's time").toBe(carry?.refreshedAt);
		expect(carry?.refreshedAt).toBeGreaterThanOrEqual(before);
	});

	it("says the budget it draws on", async () => {
		vi.stubEnv("PI_BUDGET", "harbour");
		await (await settled()).park();

		expect(readWarmingCarry(warmingCarryDir(), KESTREL)?.drawsOn).toBe(
			"harbour",
		);
	});
});
