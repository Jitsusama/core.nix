/**
 * What keeps a session's cache across a park, where its node freezes
 * it in place of the quit: before the freeze each piece writes what
 * its quit writes, and at the thaw takes it back as a start does, so
 * a frozen pi its node ends wakes cold with nothing lost.
 */

import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	createEventBus,
	type EventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("../../../lib/internal/cache/calls.ts", async (original) => ({
	...(await original<object>()),
	callIsOn: async () => false,
}));

const { conversationProvider } = await import(
	"../../../extensions/compaction-workflow/conversation.ts"
);
const { takeKeptRequest } = await import(
	"../../../extensions/compaction-workflow/kept-request.ts"
);
const { registerIdleWarming, WARM_ENTRY } = await import(
	"../../../extensions/compaction-workflow/warm.ts"
);
const { registerNeighbourWarming } = await import(
	"../../../extensions/compaction-workflow/warm-neighbours.ts"
);
const { neighbourLooks } = await import(
	"../../../lib/internal/cache/neighbours.ts"
);
const { addPendingWarm, pendingWarmsDir, readWarmingCarry, warmingCarryDir } =
	await import("../../../lib/internal/cache/warming-carry.ts");
const { SESSION_FREEZING, SESSION_THAWED } = await import(
	"../../../lib/internal/session/freeze.ts"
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
const model = { id: request.model, api: "anthropic-messages", provider: "a" };

type Handler = (event: unknown, ctx: unknown) => unknown;

let bus: EventBus;
let handlers: Map<string, Handler[]>;
/** Each entry a piece left in the session's log. */
let entries: { type: string; data: unknown }[];
/** Each warm sent through the session's own model runtime. */
let warmsSent: number;

beforeEach(() => {
	bus = createEventBus();
	handlers = new Map();
	entries = [];
	warmsSent = 0;
	vi.stubEnv("PI_CACHE_RETENTION", "long");
	vi.stubEnv("PI_COMPACTION_KEEP_REQUEST", "");
	vi.stubEnv("PI_BUDGET", "");
});
afterEach(() => vi.unstubAllEnvs());

const pi = () =>
	({
		on: (name: string, handler: Handler) =>
			handlers.set(name, [...(handlers.get(name) ?? []), handler]),
		appendEntry: (type: string, data: unknown) => entries.push({ type, data }),
		events: bus,
	}) as unknown as ExtensionAPI;

const ctx = {
	mode: "tui",
	model,
	isIdle: () => true,
	hasPendingMessages: () => false,
	modelRegistry: {
		find: () => model,
		streamSimple: (_m: unknown, _c: unknown, o: { onPayload(): unknown }) => {
			o.onPayload();
			warmsSent += 1;
			const usage = { input: 3, output: 1, cacheRead: 9, cacheWrite: 0 };
			return { result: async () => ({ ...model, usage, content: [] }) };
		},
	},
	sessionManager: { getSessionId: () => KESTREL, getLeafId: () => "leaf" },
};

const fire = async (name: string, event: unknown = {}) => {
	for (const handler of handlers.get(name) ?? []) await handler(event, ctx);
};

/** The session sends one request and settles idle. */
const settles = async () => {
	await fire("context");
	await fire("before_provider_request", { payload: request });
	await fire("agent_settled");
};

const freeze = async () => {
	const before: Promise<unknown>[] = [];
	bus.emit(SESSION_FREEZING, {
		session: KESTREL,
		ctx: ctx as unknown as ExtensionContext,
		before,
	});
	await Promise.all(before);
};

const thaw = async () => {
	const after: Promise<unknown>[] = [];
	bus.emit(SESSION_THAWED, {
		session: KESTREL,
		ctx: ctx as unknown as ExtensionContext,
		frozenMs: 9_000,
		after,
	});
	await Promise.all(after);
};

describe("idle warming across a freeze", () => {
	it("writes the carry its quit writes, for a neighbour to warm it by", async () => {
		const taken: string[] = [];
		registerIdleWarming(pi(), {
			enabled: async () => true,
			taken: (id) => taken.push(id),
		});
		const before = Date.now();
		await settles();

		await freeze();

		const carry = readWarmingCarry(warmingCarryDir(), KESTREL);
		expect(carry).toMatchObject({
			sessionId: KESTREL,
			payload: request,
			warms: 0,
			drawsOn: null,
		});
		expect(carry?.refreshedAt).toBeGreaterThanOrEqual(before);
		expect(taken, "nothing is taken until it thaws").toEqual([]);
	});

	it("sends no warm of its own from the freeze on", async () => {
		vi.useFakeTimers();
		try {
			registerIdleWarming(pi(), { enabled: async () => true });
			await settles();
			await freeze();

			await vi.advanceTimersByTimeAsync(55 * 60_000);

			expect(warmsSent).toBe(0);
		} finally {
			vi.useRealTimers();
		}
	});

	it("takes its carry back at the thaw, with the warms sent for it meanwhile, and warms on", async () => {
		const taken: unknown[] = [];
		const warming = registerIdleWarming(pi(), {
			enabled: async () => true,
			taken: (id, sent) => taken.push([id, sent.payload]),
		});
		await settles();
		await freeze();
		addPendingWarm(pendingWarmsDir(), KESTREL, { by: "a neighbour" });

		await thaw();

		expect(
			readWarmingCarry(warmingCarryDir(), KESTREL),
			"no neighbour warms it now",
		).toBeNull();
		expect(taken).toEqual([[KESTREL, request]]);
		expect(entries).toEqual([
			{ type: WARM_ENTRY, data: { by: "a neighbour" } },
		]);
		expect(warming.describe(), "its own warming begun again").toMatch(
			/^next warm at /,
		);
	});
});

describe("the last request a session keeps, across a freeze", () => {
	let keptDir: string;
	beforeEach(() => {
		keptDir = mkdtempSync(join(tmpdir(), "kept-frozen-"));
	});
	afterEach(() => rmSync(keptDir, { recursive: true, force: true }));

	it("is on disk before the freeze, as after a quit, and taken back at the thaw", async () => {
		const taken: string[] = [];
		conversationProvider(pi(), {
			keptDir,
			keep: true,
			taken: (id: string) => taken.push(id),
		});
		await fire("before_provider_request", { payload: request });

		await freeze();
		const file = join(keptDir, `${KESTREL}.json.gz`);
		expect(existsSync(file), "kept for a start that finds no process").toBe(
			true,
		);

		await thaw();
		expect(taken).toEqual([KESTREL]);
		expect(existsSync(file), "taken once").toBe(false);
		expect(takeKeptRequest(keptDir, KESTREL)).toBeNull();
	});
});

describe("a session's word that it warms its neighbours, across a freeze", () => {
	/** Whether a parked neighbour of its budget finds a session looking. */
	const looks = () =>
		neighbourLooks("01a27d63-0000-7000-8000-000000osprey", null);

	it("is unsaid before the freeze, as by a quit, and said again from the thaw", async () => {
		registerNeighbourWarming(pi());
		await fire("session_start", { reason: "startup" });
		await vi.waitFor(() => expect(looks(), "once started").toBe(true));

		await freeze();
		expect(looks(), "frozen, it warms nobody").toBe(false);

		await thaw();
		await vi.waitFor(() => expect(looks(), "thawed").toBe(true));
		await fire("session_shutdown", { reason: "quit" });
	});
});
