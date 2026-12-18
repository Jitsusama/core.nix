/**
 * The mesh's two roads to the person, `mesh_wait` and `show_person`,
 * in a session started as a rehearsal: refused before anything is
 * kept, as where a start has no person; and what `mesh_groups` says
 * of a peer whose want is a rehearsal's.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { wantsText } from "../../../extensions/mesh-workflow/tools/groups.ts";
import { registerTools } from "../../../extensions/mesh-workflow/tools.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	REHEARSAL,
} from "../../../lib/internal/session/rehearsal.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";

interface Tool {
	name: string;
	execute: (
		id: string,
		params: unknown,
	) => Promise<{ content: { type: string; text: string }[] }>;
}

/** What a tool of the mesh's answers a call, through a pi off the mesh. */
async function called(name: string, params: unknown): Promise<string> {
	const tools = new Map<string, Tool>();
	const pi = {
		registerTool: (tool: Tool) => tools.set(tool.name, tool),
		on: () => undefined,
		sendMessage: () => undefined,
		events: { on: () => () => {}, emit: () => {} },
	};
	// The fake implements only what registerTools calls.
	registerTools(pi as unknown as ExtensionAPI, () => undefined);
	const result = await tools.get(name)?.execute("t1", params);
	return result?.content[0]?.text ?? "";
}

const WAIT = {
	id: "login",
	title: "Sign in to the registry",
	why: "Only the person has the account",
	minutes: 2,
};

const LOOK = {
	kind: "page",
	target: "https://example.test/page",
	title: "The page",
	happened: "The page was drawn.",
	matters: "It shows what was found.",
	act: "Just See",
};

beforeEach(async () => {
	forgetRehearsal();
	await learnRehearsal(
		{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
		async () => true,
	);
});

afterEach(() => {
	forgetRehearsal();
});

describe("the mesh's roads to the person in a rehearsal", () => {
	it("refuses a to-do laid on the person", async () => {
		expect(await called("mesh_wait", WAIT)).toContain(REHEARSAL);
	});

	it("refuses a look laid for the person", async () => {
		expect(await called("show_person", LOOK)).toContain(REHEARSAL);
	});

	// What stands from before the word was learnt can still be cleared.
	it("leaves a look's taking back and a to-do's settling as they were", async () => {
		expect(
			await called("show_person", { ...LOOK, withdraw: true }),
		).not.toContain(REHEARSAL);
		expect(
			await called("mesh_wait", { id: "login", done: true }),
		).not.toContain(REHEARSAL);
	});

	it("leaves a message to a peer as it was", async () => {
		expect(
			await called("mesh_send", { intent: "fyi", text: "hello" }),
		).not.toContain(REHEARSAL);
	});
});

describe("the peers mesh_groups says wait on their person", () => {
	const since = "2026-12-18T16:00:00.000Z";
	/** A peer whose presence says a question, with `more` on the want. */
	const waiting = (address: string, more: object = {}) =>
		({
			session: `session-${address}`,
			addresses: [address],
			wants: {
				id: `question@${since}`,
				kind: "question",
				since,
				said: "Which scope?",
				...more,
			},
		}) as unknown as Presence;

	it("names a peer whose want is its person's, and none whose want is a rehearsal's", () => {
		const text = wantsText([
			waiting("WCJQSG"),
			waiting("P9R1KI", { rehearsal: true }),
		]);

		expect(text).toContain("Waiting on their person:");
		expect(text).toContain("WCJQSG: asked");
		expect(text).not.toContain("P9R1KI");
	});

	it("says no such section where only a rehearsal waits", () => {
		expect(wantsText([waiting("P9R1KI", { rehearsal: true })])).toBe("");
	});
});
