/**
 * Where the package's words speak of a day or a time for a session's
 * work, they say it is one the person passed in.
 *
 * The person, 16 December at 20:22Z: "dates should only be things
 * that I pass in, otherwise, work should be constantly moving towards
 * done. we need flow, not scheduling". The package read for every
 * place its words asked a session for a day found four: a hypha's
 * `due` and `eta` in the format skill and in the hypha tool's `find`,
 * which read as fields a session fills; the standing tool's guideline,
 * which told it to say when it waits on a time; and the nudge that
 * told a resting run to poll the clock. Each now says whose day it
 * is. The fields stay, since a date he gave needs somewhere to stand.
 *
 * They are in four files that no one change's tests reach together,
 * so they are held here, where every gate runs them.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { STANDING_TOOL } from "../../../extensions/standing-widget/tool-words.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");
const read = (path: string) => readFileSync(join(ROOT, path), "utf8");

/** Prose as one line, its wrapping undone. */
const unwrapped = (text: string) => text.replace(/\s*\n\s*/g, " ");

/** The line of a file that holds `words`. */
const lineWith = (path: string, words: string) =>
	read(path)
		.split("\n")
		.find((one) => one.includes(words)) ?? "";

describe("a hypha's due and eta", () => {
	const skill = unwrapped(read("skills/hypha-format/SKILL.md"));

	it("are said in the format skill to hold only a date the person passed in", () => {
		expect(skill).toContain(
			"- `due`/`eta`: optional dates, and only ones the person passed in: `due` the day he must have it by, `eta` the day he said he expects it.",
		);
	});

	it("are no day a session gives its own work, which the skill says instead", () => {
		expect(skill).toContain(
			"A session gives its work no day of its own: what is open is done now, waits on a named thing that is not the clock, is handed on or is dropped.",
		);
	});

	it("are said the same way where the hypha tool finds by them", () => {
		expect(
			lineWith("extensions/quest-workflow/wiring/parameters.ts", "due or eta"),
		).toContain(
			"due or eta (each a date the person passed in, never a session's own).",
		);
	});
});

describe("what a session says it waits on", () => {
	const line =
		STANDING_TOOL.promptGuidelines.find((one) =>
			one.startsWith("Call standing when"),
		) ?? "";

	it("is someone, a job, a merge or a machine in the standing tool's line", () => {
		expect(line).toContain(
			"when you start or stop waiting on someone, a job, a merge or a machine",
		);
	});

	it("is a time only as such a wait's bound, or one the person passed in", () => {
		expect(line).toContain(
			"(a time only as the bound of such a wait, or one the person passed in)",
		);
		expect(line).not.toMatch(/a job or a time/);
	});
});

describe("the waker a resting run is told to set", () => {
	it("polls the clock only for a time the person passed in", () => {
		const nudge = lineWith(
			"extensions/away-workflow/keep-going.ts",
			"a background poll of what you wait on",
		);
		expect(nudge).toContain(
			"(a loop checking a PR's state or main's head, or the clock only for a time the user passed in, run with background: true)",
		);
	});
});
