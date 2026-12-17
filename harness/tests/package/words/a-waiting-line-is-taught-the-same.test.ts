/**
 * A run rests `Waiting:` on a named peer, job, merge or machine, and
 * on a time only as the bound of such a wait or a time the person
 * passed in; the five places that teach the line say so the same way.
 *
 * The person, 16 December at 20:22Z: "i am finding that cells are way
 * too focused on dates. each time i find this, they get lazy and
 * don't work because they have put something off to a future date.
 * dates should only be things that I pass in, otherwise, work should
 * be constantly moving towards done. we need flow, not scheduling".
 * Until then each place let a run end `Waiting:` on "a named peer, job
 * or time", so a session could choose a day, name it and rest.
 *
 * Four of the places are read by a model: the away tool's guideline,
 * which every session reads, and the three notes away mode sends a
 * run. They are strings in four files, which a run of the changed
 * tests alone need not reach together, so they are held here, where
 * every gate runs them.
 */

import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { AWAY_TOOL } from "../../../extensions/away-workflow/tool-words.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");
const read = (path: string) => readFileSync(join(ROOT, path), "utf8");

/** Prose as one line, its wrapping and any comment's stars undone. */
const unwrapped = (text: string) => text.replace(/\s*\n[\s*]*/g, " ");

/** The away tool's one line on how a run ends. */
const line =
	AWAY_TOOL.promptGuidelines.find((one) =>
		one.startsWith("While away, end a run only"),
	) ?? "";

/** The line of a file that teaches the `Waiting:` ending. */
function taughtIn(path: string): string {
	return (
		read(path)
			.split("\n")
			.find((one) => one.includes("or `Waiting:` naming")) ?? ""
	);
}

const PLACES: [string, string][] = [
	["the away tool's line", line],
	["a nudge's rule", taughtIn("extensions/away-workflow/keep-going.ts")],
	[
		"the note that away is on",
		taughtIn("extensions/away-workflow/messages.ts"),
	],
	["the note to carry on", taughtIn("extensions/away-workflow/carry-on.ts")],
	[
		"the extension's README",
		unwrapped(read("extensions/away-workflow/README.md")),
	],
];

describe("what a run may rest `Waiting:` on", () => {
	it.each(PLACES)(
		"is a peer, a job, a merge or a machine in %s",
		(_where, text) => {
			expect(text).toContain("peer, job, merge or machine");
		},
	);

	it.each(PLACES)(
		"is a time only as such a wait's bound, or one the person passed in, in %s",
		(_where, text) => {
			expect(text).toMatch(
				/a time only as the bound of such a wait, or one (the user|you) passed in/,
			);
		},
	);

	// A copy left behind would teach the old rule to whoever reads it,
	// a model in a string or a person in a comment.
	it("is nowhere said to be a time alone", () => {
		const folders = ["extensions/away-workflow", "lib/internal/session"];
		const still = folders.flatMap((folder) =>
			readdirSync(join(ROOT, folder))
				.filter((name) => /\.(ts|md)$/.test(name))
				.filter((name) =>
					/\bjob,? or (a )?time\b/.test(unwrapped(read(join(folder, name)))),
				)
				.map((name) => join(folder, name)),
		);
		expect(still, "files that still say a job or a time").toEqual([]);
	});
});
