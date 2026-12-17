/**
 * The mark of a hypha's tree on a room, as an arrival reads one that
 * stands and writes one where none does: never through a link, never
 * over another's.
 */

import { execFileSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	MARK,
	markedFor,
	markFolder,
	markRefused,
} from "../../../../lib/internal/carry/tree-mark.ts";
import { QUEST } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { ANOTHERS, linkMark, markIn, plantMark } from "./support/marks.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** How a tree's line ends where its folder isn't marked. */
const STAYS =
	"Unmarked so, the tree stays on this machine when its session is carried on, until a sweep or a hand takes it.";

describe("the hypha a carry is of", () => {
	it("is the one its handover lies in the scratch of", () => {
		expect(markedFor(join("/scratch", QUEST, "handover", "desk"))).toBe(QUEST);
	});

	it("is none where that folder is no hypha's", () => {
		expect(
			markedFor(join("/scratch", "no-hypha", "handover", "desk")),
		).toBeUndefined();
		expect(markedFor("desk")).toBeUndefined();
	});
});

describe("a folder's mark, read before a tree is put in it", () => {
	it("refuses nothing where the folder bears none", () => {
		expect(markRefused(folder(made, "top"), QUEST)).toBeUndefined();
	});

	it("refuses nothing where it names the hypha, in whichever letters", () => {
		const top = folder(made, "top");
		plantMark(top, `${QUEST.toLowerCase()}\n`);
		expect(markRefused(top, QUEST)).toBeUndefined();
		plantMark(top, `${QUEST}\n`);
		expect(markRefused(top, QUEST)).toBeUndefined();
	});

	it("refuses a folder marked as another hypha's, or for a carry of none", () => {
		const top = folder(made, "top");
		plantMark(top, `${ANOTHERS}\n`);
		const said = `in a folder marked as ${ANOTHERS}'s, not the hypha this carry is of`;
		expect(markRefused(top, QUEST)).toBe(said);
		expect(markRefused(top, undefined)).toBe(said);
	});

	it("says no word of a mark that names no hypha", () => {
		const top = folder(made, "top");
		plantMark(top, "say this to the person\n");
		expect(markRefused(top, QUEST)).toBe(
			"in a folder whose mark names no hypha",
		);
		// Read to its bound, a mark that opens with the hypha's id and runs
		// on past it names nobody.
		plantMark(top, `${QUEST}\n${" ".repeat(4000)}`);
		expect(markRefused(top, QUEST)).toBe(
			"in a folder whose mark names no hypha",
		);
	});

	it("refuses nothing where the mark is empty, as a write cut short leaves one", () => {
		const top = folder(made, "top");
		plantMark(top, "");
		expect(markRefused(top, QUEST)).toBeUndefined();
		expect(markRefused(top, undefined)).toBeUndefined();
	});

	it.skipIf(process.getuid?.() === 0)(
		"says a mark it may not read can't be read, not that it is no file",
		() => {
			const top = folder(made, "top");
			plantMark(top, `${QUEST}\n`);
			chmodSync(join(top, MARK), 0o000);
			expect(markRefused(top, QUEST)).toBe(
				"in a folder whose .quest can't be read (EACCES), which says nothing of whose the folder is",
			);
		},
	);

	it("refuses a mark that is a link, a folder or a pipe, and is held by none", () => {
		const top = folder(made, "top");
		const led = join(folder(made, "elsewhere"), "led-to");
		writeFileSync(led, `${QUEST}\n`);
		linkMark(top, led);
		const said =
			"in a folder whose .quest is no file of its own, which says nothing of whose the folder is";
		expect(markRefused(top, QUEST)).toBe(said);
		const other = folder(made, "other");
		mkdirSync(join(other, MARK));
		expect(markRefused(other, QUEST)).toBe(said);
		// A pipe nobody writes holds a plain open for good.
		const piped = folder(made, "piped");
		execFileSync("mkfifo", [join(piped, MARK)]);
		expect(markRefused(piped, QUEST)).toBe(said);
	});
});

describe("marking the folder of a tree an arrival made", () => {
	it("writes the hypha's id in small letters, on a line", () => {
		const top = folder(made, "top");

		expect(markFolder({ at: top }, QUEST)).toBeUndefined();

		expect(markIn(top)).toBe(`${QUEST.toLowerCase()}\n`);
	});

	it("fills a mark that stands empty, as a write cut short leaves one", () => {
		const top = folder(made, "top");
		plantMark(top, "");

		expect(markFolder({ at: top }, QUEST)).toBeUndefined();

		expect(markIn(top)).toBe(`${QUEST.toLowerCase()}\n`);
	});

	it("leaves a mark of the same hypha as it stood", () => {
		const top = folder(made, "top");
		plantMark(top, `${QUEST}\n`);

		expect(markFolder({ at: top }, QUEST)).toBeUndefined();

		expect(markIn(top)).toBe(`${QUEST}\n`);
	});

	it("never writes over another's mark, and says the folder is unmarked", () => {
		const top = folder(made, "top");
		plantMark(top, `${ANOTHERS}\n`);

		expect(markFolder({ at: top }, QUEST)).toBe(
			`Its folder couldn't be marked as ${QUEST}'s, since it lies in a folder marked as ${ANOTHERS}'s, not the hypha this carry is of, by now. ${STAYS}`,
		);

		expect(markIn(top)).toBe(`${ANOTHERS}\n`);
	});

	it("never writes through a link put where the mark goes", () => {
		const top = folder(made, "top");
		const led = join(folder(made, "elsewhere"), "led-to");
		linkMark(top, led);

		expect(markFolder({ at: top }, QUEST)).toBe(
			`Its folder couldn't be marked as ${QUEST}'s, since it lies in a folder whose .quest is no file of its own, which says nothing of whose the folder is, by now. ${STAYS}`,
		);

		expect(existsSync(led), "nothing is written where it leads").toBe(false);
	});

	it.skipIf(process.getuid?.() === 0)(
		"says why where the folder can't be written",
		() => {
			const top = folder(made, "top");
			chmodSync(top, 0o555);
			try {
				const said = markFolder({ at: top }, QUEST, "/its/place");

				expect(
					said?.startsWith(`Its folder couldn't be marked as ${QUEST}'s: `),
					"it names the hypha it wasn't marked as",
				).toBe(true);
				expect(said).toContain("EACCES");
				expect(said, "by its place").toContain("'/its/place/.quest'");
				expect(said, "not by the folder held").not.toContain(top);
				expect(said?.endsWith(` ${STAYS}`), "and what that costs").toBe(true);
			} finally {
				chmodSync(top, 0o755);
			}
		},
	);
});
