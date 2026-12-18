/**
 * A session parked past the hour its kept request lives still marks
 * where its last request ended as it wakes: the carry its neighbours
 * warmed on holds that request, so the first request after the wake
 * reaches the entry they kept warm however much was added since. A
 * carry nobody warmed on says nothing, its entry being gone.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	lastEndOfKept,
	registerLastEnd,
} from "../../../extensions/compaction-workflow/last-end.ts";
import { registerIdleWarming } from "../../../extensions/compaction-workflow/warm.ts";
import {
	readWarmingCarry,
	warmingCarryDir,
	writeWarmingCarry,
} from "../../../lib/internal/cache/warming-carry.ts";

const MINUTE = 60_000;
const MARK = { type: "ephemeral", ttl: "1h" };
const text = (words: string) => ({ type: "text", text: words });
const user = (...content: unknown[]) => ({ role: "user", content });
const answered = (...content: unknown[]) => ({ role: "assistant", content });
const marked = (words: string) => ({ ...text(words), cache_control: MARK });

type Handler = (event: unknown, ctx: unknown) => unknown;

/** What a process keeps of every session's last end, dropped as it ends. */
function endProcess(): void {
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("agentic-harness.compaction.last-end")
	];
}

beforeEach(() => {
	endProcess();
	vi.stubEnv("PI_COMPACTION_KEEP_REQUEST", "");
});
afterEach(() => vi.unstubAllEnvs());

/**
 * One process's copy of the marking and of idle warming, wired as the
 * workflow wires them, and how to fire its events in their order.
 */
function loaded() {
	const handlers = new Map<string, Handler[]>();
	const pi = {
		on: (name: string, handler: Handler) =>
			handlers.set(name, [...(handlers.get(name) ?? []), handler]),
		appendEntry: () => {},
	} as unknown as ExtensionAPI;
	registerLastEnd(pi);
	registerIdleWarming(pi, { enabled: async () => true, taken: lastEndOfKept });
	return async (name: string, event: unknown, ctx: unknown) => {
		let result: unknown;
		for (const handler of handlers.get(name) ?? []) {
			result = (await handler(event, ctx)) ?? result;
		}
		return result;
	};
}

const session = (id: string, model = "m") => ({
	mode: "tui",
	model: { api: "anthropic-messages", id: model, provider: "a" },
	isIdle: () => true,
	hasPendingMessages: () => false,
	sessionManager: { getSessionId: () => id, getLeafId: () => "leaf" },
});

/** A turn's request, as the session's copy sends it. */
async function sends(
	fire: ReturnType<typeof loaded>,
	id: string,
	messages: unknown[],
) {
	await fire("context", {}, session(id));
	const system = [{ ...text("You are pi."), cache_control: MARK }];
	const changed = await fire(
		"before_provider_request",
		{ payload: { model: "m", stream: true, system, messages } },
		session(id),
	);
	return changed as { messages: unknown[] } | undefined;
}

const opening = [user(text("go")), answered(text("gone")), user(marked("on"))];
/** Twenty-four blocks more than `opening`, as peers' messages that waited. */
const afterWake = [
	user(text("go")),
	answered(text("gone")),
	user(text("on")),
	...Array.from({ length: 23 }, (_, at) => user(text(`a peer said ${at}`))),
	user(marked("carry on")),
];

/**
 * A session that sent `opening`, settled and parked, its process
 * ended, with its carry saying it was sent ninety minutes ago and
 * last refreshed `refreshedAgo` ago.
 */
async function parked(id: string, refreshedAgo: number): Promise<void> {
	const earlier = loaded();
	await sends(earlier, id, opening);
	await earlier("after_provider_response", { status: 200 }, session(id));
	await earlier("agent_settled", {}, session(id));
	await earlier("session_shutdown", { reason: "quit" }, session(id));
	endProcess();
	const carry = readWarmingCarry(warmingCarryDir(), id);
	if (!carry) throw new Error("the park wrote no carry");
	writeWarmingCarry(warmingCarryDir(), {
		...carry,
		at: Date.now() - 90 * MINUTE,
		refreshedAt: Date.now() - refreshedAgo,
	});
}

describe("the last request's end, as a session parked past the hour wakes", () => {
	it("is marked from the carry its neighbours kept warm", async () => {
		await parked("01a27d63-0000-7000-8000-000000kestrel", 10 * MINUTE);

		const woken = loaded();
		const id = "01a27d63-0000-7000-8000-000000kestrel";
		await woken("session_start", { reason: "resume" }, session(id));

		expect((await sends(woken, id, afterWake))?.messages[2]).toEqual(
			user(marked("on")),
		);
	});

	it("is not marked from a carry whose entry has lapsed", async () => {
		await parked("01a27d63-0000-7000-8000-0000000osprey", 90 * MINUTE);

		const woken = loaded();
		const id = "01a27d63-0000-7000-8000-0000000osprey";
		await woken("session_start", { reason: "resume" }, session(id));

		expect(await sends(woken, id, afterWake)).toBeUndefined();
	});

	it("is not marked from a carry another model's entry was warmed for", async () => {
		const id = "01a27d63-0000-7000-8000-00000000skiff";
		await parked(id, 10 * MINUTE);

		const woken = loaded();
		await woken("session_start", { reason: "resume" }, session(id, "n"));

		expect(await sends(woken, id, afterWake)).toBeUndefined();
	});

	it("gives way to an end the process keeps already", async () => {
		const id = "01a27d63-0000-7000-8000-000000000tern";
		await parked(id, 10 * MINUTE);
		lastEndOfKept(id, { payload: { messages: [user(marked("go"))] } });

		const woken = loaded();
		await woken("session_start", { reason: "resume" }, session(id));

		const sent = await sends(woken, id, afterWake);
		expect(sent?.messages[0], "the end it kept").toEqual(user(marked("go")));
		expect(sent?.messages[2], "the carry's").toEqual(user(text("on")));
	});
});
