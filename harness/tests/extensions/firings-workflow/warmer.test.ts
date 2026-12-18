/**
 * The cache warmer's firings are counted: each rest still going when a
 * warm should have been sent is a line in the machine's file, with the
 * warms sent, and a machine whose rests are never warmed says so once. The seeded cases run the harness's own idle warming beside
 * the count, under a fake clock: an hour's session must be warmed and
 * counted as fired, and a machine whose requests ask for five minutes,
 * the fault of 15 December 2026, must raise the one notice.
 */

import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type FakePi, fakePi } from "../../support/fake-pi.ts";
import { keptIn, scratchFolder } from "../../support/firings-scratch.ts";

const completeSimple = vi.fn();
vi.mock("@earendil-works/pi-ai/compat", () => ({ completeSimple }));

vi.mock("../../../lib/internal/config/loader.ts", async (original) => ({
	...(await original<object>()),
	loadPackageConfig: async () => ({
		ok: true,
		path: "config.json",
		config: { version: 1, sections: {} },
	}),
}));

/** No call is on: a warm due goes out. */
vi.mock("../../../lib/internal/cache/calls.ts", async (original) => ({
	...(await original<object>()),
	callIsOn: async () => false,
}));

/** Each notice put on the desktop, where the machine has one. */
const raised: { title: string; body?: string }[] = [];
let desktop = true;
vi.mock("../../../lib/internal/away/notify.ts", async (original) => ({
	...(await original<object>()),
	notify: async (notice: { title: string; body?: string }) => {
		if (!desktop) return undefined;
		raised.push(notice);
		return {};
	},
}));

const { default: compactionWorkflow } = await import(
	"../../../extensions/compaction-workflow/index.ts"
);
const { WARM_ENTRY } = await import(
	"../../../extensions/compaction-workflow/warm.ts"
);
const { default: firingsWorkflow } = await import(
	"../../../extensions/firings-workflow/index.ts"
);
const { registerWarmerCount } = await import(
	"../../../extensions/firings-workflow/warmer.ts"
);
const { firingsFolder } = await import("../../../lib/internal/firings/kept.ts");
const { HARNESS_WARM } = await import("../../../lib/internal/firings/rest.ts");
const { SESSION_FREEZING } = await import(
	"../../../lib/internal/session/freeze.ts"
);
const { silentMark } = await import("../../../lib/internal/firings/silence.ts");
const { COMPACTION_STATUS } = await import("../../../lib/compaction/status.ts");

const MINUTE = 60_000;

/** A request as pi builds it, its cache asked for `ttl`, or five minutes. */
function request(ttl?: "1h") {
	const cache = { type: "ephemeral", ...(ttl && { ttl }) };
	return {
		model: "claude-opus-5-5",
		max_tokens: 128_000,
		stream: true,
		thinking: { type: "adaptive", display: "summarized" },
		system: [{ type: "text", text: "You are pi.", cache_control: cache }],
		messages: [
			{
				role: "user",
				content: [{ type: "text", text: "go", cache_control: cache }],
			},
		],
	};
}

/** The model every session here runs on. */
const MODEL = {
	id: "claude-opus-5-5",
	api: "anthropic-messages",
	provider: "anthropic",
	maxTokens: 128_000,
	cost: { input: 4, output: 20, cacheRead: 0.2, cacheWrite: 5 },
};

/** A warm's reply: the prompt read from cache, one token out. */
const warmReply = {
	role: "assistant",
	content: [],
	provider: MODEL.provider,
	model: MODEL.id,
	stopReason: "length",
	usage: {
		input: 3,
		output: 1,
		cacheRead: 188_000,
		cacheWrite: 0,
		totalTokens: 188_004,
		cost: {
			input: 0,
			output: 0,
			cacheRead: 0.0376,
			cacheWrite: 0,
			total: 0.04,
		},
	},
};

type Fire = (name: string, event: unknown, ctx: unknown) => Promise<void>;

/**
 * A session's log and context. What an extension appends lands in the
 * log with the time it was appended, as pi's own appends do.
 */
function session(id: string, mode = "tui", hasUI = true) {
	const log: Record<string, unknown>[] = [];
	const said: string[] = [];
	const pi = fakePi({
		appendEntry: (customType: string, data?: unknown) => {
			log.push({
				type: "custom",
				customType,
				data,
				timestamp: new Date().toISOString(),
			});
		},
	});
	const ctx = {
		mode,
		hasUI,
		ui: { notify: (text: string) => said.push(text) },
		model: MODEL,
		isIdle: () => true,
		hasPendingMessages: () => false,
		getContextUsage: () => ({ tokens: 188_000 }),
		compact: () => {},
		modelRegistry: {
			getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
			streamSimple: () => ({ result: async () => warmReply }),
		},
		sessionManager: {
			getSessionId: () => id,
			getBranch: () => [],
			getEntries: () => log,
			getLeafId: () => `leaf-${log.length}`,
		},
	};
	const fire: Fire = async (name, event, context) => {
		for (const handler of pi.recorded.handlers.get(name) ?? []) {
			await handler(event, context);
		}
	};
	return { pi, ctx, fire, log, said };
}

/** One of a run's own requests going out. */
async function asks(fire: Fire, ctx: unknown, payload: unknown) {
	await fire("context", { messages: [] }, ctx);
	await fire("before_provider_headers", { headers: {} }, ctx);
	await fire("before_provider_request", { payload }, ctx);
}

/**
 * One agent turn's request, then the run ending and settling, `callMs`
 * after the request where a tool call ran on past it.
 */
async function turn(fire: Fire, ctx: unknown, payload: unknown, callMs = 0) {
	await fire("agent_start", {}, ctx);
	await asks(fire, ctx, payload);
	if (callMs > 0) await wait(callMs);
	await fire("agent_end", { messages: [] }, ctx);
	await fire("agent_settled", { aborted: false }, ctx);
}

/** Have `line` answer as idle warming's on `pi`'s status bus. */
function warmingSays(pi: FakePi, line: () => string) {
	pi.events.on(COMPACTION_STATUS, (asked: unknown) => {
		(asked as { sections: unknown[] }).sections.push({
			id: "compaction-workflow",
			title: "Compaction",
			order: 0,
			lines: [`idle warming: ${line()}`],
		});
	});
}

/** Move the clock and let what the timers started finish. */
async function wait(ms: number) {
	await vi.advanceTimersByTimeAsync(ms);
	for (let i = 0; i < 20; i++) await Promise.resolve();
}

/** The machine's file, a holding a line. */
const kept = () => keptIn(firingsFolder());

/**
 * The harness as a session loads it, as far as warming goes: idle
 * warming and its count on one pi. Answers the count, to wait on what
 * it keeps off the turn's path.
 */
function harness(id: string, mode = "tui") {
	const made = session(id, mode);
	compactionWorkflow(made.pi);
	const count = registerWarmerCount(made.pi);
	return { ...made, count };
}

const root = scratchFolder("firings-warmer-");
beforeEach(() => {
	vi.useFakeTimers();
	vi.setSystemTime(new Date("2026-12-15T12:00:00.000Z"));
	vi.stubEnv("XDG_STATE_HOME", join(root(), "state"));
	// Nothing here may write a session's request to the state folder.
	vi.stubEnv("PI_COMPACTION_KEEP_REQUEST", "off");
	raised.length = 0;
	desktop = true;
});
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllEnvs();
});

describe("the seeded cases", () => {
	it("an hour's session that rests an hour is warmed, and its rest counted as fired", async () => {
		const { fire, ctx, count, log } = harness("hourly");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request("1h"));

		await wait(60 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(log.filter((entry) => entry.customType === WARM_ENTRY)).toHaveLength(
			1,
		);
		expect(kept()).toEqual([
			{
				at: "2026-12-15T13:00:00.000Z",
				mechanism: "warmer",
				fired: 1,
				session: "hourly",
			},
		]);
		expect(raised).toEqual([]);
	});

	it("a machine whose requests ask for five minutes is never warmed, and says so once", async () => {
		const sessions = ["a", "b", "c", "d"].map((id) => harness(id));

		for (const { fire, ctx, count } of sessions) {
			await fire("session_start", { reason: "startup" }, ctx);
			await turn(fire, ctx, request());
			await wait(6 * MINUTE);
			await fire("agent_start", {}, ctx);
			await count.counted();
		}

		expect(kept().map((row) => [row.session, row.fired, row.why])).toEqual(
			["a", "b", "c", "d"].map((id) => [
				id,
				0,
				"not warming: the request did not ask for an hour's cache",
			]),
		);
		expect(raised).toEqual([
			{
				title: "Idle sessions' caches aren't being warmed",
				body:
					"3 times in the last day an idle session passed the moment a warm " +
					"was due and none was sent, so its cache was left to run out, and a " +
					"wake after that pays to write the whole conversation to the cache " +
					"again. Why, as idle warming gives it: «not warming: the request " +
					"did not ask for an hour's cache». There is nothing to press: ask a " +
					"session to mend it.",
				urgency: "normal",
			},
		]);
		expect(sessions.map(({ said }) => said.length)).toEqual([0, 0, 1, 0]);
		expect(sessions[2]?.said[0]).toContain("aren't being warmed");
	});
});

describe("counting a rest", () => {
	it("counts pi's own warms as firings", async () => {
		const { fire, ctx, count, log } = harness("short");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());

		// The entry's shape as pi 1.5.2 wrote one for a real session's
		// warm on 15 December 2026, which this count then kept as fired.
		const piWarm = () => ({
			type: "usage",
			id: "a1b2c3d4",
			parentId: "e5f6a7b8",
			timestamp: new Date().toISOString(),
			kind: "cache_warm",
			provider: "anthropic",
			model: "claude-opus-5-5",
			usage: {
				input: 4,
				output: 1,
				cacheRead: 140_912,
				cacheWrite: 0,
				totalTokens: 140_917,
			},
		});
		await wait(4.5 * MINUTE);
		log.push(piWarm());
		await wait(4.5 * MINUTE);
		log.push(piWarm());
		await wait(MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([
			{
				at: "2026-12-15T12:10:00.000Z",
				mechanism: "warmer",
				fired: 2,
				session: "short",
			},
		]);
	});

	it("counts nothing for a rest that ended while its first warm could still go out", async () => {
		const { fire, ctx, count } = harness("brief");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());

		await wait(4 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it.each([
		"agent_start",
		"session_compact",
		"model_select",
		"thinking_level_select",
		"session_tree",
	])("counts a rest that %s ends, and counts it once", async (ending) => {
		const { pi, fire, ctx } = session(ending);
		const count = registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());
		await wait(6 * MINUTE);

		await fire(ending, {}, ctx);
		await count.counted();
		expect(kept().map((row) => row.session)).toEqual([ending]);

		await fire("agent_start", {}, ctx);
		await count.counted();
		expect(kept()).toHaveLength(1);
	});

	it("has kept a rest a shutdown ends by the time the shutdown is over", async () => {
		const { pi, fire, ctx } = session("quit");
		registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());
		await wait(6 * MINUTE);

		await fire("session_shutdown", { reason: "quit" }, ctx);

		expect(kept().map((row) => row.session)).toEqual(["quit"]);
	});

	it("has kept a rest by the time its node is asked to freeze it at a park", async () => {
		const { pi, fire, ctx } = session("frozen");
		registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());
		await wait(6 * MINUTE);

		const before: Promise<unknown>[] = [];
		pi.events.emit(SESSION_FREEZING, { session: "frozen", ctx, before });
		await Promise.all(before);

		expect(kept().map((row) => row.session)).toEqual(["frozen"]);
	});

	it("counts nothing for a rest that only began after its warm's time had passed", async () => {
		const { fire, ctx, count } = harness("long-call");
		await fire("session_start", { reason: "startup" }, ctx);
		// A call ran ten minutes past the request, and the run ended with it.
		await turn(fire, ctx, request(), 10 * MINUTE);

		await wait(30_000);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("dates a rest from the last request of its run", async () => {
		const { fire, ctx, count } = harness("two-requests");
		await fire("session_start", { reason: "startup" }, ctx);
		await fire("agent_start", {}, ctx);
		await asks(fire, ctx, request());
		await wait(3 * MINUTE);
		await asks(fire, ctx, request());
		await fire("agent_end", { messages: [] }, ctx);
		await fire("agent_settled", { aborted: false }, ctx);

		await wait(3 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("counts nothing for a run that sent no request", async () => {
		const { fire, ctx, count } = harness("no-request");
		await fire("session_start", { reason: "startup" }, ctx);
		await fire("agent_start", {}, ctx);
		await fire("agent_end", { messages: [] }, ctx);
		await fire("agent_settled", { aborted: false }, ctx);

		await wait(6 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("counts an hour's rest that idle compaction ends at 55 minutes", async () => {
		const { pi, fire, ctx } = session("compacted");
		const count = registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request("1h"));

		await wait(55 * MINUTE);
		await fire("session_compact", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([
			{
				at: "2026-12-15T12:55:00.000Z",
				mechanism: "warmer",
				fired: 0,
				session: "compacted",
			},
		]);
	});

	it("carries a rest across a reload, as idle warming carries its own", async () => {
		const before = session("reloaded");
		registerWarmerCount(before.pi);
		await before.fire("session_start", { reason: "startup" }, before.ctx);
		await turn(before.fire, before.ctx, request());
		await wait(2 * MINUTE);
		await before.fire("session_shutdown", { reason: "reload" }, before.ctx);

		const after = session("reloaded");
		const count = registerWarmerCount(after.pi);
		await after.fire("session_start", { reason: "reload" }, after.ctx);
		await wait(4 * MINUTE);
		await after.fire("agent_start", {}, after.ctx);
		await count.counted();

		expect(kept().map((row) => [row.session, row.at])).toEqual([
			["reloaded", "2026-12-15T12:06:00.000Z"],
		]);
	});

	it("counts a rest once where a reload came after it held", async () => {
		const before = session("reloaded-late");
		registerWarmerCount(before.pi);
		await before.fire("session_start", { reason: "startup" }, before.ctx);
		await turn(before.fire, before.ctx, request());
		await wait(6 * MINUTE);
		await before.fire("session_shutdown", { reason: "reload" }, before.ctx);
		expect(kept(), "a reload ends no rest").toEqual([]);

		const after = session("reloaded-late");
		const count = registerWarmerCount(after.pi);
		await after.fire("session_start", { reason: "reload" }, after.ctx);
		await wait(MINUTE);
		await after.fire("agent_start", {}, after.ctx);
		await count.counted();

		expect(kept().map((row) => row.session)).toEqual(["reloaded-late"]);
	});

	it("carries no rest to a session that starts afresh", async () => {
		const before = session("restarted");
		registerWarmerCount(before.pi);
		await before.fire("session_start", { reason: "startup" }, before.ctx);
		await turn(before.fire, before.ctx, request());
		await wait(2 * MINUTE);
		await before.fire("session_shutdown", { reason: "reload" }, before.ctx);

		const after = session("restarted");
		const count = registerWarmerCount(after.pi);
		await after.fire("session_start", { reason: "resume" }, after.ctx);
		await wait(10 * MINUTE);
		await after.fire("agent_start", {}, after.ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("says what idle warming said as the warm fell due and after, where the two differ", async () => {
		const { pi, fire, ctx } = session("held-back");
		let line = "waiting for a call to end";
		warmingSays(pi, () => line);
		const count = registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());

		await wait(6 * MINUTE);
		line = "stopped: a run started";
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept().map((row) => row.why)).toEqual([
			"waiting for a call to end; then stopped: a run started",
		]);
	});

	it("counts nothing for a session that ends with its run", async () => {
		const { fire, ctx, count } = harness("subagent", "json");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());

		await wait(6 * MINUTE);
		await fire("session_shutdown", { reason: "quit" }, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("counts nothing for a request that asked for no cache, or a side call's", async () => {
		const { fire, ctx, count } = harness("uncached");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, { model: "m", messages: [] });
		await wait(6 * MINUTE);
		await fire("agent_start", {}, ctx);
		// A summary or a side call: a request no `context` came before.
		await fire("before_provider_request", { payload: request() }, ctx);
		await fire("agent_settled", { aborted: false }, ctx);
		await wait(6 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("counts nothing for a rest the machine slept through", async () => {
		const { fire, ctx, count } = harness("laptop");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());

		await wait(MINUTE);
		// The lid closed for the night: the wall clock moves, no timer runs.
		vi.setSystemTime(Date.now() + 8 * 60 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("counts nothing where the machine woke after the warm's time and the rest went on", async () => {
		const { fire, ctx, count } = harness("woken");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());

		await wait(MINUTE);
		vi.setSystemTime(Date.now() + 8 * 60 * MINUTE);
		// Awake again: the timers the night held back run now, hours late.
		await wait(10 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});

	it("counts a rest the machine slept through only after its warm was due", async () => {
		const { fire, ctx, count } = harness("evening");
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());

		// Six minutes awake with no warm sent, and then the lid closed.
		await wait(6 * MINUTE);
		vi.setSystemTime(Date.now() + 8 * 60 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept().map((row) => [row.session, row.fired])).toEqual([
			["evening", 0],
		]);
	});
});

describe("hurting nothing", () => {
	it("writes no entry and sends no message", async () => {
		const { pi, fire, ctx, log } = session("quiet");
		const count = registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);

		for (let rest = 0; rest < 4; rest += 1) {
			await turn(fire, ctx, request());
			await wait(6 * MINUTE);
		}
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toHaveLength(4);
		expect(raised).toHaveLength(1);
		expect(log).toEqual([]);
		expect(
			[...new Set(pi.recorded.emitted.map(([channel]) => channel))],
			"all it says on the bus is its ask for the status",
		).toEqual([COMPACTION_STATUS]);
		expect(pi.recorded.sent).toEqual([]);
		expect(pi.recorded.sentAsUser).toEqual([]);
		expect(pi.recorded.tools).toEqual([]);
	});

	it("leaves a silence nobody could be told of for a session that can tell", async () => {
		desktop = false;
		for (const id of ["a", "b", "c"]) {
			const { pi, fire, ctx } = session(id, "rpc", false);
			const count = registerWarmerCount(pi);
			await fire("session_start", { reason: "startup" }, ctx);
			await turn(fire, ctx, request());
			await wait(6 * MINUTE);
			await fire("agent_start", {}, ctx);
			await count.counted();
		}
		expect(
			existsSync(silentMark(firingsFolder(), "warmer")),
			"the mark that says the silence was raised",
		).toBe(false);

		const { pi, fire, ctx, said } = session("d");
		const count = registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());
		await wait(6 * MINUTE);
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(said).toHaveLength(1);
		expect(
			existsSync(silentMark(firingsFolder(), "warmer")),
			"the mark, once somebody was told",
		).toBe(true);
	});

	it("changes no request", async () => {
		const { pi, ctx } = session("untouched");
		registerWarmerCount(pi);
		const answers: unknown[] = [];
		for (const name of ["context", "before_provider_request"]) {
			for (const handler of pi.recorded.handlers.get(name) ?? []) {
				answers.push(await handler({ payload: request(), messages: [] }, ctx));
			}
		}

		expect(answers).toEqual([undefined, undefined]);
	});

	it("breaks no turn where its file can't be written", async () => {
		writeFileSync(join(root(), "state"), "a file where the state folder goes");
		const { pi, fire, ctx, said } = session("fenced");
		const count = registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);

		for (let rest = 0; rest < 4; rest += 1) {
			await turn(fire, ctx, request());
			await wait(6 * MINUTE);
		}
		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(raised).toEqual([]);
		expect(said).toEqual([]);
	});

	it("breaks no turn where the session's log can't be read", async () => {
		const { pi, fire, ctx } = session("stale");
		const count = registerWarmerCount(pi);
		await fire("session_start", { reason: "startup" }, ctx);
		await turn(fire, ctx, request());
		await wait(6 * MINUTE);
		ctx.sessionManager.getEntries = () => {
			throw new Error("the context is stale after session replacement");
		};

		await fire("agent_start", {}, ctx);
		await count.counted();

		expect(kept()).toEqual([]);
	});
});

describe("the extension", () => {
	it("registers the warmer's count and nothing a model sees", () => {
		const pi: FakePi = fakePi();

		firingsWorkflow(pi);

		expect([...pi.recorded.handlers.keys()].sort()).toEqual([
			"agent_end",
			"agent_settled",
			"agent_start",
			"before_provider_request",
			"context",
			"model_select",
			"session_compact",
			"session_shutdown",
			"session_start",
			"session_tree",
			"thinking_level_select",
		]);
		expect(pi.recorded.tools).toEqual([]);
		expect(pi.recorded.commands.size).toBe(0);
	});

	it("reads the harness's warms by the name idle warming writes them under", () => {
		expect(HARNESS_WARM).toBe(WARM_ENTRY);
	});
});
