/**
 * How a file stands (lib/internal/carry/arrived-by.ts): what an
 * arrival writes down of a done file and a patch it read, so a
 * leaving can tell whether the file it finds under that name is the
 * one that was read. A release is let go on the word of a done file
 * only while that file stands as it did when the arrival read it
 * (given-back.ts), so a file written again, or another put under its
 * name, must stand otherwise, though it holds the same bytes.
 */

import { readFileSync, renameSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { standingOf } from "../../../../lib/internal/carry/arrived-by.ts";
import { folder, removeAll } from "./support/machines.ts";

/** The folders a case made, each gone after it. */
const made: string[] = [];
afterEach(() => removeAll(made));

describe("how a file stands", () => {
	it("is the same until it is written to or another is put in its place", () => {
		const dir = folder(made, "standing");
		const file = join(dir, "s-1.done.json");
		writeFileSync(file, "{}");
		const stood = standingOf(file);

		expect(standingOf(file), "looked at again").toBe(stood);
		expect(readFileSync(file, "utf8"), "read").toBe("{}");
		expect(standingOf(file), "after it was read").toBe(stood);

		writeFileSync(file, "{}");

		const written = standingOf(file);
		expect(written, "written again with the same bytes").not.toBe(stood);

		writeFileSync(join(dir, "other"), "{}");
		renameSync(join(dir, "other"), file);

		expect(standingOf(file), "another file under its name").not.toBe(written);
	});

	it("is none of a link, a folder or a name nothing lies at", () => {
		const dir = folder(made, "standing");
		writeFileSync(join(dir, "file"), "{}");
		symlinkSync(join(dir, "file"), join(dir, "link"));

		expect(standingOf(join(dir, "link")), "a link").toBeUndefined();
		expect(standingOf(dir), "a folder").toBeUndefined();
		expect(standingOf(join(dir, "none")), "nothing").toBeUndefined();
	});
});
