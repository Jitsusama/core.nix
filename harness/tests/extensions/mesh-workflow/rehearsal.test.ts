/**
 * The mesh's two roads to the person, `mesh_wait` and `show_person`,
 * in a session started as a rehearsal: refused before anything is
 * kept, as where a start has no person; and a rehearsal's landing,
 * which its repository's network hears and no list of the person's
 * keeps.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { registerTools } from "../../../extensions/mesh-workflow/tools.ts";
import { SESSION_LANDED } from "../../../lib/internal/session/landings.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	REHEARSAL,
} from "../../../lib/internal/session/rehearsal.ts";
import { ownPresence, sentOut, startSession } from "./support/mesh.ts";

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

describe("a landing of a session started as a rehearsal", () => {
	const page = "https://github.com/acme/widgets/pull/7";
	const merged = {
		at: "2026-12-18T16:00:00.000Z",
		ref: "widgets#7",
		what: "Count the Widgets Twice",
		person: "The count is right.",
		url: page,
	};
	/** The landings this session's presence keeps for its person's list. */
	const listed = () => ownPresence()?.landings?.map((one) => one.ref) ?? [];

	// The control: any other session's landing is kept for the list.
	it("is kept in the presence of a session that is none", async () => {
		forgetRehearsal();
		const { emit } = await startSession();

		emit(SESSION_LANDED, merged);

		expect(listed()).toEqual(["widgets#7"]);
	});

	it("is told to its repository's network and kept on no list", async () => {
		const { emit } = await startSession();

		emit(SESSION_LANDED, merged);

		expect(sentOut().map((note) => note.to)).toEqual([["#repo/widgets"]]);
		expect(listed()).toEqual([]);
	});
});
