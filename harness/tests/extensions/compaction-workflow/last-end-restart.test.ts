/**
 * The marker kept where a session's last request ended outlives a
 * restart of pi: the request the session kept on disk says where it
 * ended, so the first request after the restart is marked there
 * however much was added while the session was down.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterAll, beforeEach, describe, expect, it } from "vitest";
import { conversationProvider } from "../../../extensions/compaction-workflow/conversation.ts";
import {
	lastEndLog,
	lastEndOfKept,
	registerLastEnd,
} from "../../../extensions/compaction-workflow/last-end.ts";

const MARK = { type: "ephemeral", ttl: "1h" };
const text = (words: string) => ({ type: "text", text: words });
const user = (...content: unknown[]) => ({ role: "user", content });
const answered = (...content: unknown[]) => ({ role: "assistant", content });
const marked = (words: string) => ({ ...text(words), cache_control: MARK });

type Handler = (event: unknown, ctx: unknown) => unknown;

const keptDir = mkdtempSync(join(tmpdir(), "last-end-restart-"));
afterAll(() => {
	rmSync(keptDir, { recursive: true, force: true });
});

/** What a process keeps of every session's last end, dropped as it ends. */
function endProcess(): void {
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("agentic-harness.compaction.last-end")
	];
}

beforeEach(() => {
	endProcess();
	rmSync(lastEndLog(), { force: true });
});

/**
 * One conversation's copy of the marking and of the keeping, wired as
 * the workflow wires them, and how to fire its events in their order.
 */
function loaded(keep = true) {
	const handlers = new Map<string, Handler[]>();
	const pi = {
		on: (name: string, handler: Handler) =>
			handlers.set(name, [...(handlers.get(name) ?? []), handler]),
	} as unknown as ExtensionAPI;
	registerLastEnd(pi);
	conversationProvider(pi, { keptDir, keep, taken: lastEndOfKept });
	return async (name: string, event: unknown, ctx: unknown) => {
		let result: unknown;
		for (const handler of handlers.get(name) ?? []) {
			result = (await handler(event, ctx)) ?? result;
		}
		return result;
	};
}

const session = (id: string) => ({
	sessionManager: { getSessionId: () => id, getLeafId: () => "leaf" },
	model: { api: "anthropic-messages", id: "m" },
});

/** A turn's request, as the session's copy sends it. */
async function sends(
	fire: ReturnType<typeof loaded>,
	id: string,
	messages: unknown[],
) {
	await fire("context", {}, session(id));
	const marked = await fire(
		"before_provider_request",
		{ payload: { model: "m", messages } },
		session(id),
	);
	return marked as { messages: unknown[] } | undefined;
}

const opening = [user(text("go")), answered(text("gone")), user(marked("on"))];
/** Twenty-four blocks more than `opening`, as peers' messages that waited. */
const afterRestart = [
	user(text("go")),
	answered(text("gone")),
	user(text("on")),
	...Array.from({ length: 23 }, (_, at) => user(text(`a peer said ${at}`))),
	user(marked("carry on")),
];

describe("the last request's end, across a restart of pi", () => {
	it("is marked in the session's first request after it", async () => {
		const earlier = loaded();
		await sends(earlier, "a", opening);
		await earlier("after_provider_response", { status: 200 }, session("a"));
		await earlier("session_shutdown", { reason: "quit" }, session("a"));
		endProcess();

		const restarted = loaded();
		await restarted("session_start", { reason: "resume" }, session("a"));

		expect((await sends(restarted, "a", afterRestart))?.messages[2]).toEqual(
			user(marked("on")),
		);
	});

	it("is another session's to nobody", async () => {
		const earlier = loaded();
		await sends(earlier, "a", opening);
		await earlier("session_shutdown", { reason: "quit" }, session("a"));
		endProcess();

		const restarted = loaded();
		await restarted("session_start", { reason: "resume" }, session("b"));

		expect(await sends(restarted, "b", afterRestart)).toBeUndefined();
	});

	it("is not kept where nothing is kept on disk", async () => {
		const earlier = loaded(false);
		await sends(earlier, "c", opening);
		await earlier("session_shutdown", { reason: "quit" }, session("c"));
		endProcess();

		const restarted = loaded(false);
		await restarted("session_start", { reason: "resume" }, session("c"));

		expect(await sends(restarted, "c", afterRestart)).toBeUndefined();
	});
});

describe("a request taken back from disk", () => {
	it("gives way to an end the process keeps already", async () => {
		const fire = loaded();
		await sends(fire, "d", opening);
		await fire("after_provider_response", { status: 200 }, session("d"));

		lastEndOfKept("d", { payload: { messages: [user(marked("go"))] } });

		expect((await sends(fire, "d", afterRestart))?.messages[2]).toEqual(
			user(marked("on")),
		);
	});

	it("that marked nothing leaves the next request as it is", async () => {
		const fire = loaded();

		lastEndOfKept("e", { payload: { messages: [user(text("go"))] } });

		expect(await sends(fire, "e", afterRestart)).toBeUndefined();
	});
});
