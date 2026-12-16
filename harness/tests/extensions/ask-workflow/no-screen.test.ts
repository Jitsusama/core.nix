/**
 * `ask` in a session whose pi draws nothing: one question is said whole
 * with its want, for the window that reads the session from its node to
 * draw, and answered by the want's id. The node and that window are
 * stood in for by the answer they would send.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	createEventBus,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import ask from "../../../extensions/ask-workflow/index.ts";
import { resetAway } from "../../../lib/internal/away/state.ts";
import { forgetNoPerson } from "../../../lib/internal/session/no-person.ts";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../../lib/internal/session/no-screen.ts";
import {
	answerWant,
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { closeEveryPanel } from "../../../lib/ui/panel/panel-registry.ts";

interface Tool {
	execute: (
		id: string,
		params: unknown,
		signal: undefined,
		onUpdate: undefined,
		ctx: unknown,
	) => Promise<{ content: { type: string; text: string }[] }>;
}

const SCOPE = {
	id: "scope",
	prompt: "The cache is three days old.\n\nWhich scope?",
	recommended: "large",
	options: [
		{ value: "small", label: "Small", description: "The stale rows alone." },
		{ value: "large", label: "Large" },
	],
};
const ORDER = {
	id: "order",
	prompt: "Which order?",
	options: [{ value: "first", label: "First" }],
};

/** A theme that colours nothing, as the question's words are checked plain. */
const plain = {
	fg: (_role: string, text: string) => text,
	bg: (_role: string, text: string) => text,
	bold: (text: string) => text,
	italic: (text: string) => text,
	underline: (text: string) => text,
	strikethrough: (text: string) => text,
};

let heard: WantEvent[] = [];
let scratch: string;

/** What `ask` answers its caller for `questions`, in a session with no interface. */
function asked(questions: unknown[]): Promise<string> {
	let tool: Tool | undefined;
	const pi = {
		on: () => undefined,
		registerTool: (definition: Tool) => {
			tool = definition;
		},
	};
	ask(pi as unknown as ExtensionAPI);
	if (!tool) throw new Error("ask registered no tool");
	return tool
		.execute("t1", { questions }, undefined, undefined, {
			hasUI: false,
			ui: { theme: plain },
			sessionManager: { getSessionId: () => "s-1" },
		})
		.then((result) => result.content[0]?.text ?? "");
}

/** The want standing, once one is said. */
async function standing(): Promise<Extract<WantEvent, { since: string }>> {
	await expect.poll(() => heard.at(-1)?.said ?? null).not.toBeNull();
	const last = heard.at(-1);
	if (!last || last.said === null) throw new Error("no want stands");
	return last;
}

beforeEach(() => {
	// A runtime folder whose shell says nothing, so the person is there,
	// and a state folder a parked question would be written under.
	scratch = mkdtempSync(join(tmpdir(), "ask-no-screen-"));
	vi.stubEnv("XDG_RUNTIME_DIR", scratch);
	vi.stubEnv("XDG_STATE_HOME", join(scratch, "state"));
	resetAway();
	forgetNoPerson();
	forgetWants();
	forgetNoScreen();
	const bus = createEventBus();
	heard = [];
	onWants(bus, (want) => heard.push(want));
	sessionWants().bind(bus);
});

afterEach(() => {
	closeEveryPanel();
	forgetWants();
	forgetNoScreen();
	vi.unstubAllEnvs();
	rmSync(scratch, { recursive: true, force: true });
});

describe("ask in a session bound with no screen", () => {
	it("says one question whole and takes the choice its want's id is answered with", async () => {
		boundWithNoScreen();
		const answer = asked([SCOPE]);

		const want = await standing();
		expect(want).toMatchObject({
			kind: "question",
			ask: {
				choices: [
					{
						value: "small",
						label: "Small",
						description: "The stale rows alone.",
					},
					{ value: "large", label: "Large" },
				],
				recommended: "large",
				allowOther: true,
			},
			// Each line keeps the margin its markdown is laid with.
			panel: {
				body: [" The cache is three days old.", "", " Which scope?"],
			},
		});
		answerWant(
			wantId(want.kind, want.since),
			{ value: "large" },
			undefined,
			want.ask?.raised,
		);

		await expect(answer).resolves.toBe("Q1: user selected: 2. Large");
	});

	it("takes the person's own words where the question allows them", async () => {
		boundWithNoScreen();
		const answer = asked([SCOPE]);

		const want = await standing();
		answerWant(
			wantId(want.kind, want.since),
			{ other: "Only today's rows" },
			undefined,
			want.ask?.raised,
		);

		await expect(answer).resolves.toBe("Q1: user wrote: Only today's rows");
	});

	it("tells the agent to ask several questions one at a time, which reaches the person", async () => {
		boundWithNoScreen();

		const told = await asked([SCOPE, ORDER]);

		expect(told).toContain("Ask each question in a call of its own");
		expect(told, "not that nobody can be asked").not.toContain(
			"UI not available",
		);
		expect(heard, "nothing is said that nobody could answer").toEqual([]);
	});

	it("still answers an error where nobody reads the session's panels", async () => {
		await expect(asked([SCOPE])).resolves.toContain("UI not available");
		expect(heard).toEqual([]);
	});
});
