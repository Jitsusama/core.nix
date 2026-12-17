/**
 * A reply read again before its person sees it, in real pi.
 *
 * The switch names the session, a line is typed, and the model answers
 * at length. The session is asked to read that draft again and writes a
 * second reply. On the screen the draft never shows, in any look taken
 * while it streams or after; the second reply does. A short answer, and
 * a session no switch names, are left as they were.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import conventionContext from "../../extensions/convention-context/index.ts";
import {
	rereadSwitch,
	WRITING,
} from "../../extensions/convention-context/reread.ts";
import { REREAD_TYPE } from "../../lib/prose/reread.ts";
import { bootPi, type PiSession, screenUntil, sleep } from "./pi-session.ts";

vi.setConfig({ testTimeout: 30_000 });

/** Slow enough that a long reply streams over a second or two. */
const TOKENS_PER_SECOND = 150;

/** How often the screen is read while a reply streams. */
const LOOK_MS = 10;

/** A reply long enough to be read again, every line of it marked. */
const DRAFT = Array.from(
	{ length: 12 },
	(_, line) => `MARK-draft-${line} one two three four five six seven eight.`,
).join("\n\n");

/** The reply written again: as long, so it streams as long and takes the draft's place. */
const SECOND = Array.from(
	{ length: 12 },
	(_, line) => `MARK-second-${line} one two three four five six seven eight.`,
).join("\n\n");

const ORIGINAL = process.env.XDG_STATE_HOME;
let state: string;
let pi: PiSession | undefined;

beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "reread-screen-"));
	process.env.XDG_STATE_HOME = state;
	vi.spyOn(console, "error").mockImplementation(() => {});
});

afterEach(async () => {
	await pi?.stop();
	pi = undefined;
	if (ORIGINAL === undefined) delete process.env.XDG_STATE_HOME;
	else process.env.XDG_STATE_HOME = ORIGINAL;
	rmSync(state, { recursive: true, force: true });
	vi.restoreAllMocks();
});

/** Write the switch as `text`. */
function switchSays(text: string): void {
	mkdirSync(dirname(rereadSwitch()), { recursive: true });
	writeFileSync(rereadSwitch(), text);
}

/** Real pi with the extension, after one short run so it is seen to settle. */
async function booted(): Promise<PiSession> {
	const session = await bootPi({
		extensions: [{ name: "convention-context", factory: conventionContext }],
		tokensPerSecond: TOKENS_PER_SECOND,
	});
	session.answer("MARK-first-run");
	await session.prompt("hello");
	await screenUntil("the first run's answer", () =>
		session.onScreen("MARK-first-run"),
	);
	await screenUntil("the first run to settle", () => session.ctx().isIdle());
	return session;
}

/** What stands on screen while a reply streams, as the screen shows it. */
const STAND_IN = WRITING.replaceAll("_", "");

/**
 * Type `line`, and say which of `marks` showed at any look until `done`
 * did and the run settled.
 */
async function shownBefore(
	session: PiSession,
	line: string,
	marks: readonly string[],
	done: string,
): Promise<Set<string>> {
	const shown = new Set<string>();
	const look = async () => {
		for (const mark of marks)
			if ((await session.inBuffer(mark)) > 0) shown.add(mark);
	};
	await session.prompt(line);
	while (!(await session.onScreen(done))) {
		await look();
		// The pause is the point: the screen is looked at again and again
		// while the reply streams, to catch a draft in any frame.
		await sleep(LOOK_MS);
	}
	await screenUntil("the run to settle", () => session.ctx().isIdle());
	await look();
	return shown;
}

/** The messages the session's log holds of the ask to read again. */
function asks(session: PiSession): number {
	return session
		.ctx()
		.sessionManager.getBranch()
		.filter(
			(entry) =>
				entry.type === "custom_message" && entry.customType === REREAD_TYPE,
		).length;
}

describe("a long reply in a session the switch names", () => {
	it("is read again, and only the second reply reaches the screen", async () => {
		switchSays("all Ada\n");
		pi = await booted();
		pi.answer(DRAFT, SECOND);

		const shown = await shownBefore(
			pi,
			"where are we",
			["MARK-draft", STAND_IN],
			"MARK-second-11",
		);

		expect([...shown]).toEqual([STAND_IN]);
		expect(asks(pi)).toBe(1);
		expect(await pi.inBuffer(STAND_IN)).toBe(0);
	});

	it("is shown after all when the run is stopped before a second reply", async () => {
		switchSays("all Ada\n");
		pi = await booted();
		pi.answer(DRAFT, SECOND);
		const session = pi;

		await session.prompt("where are we");
		await screenUntil("the ask to read again", () => asks(session) === 1);
		await session.key("escape");
		await screenUntil("the run to settle", () => session.ctx().isIdle());

		await screenUntil("the draft on screen", () =>
			session.onScreen("MARK-draft-11"),
		);
		expect(await session.inBuffer("MARK-draft-11")).toBe(1);
		expect(await session.inBuffer("MARK-second-11")).toBe(0);
	});
});

describe("a reply left as it was", () => {
	it("is a short one", async () => {
		switchSays("all Ada\n");
		pi = await booted();
		pi.answer("MARK-short yes.");

		await pi.prompt("is it done");
		const session = pi;
		await screenUntil("the answer", () => session.onScreen("MARK-short"));
		await screenUntil("the run to settle", () => session.ctx().isIdle());

		expect(asks(pi)).toBe(0);
	});

	it("is any in a session no switch names", async () => {
		pi = await booted();
		pi.answer(DRAFT);

		await pi.prompt("where are we");
		const session = pi;
		await screenUntil("the reply", () => session.onScreen("MARK-draft-11"));
		await screenUntil("the run to settle", () => session.ctx().isIdle());

		expect(asks(pi)).toBe(0);
	});
});
