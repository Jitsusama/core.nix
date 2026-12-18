/**
 * A question in a session whose pi draws nothing is said whole with its
 * want, and answered by the want's id: its title, every line of its
 * content as written, and the choices its asker named. What is checked
 * is what the session says on its bus and what the prompt answers its
 * caller; the node and whatever draws the panel are stood in for by
 * the answer they would send. A prompt that names no choices, a gate,
 * is not said by `promptSingle`, and answers as cancelled; a gate its
 * asker has said as an approval offers going ahead and each of its own
 * actions, and answers as its panel would to Enter or that action's
 * key.
 */

import {
	type ExtensionContext,
	initTheme,
	type Theme,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeAll, beforeEach, describe, expect, it } from "vitest";
import { boundWithNoScreen } from "../../../../lib/internal/session/no-screen.ts";
import { PANEL_BODY_CHARS } from "../../../../lib/internal/session/said-panel.ts";
import { UNVOUCHED } from "../../../../lib/internal/session/took.ts";
import {
	answerWant,
	type GivenAnswer,
	type WantEvent,
	wantId,
} from "../../../../lib/internal/session/wants.ts";
import { renderMarkdown } from "../../../../lib/ui/content-renderer.ts";
import { closeEveryPanel } from "../../../../lib/ui/panel/panel-registry.ts";
import { approvalSaid } from "../../../../lib/ui/panel/panel-said.ts";
import { promptSingle } from "../../../../lib/ui/panel.ts";
import { HSCROLL_CONTENT_WIDTH } from "../../../../lib/ui/scroll-region.ts";
import type { SinglePromptConfig } from "../../../../lib/ui/types.ts";
import {
	answerStanding,
	forgetHeard,
	hearWants,
	standingWant,
} from "../../../support/heard-wants.ts";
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
const standing = () => standingWant(heard);

/** Answer the standing want as its reader would, naming the raising it read. */
const answer = (given: GivenAnswer) => answerStanding(heard, given);

beforeAll(() => {
	// Prose is laid with pi's own theme for markdown.
	initTheme();
});

beforeEach(() => {
	heard = hearWants();
});

afterEach(() => {
	forgetHeard();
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

/** A gate over `more`: a panel of key actions, as a guard's is. */
function gate(more: Partial<SinglePromptConfig> = {}): SinglePromptConfig {
	return {
		title: "Risky Command",
		content: () => ["git rebase main"],
		actions: [{ key: "r", label: "Reject" }],
		...more,
	};
}

/** What a gate of one action, Reject, offers its person. */
const GATE_CHOICES = [
	{ value: "approve", label: "Approve" },
	{ value: "r", label: "Reject" },
];

describe("a gate said as an approval in a session bound with no screen", () => {
	it("says what it asks whole at once, and going ahead answers as Enter does", async () => {
		boundWithNoScreen();
		const whole = "Runs `git rebase main`.\n\nIt rewrites what is pushed.";
		const asked = approvalSaid(screenless(), gate(), whole);

		expect(standing(), "said with all its person judges it by").toEqual({
			kind: "approval",
			since: expect.any(String),
			said: "Risky Command",
			asked: whole,
			ask: { choices: GATE_CHOICES, raised: expect.any(Number) },
			panel: { title: "Risky Command", body: ["git rebase main"] },
		});
		expect(answer({ value: "approve" }), "the gate takes it").toBe(true);
		await expect(asked, "as Enter on its panel").resolves.toEqual({
			type: "action",
			key: "__enter__",
		});
		expect(heard.at(-1), "the want ends").toEqual({
			kind: "approval",
			said: null,
		});
	});

	it("says when its act first stood, where its asker's closer says one", async () => {
		boundWithNoScreen();
		const firstSince = new Date(Date.now() - 83 * 60_000).toISOString();
		const closer = {
			signal: new AbortController().signal,
			verdict: "",
			firstSince,
		};
		const asked = approvalSaid(screenless(), { ...gate(), closer });

		expect(
			standing(),
			"aged from before its session began again",
		).toMatchObject({ kind: "approval", said: "Risky Command", firstSince });
		answer({ value: "r" });
		await asked;
	});

	it("answers one of the gate's own actions as its key would", async () => {
		boundWithNoScreen();
		const asked = approvalSaid(screenless(), gate());

		expect(answer({ value: "r" }), "a no is an answer too").toBe(true);
		await expect(asked).resolves.toEqual({ type: "action", key: "r" });
	});

	it("takes no value the gate didn't name, no words, and no answer naming no raising", async () => {
		boundWithNoScreen();
		const asked = approvalSaid(screenless(), gate());
		const want = standing();
		const id = wantId(want.kind, want.since);

		expect(answer({ value: "yes" }), "a value it didn't name").toBe(false);
		expect(answer({ other: "go on" }), "words").toBe(false);
		expect(answerWant(id, { value: "approve" }), "no raising").toBe(false);
		expect(standing(), "and it still stands").toBe(want);
		answer({ value: "r" });
		await asked;
	});

	it("takes no answer nobody gave at a window of the person's own, and still stands", async () => {
		boundWithNoScreen();
		const asked = approvalSaid(screenless(), gate());
		const want = standing();
		const yes = { value: "approve" };

		expect(answerStanding(heard, yes, {}), "read by its name").toBe(UNVOUCHED);
		expect(
			answerStanding(heard, yes, { asked: {} }),
			"his login, at no window",
		).toBe(UNVOUCHED);
		expect(
			answerStanding(heard, yes, { asked: { surface: "page" }, page: true }),
			"a page, which proves no key of his",
		).toBe(UNVOUCHED);
		expect(standing(), "and it still stands").toBe(want);
		expect(answer(yes), "given at his window").toBe(true);
		await asked;
	});

	it("says how many lines of its panel it left out", async () => {
		boundWithNoScreen();
		const line = "x".repeat(999);
		const fit = Math.floor(PANEL_BODY_CHARS / (line.length + 1));
		const asked = approvalSaid(
			screenless(),
			gate({ content: () => Array.from({ length: fit + 3 }, () => line) }),
		);

		expect(standing().panel?.cut, "what he approves unseen").toBe(3);
		answer({ value: "r" });
		await asked;
	});

	it("comes down unanswered when its asker takes it back, and is raised anew if asked again", async () => {
		boundWithNoScreen();
		const back = new AbortController();
		const closer = { signal: back.signal, verdict: "taken back" };
		const asked = approvalSaid(screenless(), gate({ closer }));
		const first = standing();

		back.abort();

		await expect(asked, "as Escape would").resolves.toBeNull();
		expect(heard.at(-1)).toEqual({ kind: "approval", said: null });
		expect(
			answerWant(
				wantId(first.kind, first.since),
				{ value: "approve" },
				undefined,
				first.ask?.raised,
			),
			"nothing takes a yes to the one taken back",
		).toBe(false);

		// The same call made again is another raising, so a yes that
		// named the first is no yes to it.
		const again = approvalSaid(screenless(), gate());
		expect(standing().ask?.raised, "a raising of its own").not.toBe(
			first.ask?.raised,
		);
		answer({ value: "r" });
		await again;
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
