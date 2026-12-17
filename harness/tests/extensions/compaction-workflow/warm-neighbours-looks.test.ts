/**
 * A session no host runs looks for parked neighbours from its start
 * to its shutdown, says so for the idle clock, and sends a due warm
 * through its own model runtime under the parked session's id.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../lib/internal/cache/calls.ts", async (original) => ({
	...(await original<object>()),
	callIsOn: async () => false,
}));
vi.mock("../../../lib/internal/config/loader.ts", async (original) => ({
	...(await original<object>()),
	loadPackageConfig: async () => ({
		ok: true,
		path: "config.json",
		config: { version: 1, sections: {} },
	}),
}));

const { registerNeighbourWarming } = await import(
	"../../../extensions/compaction-workflow/warm-neighbours.ts"
);
const { neighbourLooks } = await import(
	"../../../lib/internal/cache/neighbours.ts"
);
const { MAX_IDLE_WARMS } = await import(
	"../../../lib/internal/cache/cache-warming.ts"
);
const { readWarmingCarry, warmingCarryDir, writeWarmingCarryOff } =
	await import("../../../lib/internal/cache/warming-carry.ts");
const { markParked } = await import(
	"../../../lib/internal/session/park-marker.ts"
);

const TERN = "01a27d63-0000-7000-8000-00000000tern";
const OSPREY = "01a27d63-0000-7000-8000-000000osprey";
const hourly = { type: "ephemeral", ttl: "1h" };
const payload = {
	model: "claude-opus-5-5",
	max_tokens: 128_000,
	thinking: { type: "adaptive" },
	system: [{ type: "text", text: "You are pi.", cache_control: hourly }],
	messages: [{ role: "user", content: "go" }],
};

/** What the model runtime was asked to send, by the session id it went under. */
const sentAs: string[] = [];

/** What a warm writes to the cache, which a test may set. */
let cacheWrite = 0;

/** OSPREY parked, its carry's warm due now. */
async function ospreyDue() {
	const refreshedAt = Date.now() - 55 * 60_000;
	await writeWarmingCarryOff(warmingCarryDir(), {
		sessionId: OSPREY,
		payload,
		headers: {},
		provider: "a",
		modelId: payload.model,
		at: refreshedAt,
		refreshedAt,
		warms: 0,
		drawsOn: null,
	});
	markParked({
		session: OSPREY,
		sessionFile: "/tmp/osprey.jsonl",
		cwd: "/tmp",
		addresses: ["OSPREY"],
		parkedAt: new Date(refreshedAt).toISOString(),
		pid: 1,
		wake: "/tmp/osprey.wake",
	});
}

/** TERN, registered and started in `mode`; its events, to fire more. */
async function started(mode = "tui") {
	const on = new Map<string, (event: unknown, ctx: unknown) => unknown>();
	const pi = {
		on: (name: string, handler: (event: unknown, ctx: unknown) => unknown) =>
			on.set(name, handler),
	};
	const model = { id: payload.model, api: "anthropic-messages", provider: "a" };
	const ctx = {
		mode,
		modelRegistry: {
			find: () => model,
			streamSimple: (
				_model: unknown,
				_context: unknown,
				options: { sessionId: string; onPayload(): unknown },
			) => {
				options.onPayload();
				sentAs.push(options.sessionId);
				const usage = { input: 3, output: 1, cacheRead: 9, cacheWrite };
				return { result: async () => ({ ...model, usage, content: [] }) };
			},
		},
		sessionManager: { getSessionId: () => TERN },
	};
	registerNeighbourWarming(pi as unknown as ExtensionAPI);
	await on.get("session_start")?.({ reason: "startup" }, ctx);
	return { fire: (name: string, event: unknown) => on.get(name)?.(event, ctx) };
}

const looks = () => neighbourLooks(OSPREY, null);

beforeEach(() => {
	sentAs.length = 0;
	cacheWrite = 0;
	vi.stubEnv("PI_BUDGET", "");
});
afterEach(() => vi.unstubAllEnvs());

describe("a session under no host and its parked neighbours", () => {
	it("says it looks from its start, through a reload, until it shuts down", async () => {
		const session = await started();
		await vi.waitFor(() => expect(looks(), "once started").toBe(true));

		await session.fire("session_shutdown", { reason: "reload" });
		expect(looks(), "through a reload").toBe(true);

		await session.fire("session_start", { reason: "reload" });
		await session.fire("session_shutdown", { reason: "quit" });
		expect(looks(), "once shut down").toBe(false);
	});

	it("doesn't look where it ends with its run", async () => {
		const session = await started("json");
		// A real pause is the point: the look that would say so must not
		// come, and nothing marks its absence.
		await new Promise((resolve) => setTimeout(resolve, 50));
		expect(looks(), "a session that ends with its run").toBe(false);
		await session.fire("session_shutdown", { reason: "quit" });
	});

	it("sends a parked neighbour's due warm under that neighbour's id", async () => {
		await ospreyDue();

		const session = await started();
		await vi.waitFor(() =>
			expect(readWarmingCarry(warmingCarryDir(), OSPREY)?.warms).toBe(1),
		);
		expect(sentAs).toEqual([OSPREY]);
		await session.fire("session_shutdown", { reason: "quit" });
	});

	it("takes its word back once a warm it sent wrote the prompt again", async () => {
		await ospreyDue();
		cacheWrite = 150_000;

		const session = await started();
		await vi.waitFor(() =>
			expect(readWarmingCarry(warmingCarryDir(), OSPREY)?.warms).toBe(
				MAX_IDLE_WARMS,
			),
		);
		expect(looks(), "once it missed").toBe(false);
		await session.fire("session_shutdown", { reason: "quit" });
	});
});
