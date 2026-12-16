/**
 * A prompt in a session whose pi draws nothing is said whole with its
 * want, and answered by the want's id: its title, every line of its
 * content as written, and each thing it could be answered with. What is
 * checked is what the session says on its bus and what the prompt
 * answers its caller; the node and whatever draws the panel are stood
 * in for by the answer they would send.
 */

import {
	createEventBus,
	type ExtensionContext,
	type Theme,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forgetNoPerson,
	learnNoPerson,
} from "../../../lib/internal/session/no-person.ts";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../../lib/internal/session/no-screen.ts";
import { PANEL_BODY_CHARS } from "../../../lib/internal/session/said-panel.ts";
import {
	answerWant,
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";
import { closeEveryPanel } from "../../../lib/ui/panel/panel-registry.ts";
import { promptSingle } from "../../../lib/ui/panel.ts";
import { HSCROLL_CONTENT_WIDTH } from "../../../lib/ui/scroll-region.ts";

/** A theme that colours as a terminal's would, in escape sequences. */
const coloured = {
	fg: (_role: string, text: string) => `\u001b[36m${text}\u001b[39m`,
	bold: (text: string) => `\u001b[1m${text}\u001b[22m`,
} as unknown as Theme;

/** A session with no interface, as a host binds one with no screen. */
function screenless(signal?: AbortSignal): ExtensionContext {
	return {
		hasUI: false,
		signal,
		ui: { theme: coloured },
	} as unknown as ExtensionContext;
}

const OPTIONS = [
	{ label: "Keep it", value: "keep", description: "It stays as it is." },
	{ label: "Roll it back", value: "back" },
];
let heard: WantEvent[] = [];

/** The want standing, as last said. */
function standing(): Extract<WantEvent, { since: string }> {
	const last = heard.at(-1);
	if (!last || last.said === null) throw new Error("no want stands");
	return last;
}

/** The id an answer names the standing want by. */
function standingId(): string {
	const want = standing();
	return wantId(want.kind, want.since);
}

beforeEach(() => {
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
	forgetNoPerson();
});

describe("a prompt in a session bound with no screen", () => {
	it("says its panel whole at once and takes a choice by its want's id", async () => {
		boundWithNoScreen();
		const answer = promptSingle(screenless(), {
			title: "Roll the cache back?",
			content: (theme) => [
				theme.fg("accent", "The cache is three days old."),
				"",
				`  It holds ${theme.bold("412")} entries.   `,
			],
			options: OPTIONS,
			want: { kind: "question" },
		});

		expect(standing(), "said with no wait, as nobody is at a screen").toEqual({
			kind: "question",
			since: expect.any(String),
			said: "Roll the cache back?",
			ask: {
				choices: [
					{
						value: "keep",
						label: "Keep it",
						description: "It stays as it is.",
					},
					{ value: "back", label: "Roll it back" },
				],
				raised: expect.any(Number),
			},
			panel: {
				title: "Roll the cache back?",
				body: ["The cache is three days old.", "", "  It holds 412 entries."],
			},
		});
		const raised = standing().ask?.raised;
		expect(
			answerWant(standingId(), { value: "back" }, undefined, raised),
			"the prompt takes it",
		).toBe(true);
		await expect(answer, "answered as if picked").resolves.toEqual({
			type: "option",
			value: "back",
		});
		expect(heard.at(-1), "the want ends").toEqual({
			kind: "question",
			said: null,
		});
	});

	it("says each line as written, to be wrapped by whoever draws it", async () => {
		boundWithNoScreen();
		const widths: number[] = [];
		const answer = promptSingle(screenless(), {
			content: (_theme, width) => {
				widths.push(width);
				return ["a line"];
			},
			options: OPTIONS,
		});

		expect(widths, "laid at the width that wraps nothing").toEqual([
			HSCROLL_CONTENT_WIDTH,
		]);
		answerWant(standingId(), { value: "keep" });
		await answer;
	});

	it("offers Enter's approval and each action, answered by its key", async () => {
		boundWithNoScreen();
		const gate = () =>
			promptSingle(screenless(), {
				title: "Commit",
				content: () => ["fix(cache): drop stale rows"],
				actions: [{ key: "r", label: "Reject" }],
			});

		const approved = gate();
		expect(standing()).toMatchObject({
			kind: "approval",
			said: "Commit",
			ask: {
				choices: [
					{ value: "__enter__", label: "Approve" },
					{ value: "r", label: "Reject" },
				],
				allowOther: true,
			},
		});
		answerWant(standingId(), { value: "__enter__" });
		await expect(approved).resolves.toEqual({
			type: "action",
			key: "__enter__",
		});

		const rejected = gate();
		answerWant(standingId(), { value: "r" });
		await expect(rejected).resolves.toEqual({ type: "action", key: "r" });

		const redirected = gate();
		answerWant(standingId(), { other: "Say why the rows went stale" });
		await expect(redirected, "his words redirect it").resolves.toEqual({
			type: "redirect",
			note: "Say why the rows went stale",
		});
	});

	it("takes his words as typed into the option that opens an editor", async () => {
		boundWithNoScreen();
		const answer = promptSingle(screenless(), {
			content: () => [],
			options: [
				...OPTIONS,
				{ label: "Type something...", value: "__other__", opensEditor: true },
			],
			want: { kind: "question", said: "Keep the bar?" },
		});

		expect(standing().ask, "the editor's option is his words").toMatchObject({
			choices: [{ value: "keep" }, { value: "back" }],
			allowOther: true,
		});
		answerWant(standingId(), { other: "Shorter" });
		await expect(answer).resolves.toEqual({
			type: "option",
			value: "__other__",
			editorText: "Shorter",
		});
	});

	it("says the choices its asker named, as a prompt at a screen does", async () => {
		boundWithNoScreen();
		const ask = {
			choices: [{ value: "keep", label: "Keep the cache" }],
			recommended: "keep",
		};
		const answer = promptSingle(screenless(), {
			content: () => ["One line."],
			options: OPTIONS,
			want: { kind: "question", said: "Which?", asked: "Which?\n\nWhy?", ask },
		});

		expect(standing()).toMatchObject({
			said: "Which?",
			asked: "Which?\n\nWhy?",
			ask,
			panel: { body: ["One line."] },
		});
		expect(
			answerWant(standingId(), { value: "back" }),
			"a choice the ask doesn't name is refused",
		).toBe(false);
		answerWant(standingId(), { value: "keep" });
		await expect(answer).resolves.toEqual({ type: "option", value: "keep" });
	});

	it("stops at its bound and says how many lines it left out", async () => {
		boundWithNoScreen();
		const line = "x".repeat(999);
		const fit = Math.floor(PANEL_BODY_CHARS / (line.length + 1));
		const answer = promptSingle(screenless(), {
			content: () => Array.from({ length: fit + 7 }, () => line),
			options: OPTIONS,
		});

		const panel = standing().panel;
		expect(panel?.body.length, "every line that fits").toBe(fit);
		expect(panel?.cut, "and the count of those that don't").toBe(7);
		answerWant(standingId(), { value: "keep" });
		await answer;
	});

	it("answers as Escape would when its turn stops, and wants nothing more", async () => {
		boundWithNoScreen();
		const turn = new AbortController();
		const answer = promptSingle(screenless(turn.signal), {
			title: "Commit",
			content: () => [],
			actions: [],
		});
		const id = standingId();

		turn.abort();

		await expect(answer).resolves.toBeNull();
		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
		expect(answerWant(id, { value: "__enter__" }), "nothing takes one").toBe(
			false,
		);
	});

	it("answers as Escape would when its session ends", async () => {
		boundWithNoScreen();
		const answer = promptSingle(screenless(), {
			content: () => [],
			options: OPTIONS,
		});

		expect(closeEveryPanel(), "it is one of the session's panels").toBe(1);

		await expect(answer).resolves.toBeNull();
		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
	});

	it("comes down unanswered when what closes it from outside fires", async () => {
		boundWithNoScreen();
		const parked = new AbortController();
		let shown = 0;
		const answer = promptSingle(screenless(), {
			content: () => [],
			options: OPTIONS,
			closer: {
				signal: parked.signal,
				verdict: "parked",
				shown: () => {
					shown += 1;
				},
			},
		});
		expect(shown, "counted as shown from when it is said").toBe(1);

		parked.abort();

		await expect(answer).resolves.toBeNull();
	});
});

describe("a prompt with no interface that nobody would be shown", () => {
	it("answers as cancelled where its session has no person, whose want none reads", async () => {
		boundWithNoScreen();
		await learnNoPerson(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);

		const answer = promptSingle(screenless(), {
			title: "Commit",
			content: () => ["never read"],
			actions: [],
		});

		await expect(answer).resolves.toBeNull();
		expect(heard).toEqual([]);
	});

	it("answers as cancelled in a session not bound with no screen, as before", async () => {
		const answer = promptSingle(screenless(), {
			title: "Commit",
			content: () => ["never read"],
			actions: [],
		});

		await expect(answer).resolves.toBeNull();
		expect(heard).toEqual([]);
	});
});
