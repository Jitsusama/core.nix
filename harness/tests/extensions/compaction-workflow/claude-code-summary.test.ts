/**
 * The summary of a Claude Code session, written from the transcript it
 * last sent, through the model registry, ahead as well as on the spot.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it, vi } from "vitest";
import {
	CLAUDE_CODE_API,
	claudeCodeProvider,
} from "../../../extensions/compaction-workflow/claude-code-summary.ts";
import type { CompactionRequest } from "../../../lib/compaction/index.ts";

type Handler = (event: unknown, ctx: unknown) => Promise<unknown>;

const model = {
	id: "claude-opus-5-5",
	api: CLAUDE_CODE_API,
	provider: "claude-code",
	maxTokens: 128_000,
	contextWindow: 1_000_000,
	cost: { input: 4, output: 20, cacheRead: 0.2, cacheWrite: 5 },
};

const system = { role: "system", content: "You are pi.", timestamp: 0 };
const user = {
	type: "message",
	id: "u1",
	message: {
		role: "user",
		content: [{ type: "text", text: "go" }],
		timestamp: 1,
	},
};
const reply = {
	type: "message",
	id: "a1",
	message: {
		role: "assistant",
		content: [{ type: "text", text: "done" }],
		api: CLAUDE_CODE_API,
		provider: "claude-code",
		model: model.id,
		usage: {},
		stopReason: "stop",
		timestamp: 2,
	},
};

function setUp(
	answer: unknown = {
		stopReason: "stop",
		content: [{ type: "text", text: "## Goal\nship" }],
		usage: { output: 900 },
	},
) {
	const handlers = new Map<string, Handler[]>();
	const pi = {
		events: { emit: vi.fn(), on: vi.fn() },
		on: (name: string, h: Handler) =>
			handlers.set(name, [...(handlers.get(name) ?? []), h]),
		getThinkingLevel: () => "high",
	} as unknown as ExtensionAPI;
	const streamSimple = vi.fn().mockReturnValue({ result: async () => answer });
	const ctx = (leaf: string, branch: unknown[], on = model) =>
		({
			model: on,
			modelRegistry: { streamSimple, find: () => undefined, getAll: () => [] },
			sessionManager: {
				getLeafId: () => leaf,
				getBranch: () => branch,
				getSessionId: () => "s1",
			},
		}) as unknown as ExtensionContext;
	const fire = async (name: string, event: unknown, at: unknown) => {
		for (const h of handlers.get(name) ?? []) await h(event, at);
	};
	return { provider: claudeCodeProvider(pi), streamSimple, ctx, fire };
}

function request(
	ctx: ExtensionContext,
	overrides: Partial<CompactionRequest> = {},
): CompactionRequest {
	return {
		timing: "ahead",
		reason: "policy",
		ctx,
		branch: [user, reply] as never,
		coveredLeafId: "a1",
		hasPreviousSummary: false,
		focus: { contributed: [] },
		contextTokens: 300_000,
		expectedOutputTokens: 10_000,
		maxSummaryTokens: 51_200,
		...overrides,
	};
}

describe("the Claude Code summariser", () => {
	it("writes ahead from the transcript last sent, through the registry, with no session id", async () => {
		const { provider, streamSimple, ctx, fire } = setUp();
		const sent = [system, user.message];
		await fire("context_with_system", { messages: sent }, ctx("u1", [user]));

		const at = ctx("a1", [user, reply]);
		expect(provider.assess(request(at))).toMatchObject({ ok: true });
		const written = await provider.write(
			request(at),
			new AbortController().signal,
		);

		expect(written).toMatchObject({ ok: true, usage: { output: 900 } });
		expect(written.ok && written.text).toContain("## Goal\nship");
		const [asked, context, options] = streamSimple.mock.calls[0] ?? [];
		expect(asked).toBe(model);
		const roles = context.messages.map((m: { role: string }) => m.role);
		// The transcript as sent, the reply since, and the closing ask.
		expect(roles).toEqual(["system", "user", "assistant", "user"]);
		expect(context.messages[0]).toBe(system);
		expect(context.messages[3].content[0].text).toContain(
			"Write a structured context checkpoint summary",
		);
		expect(options.sessionId).toBeUndefined();
		expect(options.reasoning).toBe("high");
		expect(options.maxTokens).toBeLessThanOrEqual(51_200);
	});

	it("prices the summary at a cache read of the context and its output", async () => {
		const { provider, ctx, fire } = setUp();
		await fire(
			"context_with_system",
			{ messages: [system] },
			ctx("u1", [user]),
		);
		expect(provider.assess(request(ctx("a1", [user, reply])))).toEqual({
			ok: true,
			dollars: (300_000 * 0.2 + 10_000 * 20) / 1_000_000,
		});
	});

	it("declines a model of another API, leaving it to the conversation provider", async () => {
		const { provider, ctx, fire } = setUp();
		const other = { ...model, api: "anthropic-messages" };
		await fire(
			"context_with_system",
			{ messages: [system] },
			ctx("u1", [user], other),
		);
		expect(
			provider.assess(request(ctx("a1", [user, reply], other))),
		).toMatchObject({
			ok: false,
		});
	});

	it("declines before anything was sent, and after an overflow", async () => {
		const { provider, ctx, fire } = setUp();
		const at = ctx("a1", [user, reply]);
		expect(provider.assess(request(at))).toEqual({
			ok: false,
			reason: "nothing has been sent this session",
		});
		await fire(
			"context_with_system",
			{ messages: [system] },
			ctx("u1", [user]),
		);
		expect(provider.assess(request(at, { reason: "overflow" }))).toMatchObject({
			ok: false,
		});
	});

	it("declines once a compaction has landed, since what it kept is gone", async () => {
		const { provider, ctx, fire } = setUp();
		await fire(
			"context_with_system",
			{ messages: [system] },
			ctx("u1", [user]),
		);
		await fire(
			"session_compact",
			{ compactionEntry: {} },
			ctx("a1", [user, reply]),
		);
		expect(provider.assess(request(ctx("a1", [user, reply])))).toMatchObject({
			ok: false,
			reason: "nothing has been sent this session",
		});
	});

	it("answers a cut-off summary as capped, so the next is asked shorter", async () => {
		const { provider, ctx, fire } = setUp({
			stopReason: "length",
			content: [{ type: "text", text: "## Goal" }],
			usage: {},
		});
		await fire(
			"context_with_system",
			{ messages: [system] },
			ctx("u1", [user]),
		);
		expect(
			await provider.write(
				request(ctx("a1", [user, reply])),
				new AbortController().signal,
			),
		).toMatchObject({ ok: false, capped: true });
	});
});
