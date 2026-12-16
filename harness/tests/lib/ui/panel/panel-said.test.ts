/**
 * A question in a session whose pi draws nothing is said whole with its
 * want, and answered by the want's id: its title, every line of its
 * content as written, and the choices its asker named. What is checked
 * is what the session says on its bus and what the prompt answers its
 * caller; the node and whatever draws the panel are stood in for by
 * the answer they would send. A prompt that names no choices, a gate,
 * is not said, and answers as cancelled.
 */

import {
	createEventBus,
	type ExtensionContext,
	initTheme,
	type Theme,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeAll, beforeEach, describe, expect, it } from "vitest";
import {
	boundWithNoScreen,
	forgetNoScreen,
} from "../../../../lib/internal/session/no-screen.ts";
import { PANEL_BODY_CHARS } from "../../../../lib/internal/session/said-panel.ts";
import {
	answerWant,
	forgetWants,
	type GivenAnswer,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../../lib/internal/session/wants.ts";
import { renderMarkdown } from "../../../../lib/ui/content-renderer.ts";
import { closeEveryPanel } from "../../../../lib/ui/panel/panel-registry.ts";
import { promptSingle } from "../../../../lib/ui/panel.ts";
import { HSCROLL_CONTENT_WIDTH } from "../../../../lib/ui/scroll-region.ts";
import type { SinglePromptConfig } from "../../../../lib/ui/types.ts";
import { pinStdout } from "../pi-screen.ts";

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

/** The choices a question's asker names, as `ask` names its own. */
const ASK = {
	choices: [
		{ value: "keep", label: "Keep it", description: "It stays as it is." },
		{ value: "back", label: "Roll it back" },
	],
};

/** A question over `more`, its choices named as `ask` names them. */
function question(more: Partial<SinglePromptConfig> = {}): SinglePromptConfig {
	return {
		content: () => [],
		options: OPTIONS,
		want: { kind: "question", ask: ASK },
		...more,
	};
}

let heard: WantEvent[] = [];
let unpin: (() => void) | undefined;

/** The want standing, as last said. */
function standing(): Extract<WantEvent, { since: string }> {
	const last = heard.at(-1);
	if (!last || last.said === null) throw new Error("no want stands");
	return last;
}

/** Answer the standing want as its reader would, naming the raising it read. */
function answer(given: GivenAnswer): boolean | "line" {
	const want = standing();
	return answerWant(
		wantId(want.kind, want.since),
		given,
		undefined,
		want.ask?.raised,
	);
}

beforeAll(() => {
	// Prose is laid with pi's own theme for markdown.
	initTheme();
});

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
	unpin?.();
	unpin = undefined;
});

describe("a question in a session bound with no screen", () => {
	it("says its panel whole at once and takes a choice by its want's id", async () => {
		boundWithNoScreen();
		const asked = promptSingle(
			screenless(),
			question({
				title: "Roll the cache back?",
				content: (theme) => [
					theme.fg("accent", "The cache is three days old."),
					"",
					`  It holds ${theme.bold("412")} entries.   `,
				],
				want: {
					kind: "question",
					said: "Roll it back?",
					asked: "Roll it back?\n\nIt is three days old.",
					ask: { ...ASK, recommended: "keep" },
				},
			}),
		);

		expect(standing(), "said with no wait, as nobody is at a screen").toEqual({
			kind: "question",
			since: expect.any(String),
			said: "Roll it back?",
			asked: "Roll it back?\n\nIt is three days old.",
			ask: { ...ASK, recommended: "keep", raised: expect.any(Number) },
			panel: {
				title: "Roll the cache back?",
				body: ["The cache is three days old.", "", "  It holds 412 entries."],
			},
		});
		expect(answer({ value: "back" }), "the prompt takes it").toBe(true);
		await expect(asked, "answered as if picked").resolves.toEqual({
			type: "option",
			value: "back",
		});
		expect(heard.at(-1), "the want ends").toEqual({
			kind: "question",
			said: null,
		});
	});

	it("refuses a choice its asker didn't name, and an answer naming no raising", async () => {
		boundWithNoScreen();
		const asked = promptSingle(screenless(), question());
		const want = standing();
		const id = wantId(want.kind, want.since);

		expect(answer({ value: "neither" }), "a choice it didn't name").toBe(false);
		// With no screen the want is all its person read, so an answer
		// that doesn't say which raising it read could be one to a
		// question said before this one.
		expect(answerWant(id, { value: "keep" }), "naming no raising").toBe(false);
		expect(answer({ value: "keep" }), "naming its raising").toBe(true);
		await expect(asked).resolves.toEqual({ type: "option", value: "keep" });
	});

	it("says each line as written, to be wrapped by whoever draws it", async () => {
		boundWithNoScreen();
		// A host started in a terminal: prose is held to the screen it is
		// drawn on, and with none that would be this one.
		unpin = pinStdout(40, 20);
		const prose = Array.from({ length: 40 }, () => "seven").join(" ");
		const widths: number[] = [];
		const asked = promptSingle(
			screenless(),
			question({
				content: (theme, width) => {
					widths.push(width);
					return renderMarkdown(prose, theme, width);
				},
			}),
		);

		expect(widths, "laid at the width that wraps nothing").toEqual([
			HSCROLL_CONTENT_WIDTH,
		]);
		expect(standing().panel?.body, "one paragraph, one line").toEqual([
			` ${prose}`,
		]);
		answer({ value: "keep" });
		await asked;
	});

	it("takes his words as typed into the option that opens an editor", async () => {
		boundWithNoScreen();
		const asked = promptSingle(
			screenless(),
			question({
				options: [
					...OPTIONS,
					{ label: "Type something...", value: "__other__", opensEditor: true },
				],
				want: { kind: "question", ask: { ...ASK, allowOther: true } },
			}),
		);

		expect(answer({ other: "Shorter" }), "his own words are taken").toBe(true);
		await expect(asked).resolves.toEqual({
			type: "option",
			value: "__other__",
			editorText: "Shorter",
		});
	});

	it("stops at its bound and says how many lines it left out", async () => {
		boundWithNoScreen();
		const line = "x".repeat(999);
		const fit = Math.floor(PANEL_BODY_CHARS / (line.length + 1));
		const asked = promptSingle(
			screenless(),
			question({ content: () => Array.from({ length: fit + 7 }, () => line) }),
		);

		const panel = standing().panel;
		expect(panel?.body.length, "every line that fits").toBe(fit);
		expect(panel?.cut, "and the count of those that don't").toBe(7);
		answer({ value: "keep" });
		await asked;
	});

	it("answers as Escape would when its turn stops, and wants nothing more", async () => {
		boundWithNoScreen();
		const turn = new AbortController();
		const asked = promptSingle(screenless(turn.signal), question());
		const want = standing();

		turn.abort();

		await expect(asked).resolves.toBeNull();
		expect(heard.at(-1)).toEqual({ kind: "question", said: null });
		expect(
			answerWant(
				wantId(want.kind, want.since),
				{ value: "keep" },
				undefined,
				want.ask?.raised,
			),
			"nothing takes one",
		).toBe(false);

		// One asked after its turn stopped would wait on a signal that
		// has already fired, with its want standing.
		heard = [];
		await expect(
			promptSingle(screenless(turn.signal), question()),
		).resolves.toBeNull();
		expect(heard, "and says nothing").toEqual([]);
	});

	it("answers as Escape would when its session ends", async () => {
		boundWithNoScreen();
		const asked = promptSingle(screenless(), question());

		expect(closeEveryPanel(), "it is one of the session's panels").toBe(1);

		await expect(asked).resolves.toBeNull();
		expect(heard.at(-1)).toEqual({ kind: "question", said: null });
	});

	it("comes down unanswered when what closes it from outside fires", async () => {
		boundWithNoScreen();
		const parked = new AbortController();
		let shown = 0;
		const asked = promptSingle(
			screenless(),
			question({
				closer: {
					signal: parked.signal,
					verdict: "parked",
					shown: () => {
						shown += 1;
					},
				},
			}),
		);
		expect(shown, "counted as shown from when it is said").toBe(1);

		parked.abort();

		await expect(asked).resolves.toBeNull();
	});
});

describe("a prompt with no interface that is not said", () => {
	it("answers as cancelled where it is a gate, whose approval no want offers", async () => {
		boundWithNoScreen();
		const gates: SinglePromptConfig[] = [
			{ title: "Commit", content: () => ["never read"], actions: [] },
			{ title: "Commit", content: () => ["never read"], options: OPTIONS },
			// A gate that named choices would offer them to every reader of
			// its want, one that draws no panel among them.
			question({ want: { kind: "approval", ask: ASK } }),
		];

		for (const gate of gates) {
			await expect(promptSingle(screenless(), gate)).resolves.toBeNull();
		}
		expect(heard).toEqual([]);
	});

	it("answers as cancelled in a session not bound with no screen, as before", async () => {
		await expect(promptSingle(screenless(), question())).resolves.toBeNull();
		expect(heard).toEqual([]);
	});
});
