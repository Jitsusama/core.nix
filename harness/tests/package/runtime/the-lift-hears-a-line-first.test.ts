/**
 * What lifts a rehearsal's word hears a line before any other
 * extension does.
 *
 * A line the person types in a rehearsal's window ends the rehearsal
 * before anything else is done with the line
 * (`extensions/away-workflow/rehearsal.ts`), so nothing that handles
 * it reads the session as one: the done chime's, say, would stay
 * silent for the run their own line began. pi hands a line to each
 * extension in the order it loaded them, which is the order of their
 * folders' names, and to an extension's handlers in the order they
 * were added. The away workflow adds the lift's first, as
 * `tests/extensions/away-workflow/starts/wiring.test.ts` holds; this
 * keeps a folder named before it from listening for a line, and the
 * library from adding a listener on some extension's behalf, where
 * nothing else would notice that the lift had come second.
 */

import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

/** The folder whose first listener lifts the word. */
const THE_LIFT = "away-workflow";

const HEARS_A_LINE = /\.on\(\s*["'`]input["'`]/;

/** The code files under `folder` that listen for a line, by their path from the root. */
function hearing(folder: string): string[] {
	return readdirSync(join(ROOT, folder), {
		recursive: true,
		withFileTypes: true,
	})
		.filter((entry) => entry.isFile() && /\.(ts|mts|mjs)$/.test(entry.name))
		.map((entry) => relative(ROOT, join(entry.parentPath, entry.name)))
		.filter((file) =>
			HEARS_A_LINE.test(readFileSync(join(ROOT, file), "utf8")),
		);
}

describe("the line that lifts a rehearsal's word", () => {
	it("is heard by no extension whose folder is named before the away workflow's", () => {
		const before = readdirSync(join(ROOT, "extensions"), {
			withFileTypes: true,
		})
			.filter((entry) => entry.isDirectory() && entry.name < THE_LIFT)
			.map((entry) => join("extensions", entry.name));

		expect(before, "folders pi loads before it").not.toEqual([]);
		expect(
			before.flatMap(hearing),
			"files listening for a line ahead of the lift",
		).toEqual([]);
	});

	it("is heard by no listener the library adds for an extension", () => {
		expect(hearing("lib"), "library files listening for a line").toEqual([]);
	});
});
