/**
 * The stand-in pi and session the trigger's tests drive the compaction
 * workflow with. The workflow is handed in, since each test file mocks
 * what it imports before importing it.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../../../lib/internal/record.ts";
import { endTurn } from "../../support/turn-end.ts";

type Handler = (event: unknown, ctx: unknown) => unknown;
type CompactOptions = { onComplete?: () => void; onError?: (e: Error) => void };

/** The compaction workflow, as its extension file exports it. */
export type Workflow = (pi: ExtensionAPI) => void;

export function activate(workflow: Workflow) {
	const handlers = new Map<string, Handler[]>();
	const listeners = new Map<string, Array<(data: unknown) => void>>();
	const resumed: unknown[] = [];
	const entries: Array<{ type: string; data: unknown }> = [];
	const pi = {
		events: {
			on: (channel: string, h: (data: unknown) => void) =>
				listeners.set(channel, [...(listeners.get(channel) ?? []), h]),
			emit: (channel: string, data: unknown) => {
				for (const h of listeners.get(channel) ?? []) h(data);
			},
		},
		on: (name: string, handler: Handler) =>
			handlers.set(name, [...(handlers.get(name) ?? []), handler]),
		appendEntry: (type: string, data: unknown) => entries.push({ type, data }),
		registerCommand: () => {},
		sendMessage: () => {},
		sendUserMessage: (text: unknown) => resumed.push(text),
	};
	workflow(pi as unknown as ExtensionAPI);
	const fire = async (name: string, event: unknown, ctx: unknown) => {
		let result: unknown;
		for (const h of handlers.get(name) ?? []) result = await h(event, ctx);
		return result;
	};
	return { fire, resumed, handlers, entries };
}

export const userEntry = {
	type: "message",
	id: "u1",
	message: {
		role: "user",
		content: [{ type: "text", text: "go" }],
		timestamp: 1,
	},
};
export const replyEntry = {
	type: "message",
	id: "a1",
	message: {
		role: "assistant",
		content: [{ type: "text", text: "done" }],
		api: "anthropic-messages",
		provider: "anthropic",
		model: "claude-opus-5-5",
		usage: {},
		stopReason: "stop",
		timestamp: 2,
	},
};

/**
 * A session whose size, idleness and branch the test moves. A context
 * that changes size has had an entry appended, so setting `tokens` moves
 * the leaf onto a fresh copy of the branch's last entry, as pi's append
 * would.
 */
export function session() {
	let tokens = 60_000;
	let appended = 0;
	const state = {
		get tokens() {
			return tokens;
		},
		set tokens(size: number) {
			tokens = size;
			const last = state.branch.at(-1);
			if (state.leaf === null || !isEntry(last)) return;
			appended += 1;
			const id = `${last.id}.${appended}`;
			state.branch = [...state.branch.slice(0, -1), { ...last, id }];
			state.leaf = id;
		},
		asks: 0,
		idle: false,
		branch: [userEntry] as unknown[],
		leaf: "u1" as string | null,
		compactions: [] as CompactOptions[],
	};
	const ctx = {
		mode: "rpc",
		hasUI: false,
		model: {
			id: "claude-opus-5-5",
			api: "anthropic-messages",
			provider: "anthropic",
			maxTokens: 128_000,
			cost: { input: 4, output: 20, cacheRead: 0.2, cacheWrite: 5 },
		},
		getContextUsage: () => {
			state.asks += 1;
			return {
				tokens: state.tokens,
				contextWindow: WINDOW,
				percent: (100 * state.tokens) / WINDOW,
			};
		},
		isIdle: () => state.idle,
		hasPendingMessages: () => false,
		compact: (options: CompactOptions) => state.compactions.push(options),
		modelRegistry: {
			getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "k", headers: {} }),
		},
		sessionManager: {
			getBranch: () => state.branch,
			getLeafId: () => state.leaf,
			getSessionId: () => "s1",
		},
	};
	return { state, ctx };
}

/** The context window the stand-in session's usage is a share of. */
const WINDOW = 1_000_000;

function isEntry(
	value: unknown,
): value is Record<string, unknown> & { id: string } {
	return isRecord(value) && typeof value.id === "string";
}

export const payload = {
	model: "claude-opus-5-5",
	messages: [{ role: "user", content: [{ type: "text", text: "go" }] }],
};

export const ranTools = { message: {}, toolResults: [{}] };

/**
 * A session at 300k after a 60k first turn, short retention: each turn
 * pays (300k - 90k kept) x $0.20/M = $0.042 in rent, against a cost of
 * $0.312 summary + $0.432 rewrite + $0.189 re-fetching = $0.933, so the
 * twenty-third turn at 300k is the first the rent covers it.
 *
 * With nothing sent, the conversation provider declines and pi's
 * summariser would write it, reading the context uncached: the summary
 * is $1.20 + $0.252 and the whole $2.073, so it is the fiftieth.
 */
export async function toTheEdge(workflow: Workflow, withSentRequest: boolean) {
	const { fire, resumed, entries } = activate(workflow);
	const { state, ctx } = session();
	await fire("session_start", { reason: "startup" }, ctx);
	if (withSentRequest) await fire("before_provider_request", { payload }, ctx);
	state.branch = [userEntry, replyEntry];
	state.leaf = "a1";
	await endTurn(fire, ranTools, ctx);
	state.tokens = 300_000;
	const short = withSentRequest ? 22 : 49;
	for (let turn = 0; turn < short; turn++) await endTurn(fire, ranTools, ctx);
	return { fire, resumed, entries, state, ctx };
}
