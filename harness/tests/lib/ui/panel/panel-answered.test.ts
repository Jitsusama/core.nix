/**
 * Every answer to a gate's panel writes one entry in its session's file.
 *
 * On 17 December a write asked its person's leave, was let run by a
 * key in its window within the five seconds before a panel counts as
 * a want, and left no line anywhere: the session's file said neither
 * that a gate stood nor how it was passed, so nobody reading it later
 * could tell a pass from a gate that never asked. Every approval
 * passes `promptSingle` or `promptTabbed`, so the entry is written
 * there as the panel settles: which gate, what it gated, how long it
 * stood and by which road it was answered, never the person's words
 * nor the panel's body.
 *
 * These drive the real prompts on a real terminal's screen, through
 * pi's own mount (see `pi-screen.ts`), and read what the session's
 * sink was handed.
 */

import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { withCallSignal } from "../../../../lib/core/exec/index.ts";
import {
	type GuardReport,
	setGuardReportSink,
} from "../../../../lib/guardian/report.ts";
import { promptSingle, promptTabbed } from "../../../../lib/ui/panel.ts";
import type {
	PromptCloser,
	PromptGated,
	SinglePromptConfig,
} from "../../../../lib/ui/types.ts";
import { type PiScreen, pinStdout, piScreen } from "../pi-screen.ts";

const TITLE = "Run send_message";
const ENTER = "\r";
const ESCAPE = "\x1b";

/** A write's panel: Enter lets it run, a key of its own refuses it. */
const write = (more: Partial<SinglePromptConfig> = {}): SinglePromptConfig => ({
	title: TITLE,
	content: () => ["to #ops: the body nobody's entry may hold"],
	actions: [{ key: "r", label: "Reject" }],
	...more,
});

/** The gate naming itself and what it gates. */
const GATED: PromptGated = {
	gate: "writes",
	kind: "tool",
	name: "send_message",
};

/** What the session's sink was handed, oldest first. */
let entries: GuardReport[];
let screen: PiScreen;
let unpin: () => void;

beforeEach(() => {
	entries = [];
	setGuardReportSink((report) => entries.push(report));
	unpin = pinStdout(100, 24);
	screen = piScreen(100, 24);
});

afterEach(() => {
	setGuardReportSink(undefined);
	screen.stop();
	unpin();
});

/** Ask for `config`, answering once its panel has the screen. */
async function standing(config: SinglePromptConfig, call?: AbortSignal) {
	const ask = () => promptSingle(screen.ctx(), config);
	const answer = call ? withCallSignal(call, ask) : ask();
	expect(await screen.settled()).toContain("the body nobody");
	return { answer };
}

describe("a gate's panel answered by a key in its window", () => {
	it("writes one entry saying it was approved, how long it stood and by which road", async () => {
		const { answer } = await standing(write({ gated: GATED }));

		screen.terminal.press(ENTER);

		expect(await answer).toMatchObject({ type: "action" });
		expect(entries).toHaveLength(1);
		expect(entries[0]).toMatchObject({
			guard: "writes",
			kind: "approved",
			title: TITLE,
			counted: true,
			answered: { road: "window", kind: "tool", name: "send_message" },
		});
		expect(entries[0]?.answered?.waitedMs).toBeGreaterThanOrEqual(0);
	});

	it("says its guard keeps it to its window, where its closer says so", async () => {
		const closer: PromptCloser = {
			signal: new AbortController().signal,
			verdict: "closed",
			atWindow: true,
		};
		const { answer } = await standing(write({ gated: GATED, closer }));

		screen.terminal.press(ENTER);
		await answer;

		expect(entries).toHaveLength(1);
		expect(entries[0]?.answered).toMatchObject({
			road: "window",
			atWindow: true,
		});
	});

	it("says no such thing of a gate no guard keeps to its window", async () => {
		const { answer } = await standing(write({ gated: GATED }));

		screen.terminal.press(ENTER);
		await answer;

		expect(entries[0]?.answered, "no mark").not.toHaveProperty("atWindow");
	});

	it("holds neither the panel's body nor a word of the person's", async () => {
		const { answer } = await standing(write());

		screen.terminal.press(ENTER);
		await answer;

		expect(entries).toHaveLength(1);
		expect(entries[0]?.body, "the body stays out").toBeUndefined();
		expect(JSON.stringify(entries[0])).not.toContain("nobody's entry");
	});

	it("says the title is all it has where the gate named nothing", async () => {
		const { answer } = await standing(write());

		screen.terminal.press(ENTER);
		await answer;

		expect(entries[0]).toMatchObject({
			guard: "",
			kind: "approved",
			title: TITLE,
		});
		expect(entries[0]?.answered?.name, "nothing named").toBeUndefined();
	});

	it("says it was rejected where the person cancels it", async () => {
		const { answer } = await standing(write({ gated: GATED }));

		screen.terminal.press(ESCAPE);

		expect(await answer).toBeNull();
		expect(entries).toHaveLength(1);
		expect(entries[0]).toMatchObject({
			kind: "rejected",
			answered: { road: "window" },
		});
	});

	it("asks the gate whether the call runs, once, and says what it answered", async () => {
		const asked: unknown[] = [];
		const runs = (result: unknown): boolean => {
			asked.push(result);
			return false;
		};
		const { answer } = await standing(write({ gated: { ...GATED, runs } }));

		screen.terminal.press(ENTER);
		await answer;

		expect(asked).toHaveLength(1);
		expect(entries.map((entry) => entry.kind)).toEqual(["rejected"]);
	});

	it("hands back the person's answer where its entry can't be written", async () => {
		setGuardReportSink(() => {
			throw new Error("EACCES: the session's file");
		});
		const { answer } = await standing(write({ gated: GATED }));

		screen.terminal.press(ENTER);

		expect(await answer).toMatchObject({ type: "action" });
	});

	it("hands it back where the gate's own function throws, saying only what was picked", async () => {
		const runs = (): boolean => {
			throw new Error("the gate's own fault");
		};
		const { answer } = await standing(write({ gated: { ...GATED, runs } }));

		screen.terminal.press(ENTER);

		expect(await answer).toMatchObject({ type: "action" });
		expect(entries.map((entry) => entry.kind)).toEqual(["answered"]);
	});
});

describe("a gate's panel nobody answered", () => {
	it("writes one entry saying its call was stopped", async () => {
		const call = new AbortController();
		const { answer } = await standing(write({ gated: GATED }), call.signal);

		call.abort();

		expect(await answer).toBeNull();
		expect(entries).toHaveLength(1);
		expect(entries[0]).toMatchObject({
			guard: "writes",
			kind: "unanswered",
			answered: { road: "stop" },
		});
	});

	it("writes one entry where its call was stopped before it asked", async () => {
		const call = new AbortController();
		call.abort();

		const answer = await withCallSignal(call.signal, () =>
			promptSingle(screen.ctx(), write({ gated: GATED })),
		);

		expect(answer).toBeNull();
		expect(entries).toHaveLength(1);
		expect(entries[0]).toMatchObject({
			kind: "unanswered",
			answered: { road: "stop", waitedMs: 0 },
		});
	});

	it("writes one entry saying its asker's closer ended it", async () => {
		const closing = new AbortController();
		const closer: PromptCloser = { signal: closing.signal, verdict: "closed" };
		const { answer } = await standing(write({ gated: GATED, closer }));

		closing.abort();

		expect(await answer).toBeNull();
		expect(entries).toHaveLength(1);
		expect(entries[0]).toMatchObject({
			kind: "unanswered",
			answered: { road: "closer" },
		});
	});

	it("leaves the entry to an asker that follows the panel itself", async () => {
		const closing = new AbortController();
		const closer: PromptCloser = {
			signal: closing.signal,
			verdict: "taken back",
			listed: true,
		};
		const { answer } = await standing(write({ closer }));

		closing.abort();

		expect(await answer).toBeNull();
		expect(entries, "its asker writes the one entry").toEqual([]);
	});
});

describe("a panel that is no gate's", () => {
	it("writes no entry for a question", async () => {
		const { answer } = await standing(
			write({ want: { kind: "question", said: "Which one?" } }),
		);

		screen.terminal.press(ENTER);
		await answer;

		expect(entries).toEqual([]);
	});
});

describe("a gate's tabbed panel", () => {
	it("writes one entry once it is answered", async () => {
		const answer = promptTabbed(screen.ctx(), {
			title: "BATCH",
			gated: { gate: "batches" },
			items: [
				{
					label: "one",
					views: [{ key: "c", label: "Body", content: () => ["tab body"] }],
				},
			],
			actions: [{ key: "r", label: "Reject" }],
		});
		expect(await screen.settled()).toContain("tab body");

		screen.terminal.press(ESCAPE);

		expect(await answer).toBeNull();
		expect(entries).toHaveLength(1);
		expect(entries[0]).toMatchObject({
			guard: "batches",
			kind: "rejected",
			title: "BATCH",
			answered: { road: "window" },
		});
	});
});
