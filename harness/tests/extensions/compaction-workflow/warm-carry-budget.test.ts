/**
 * The carry a session no host runs writes as it shuts down says the
 * budget it drew on and bears the time its entry was last refreshed,
 * which is what a live neighbour warms it on by.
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
const { readWarmingCarry, warmingCarryDir } = await import(
	"../../../lib/internal/cache/warming-carry.ts"
);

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

/** A session that sent one request, settled, and shut down to park. */
async function parked() {
	const on = new Map<string, (event: unknown, ctx: unknown) => unknown>();
	const pi = {
		on: (name: string, handler: (event: unknown, ctx: unknown) => unknown) =>
			on.set(name, handler),
		appendEntry: () => {},
	};
	const model = { id: request.model, api: "anthropic-messages", provider: "a" };
	const ctx = {
		mode: "tui",
		model,
		isIdle: () => true,
		hasPendingMessages: () => false,
		modelRegistry: {},
		sessionManager: { getSessionId: () => KESTREL },
	};
	registerIdleWarming(pi as unknown as ExtensionAPI, {
		enabled: async () => true,
	});
	await on.get("context")?.({}, ctx);
	await on.get("before_provider_request")?.({ payload: request }, ctx);
	await on.get("agent_settled")?.({}, ctx);
	await on.get("session_shutdown")?.({ reason: "quit" }, ctx);
}

beforeEach(() => vi.stubEnv("PI_CACHE_RETENTION", "long"));
afterEach(() => vi.unstubAllEnvs());

describe("the carry a session under no host writes as it parks", () => {
	it("says the machine's default where it draws on no budget", async () => {
		vi.stubEnv("PI_BUDGET", "");
		const before = Date.now();
		await parked();

		const carry = readWarmingCarry(warmingCarryDir(), KESTREL);
		expect(carry?.drawsOn, "the budget it says").toBeNull();
		const file = join(warmingCarryDir(), `${KESTREL}.json.gz`);
		expect(statSync(file).mtimeMs, "the file's time").toBe(carry?.refreshedAt);
		expect(carry?.refreshedAt).toBeGreaterThanOrEqual(before);
	});

	it("says the budget it draws on", async () => {
		vi.stubEnv("PI_BUDGET", "harbour");
		await parked();

		expect(readWarmingCarry(warmingCarryDir(), KESTREL)?.drawsOn).toBe(
			"harbour",
		);
	});
});
