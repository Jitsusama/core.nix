/**
 * A session whose idle warming has begun, for the tests of what that
 * warming keeps, writes as it parks and hands to a carry: just enough
 * of pi to fire its events and answer on its bus, and the one request
 * it has sent and settled after.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

const hourly = { type: "ephemeral", ttl: "1h" };

/** The request such a session sent, kept for an hour. */
export const request = {
	model: "claude-opus-5-5",
	max_tokens: 128_000,
	stream: true,
	thinking: { type: "adaptive" },
	system: [{ type: "text", text: "You are pi.", cache_control: hourly }],
	messages: [{ role: "user", content: "go" }],
};

/** A session's bus: the last to listen on a channel hears what is said on it. */
export function bus() {
	const heard = new Map<string, (data: unknown) => void>();
	return {
		on: (channel: string, handler: (data: unknown) => void) => {
			heard.set(channel, handler);
			return () => heard.delete(channel);
		},
		emit: (channel: string, data: unknown) => heard.get(channel)?.(data),
	};
}

/** What registers idle warming: warm.ts's own, as the test imported it. */
type Registers = (
	pi: ExtensionAPI,
	deps: { enabled: () => Promise<boolean> },
) => unknown;

/**
 * The session `id` with warming registered by `registers`, having
 * sent {@link request} and settled. It answers what sends another
 * request, what fires one of pi's events on it, and its bus.
 */
export async function settledSession(registers: Registers, id: string) {
	const on = new Map<string, (event: unknown, ctx: unknown) => unknown>();
	const pi = {
		on: (name: string, handler: (event: unknown, ctx: unknown) => unknown) =>
			on.set(name, handler),
		appendEntry: () => {},
		events: bus(),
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
		sessionManager: { getSessionId: () => id },
	};
	registers(pi as unknown as ExtensionAPI, { enabled: async () => true });
	const fire = (name: string, event: unknown = {}) =>
		on.get(name)?.(event, ctx);
	const send = async (payload: unknown) => {
		await fire("context");
		await fire("before_provider_request", { payload });
		await fire("agent_settled");
	};
	await send(request);
	return { send, fire, events: pi.events };
}
