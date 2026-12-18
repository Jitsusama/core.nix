/**
 * Who carries an ended cell's remains, kept as a tie in its own
 * hypha's record, where the record of open work reads it.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { parseQuestFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import { tiesFrom } from "../../../lib/internal/quest/fields/ties.ts";
import {
	type CellSeen,
	carriedSaid,
	carrierOf,
} from "../../../lib/mesh/remains-carried.ts";

const NOW = Date.parse("2026-12-18T19:01:00Z");

/** The hypha of the cell that ended, and of the one that answered. */
const ENDED = "QEST-20261216-IYHOH0";
const ANSWERED = "QEST-20261215-GEC99M";

let quests = "";
beforeEach(() => {
	quests = mkdtempSync(join(tmpdir(), "remains-carried-"));
});
afterEach(() => {
	rmSync(quests, { recursive: true, force: true });
});

/** A hypha's folder under the fixture's, its record written. */
function hypha(id: string, more = ""): string {
	const dir = join(quests, id);
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "README.md"),
		`---\nid: ${id}\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-12-16\nupdated: 2026-12-16\n${more}---\n# ${id}\n`,
	);
	return dir;
}

/** The record of the hypha at `dir`, as text. */
const readme = (dir: string) => readFileSync(join(dir, "README.md"), "utf8");

/** The ties the record of the hypha at `dir` keeps. */
function ties(dir: string) {
	const read = parseQuestFrontMatter(readme(dir));
	return tiesFrom(read?.frontMatter._extra?.ties).map(({ cause, to }) => ({
		cause,
		to,
	}));
}

/** The ended cell's end, the cell `taker` having answered its remains. */
const ended = (dir: string, taker: string, seen: readonly CellSeen[]) =>
	carriedSaid({ dir, own: ENDED, taker, seen, now: NOW });

describe("the hypha that carries an ended cell's remains", () => {
	it("is the one the answering cell's presence names", () => {
		const seen = [{ addresses: ["GEC99M"], quest: ANSWERED }];

		expect(carrierOf(seen, "GEC99M", ENDED)).toEqual({ hypha: ANSWERED });
	});

	it("is read past a presence of the same address that names no hypha", () => {
		const seen = [
			{ addresses: ["GEC99M"] },
			{ addresses: ["OTHER1", "GEC99M"], quest: ANSWERED },
		];

		expect(carrierOf(seen, "GEC99M", ENDED)).toEqual({ hypha: ANSWERED });
	});

	it("is none for a cell that extends no hypha, or names what is no hypha's id", () => {
		expect(carrierOf([{ addresses: ["GEC99M"] }], "GEC99M", ENDED)).toEqual({
			without: "none",
		});
		expect(
			carrierOf(
				[{ addresses: ["GEC99M"], quest: "somewhere" }],
				"GEC99M",
				ENDED,
			),
		).toEqual({ without: "none" });
	});

	it("is none for a cell no presence here speaks of", () => {
		const seen = [{ addresses: ["OTHER1"], quest: ANSWERED }];

		expect(carrierOf(seen, "GEC99M", ENDED)).toEqual({ without: "unheard" });
	});

	it("is none for a cell on the ended cell's own hypha, under either prefix", () => {
		for (const quest of [ENDED, "HYPH-20261216-IYHOH0"]) {
			expect(
				carrierOf([{ addresses: ["TWIN01"], quest }], "TWIN01", ENDED),
			).toEqual({ without: "own" });
		}
	});
});

describe("an ended cell's record of who carries its remains", () => {
	// IYHOH0 ended itself at 19:01Z on 18 December 2026, GEC99M having
	// answered its remains, and its one open line read as nobody's.
	it("keeps that it draws from the answering cell's hypha, as the record of open work reads a tie", () => {
		const dir = hypha(ENDED);

		const said = ended(dir, "GEC99M", [
			{ addresses: ["GEC99M"], quest: ANSWERED },
		]);

		expect(said).toBe(
			`Its record keeps the tie that says so: it draws from ${ANSWERED}, the hypha GEC99M extends.`,
		);
		expect(ties(dir)).toEqual([{ cause: "draws", to: ANSWERED }]);
		// The shape that record's reader takes: a dash two spaces in, then
		// `cause` and `to` on a line each, the hypha by its long id.
		expect(readme(dir)).toMatch(
			/^ties:\n {2}- cause: draws\n {4}to: QEST-20261215-GEC99M\n {4}since: ['"]?2026-12-18T19:01:00\.000Z['"]?$/mu,
		);
	});

	it("names a hypha this machine holds no record of, by its long id", () => {
		const dir = hypha(ENDED);

		ended(dir, "GEC99M", [{ addresses: ["GEC99M"], quest: ANSWERED }]);

		// No folder of the answering cell's hypha stands here.
		expect(ties(dir)).toEqual([{ cause: "draws", to: ANSWERED }]);
	});

	it("keeps one tie however often it is asked, beside those a hand wrote", () => {
		const dir = hypha(
			ENDED,
			"ties:\n  - cause: nourishes\n    to: QEST-20261007-WCJQSG\n",
		);
		const seen = [{ addresses: ["GEC99M"], quest: ANSWERED }];

		ended(dir, "GEC99M", seen);
		const again = ended(dir, "GEC99M", seen);

		expect(again).toContain("Its record keeps the tie that says so");
		expect(ties(dir)).toEqual([
			{ cause: "nourishes", to: "QEST-20261007-WCJQSG" },
			{ cause: "draws", to: ANSWERED },
		]);
	});

	it("writes nothing for a cell that extends no hypha, and says so", () => {
		const dir = hypha(ENDED);
		const before = readme(dir);

		const said = ended(dir, "GEC99M", [{ addresses: ["GEC99M"] }]);

		expect(said).toBe(
			"GEC99M extends no hypha, so its record keeps no tie that says who carries them.",
		);
		expect(readme(dir)).toBe(before);
	});

	it("writes nothing for a cell no presence here speaks of, and says so", () => {
		const dir = hypha(ENDED);
		const before = readme(dir);

		const said = ended(dir, "GEC99M", []);

		expect(said).toBe(
			"No presence here says which hypha GEC99M extends, so its record keeps no tie that says who carries them.",
		);
		expect(readme(dir)).toBe(before);
	});

	it("writes nothing for a cell on its own hypha, and says so", () => {
		const dir = hypha(ENDED);
		const before = readme(dir);

		const said = ended(dir, "TWIN01", [
			{ addresses: ["TWIN01"], quest: ENDED },
		]);

		expect(said).toBe(
			"TWIN01 extends this hypha too, so it is tied to no other.",
		);
		expect(readme(dir)).toBe(before);
	});

	it("says a tie it could not write, and throws nothing", () => {
		const seen = [{ addresses: ["GEC99M"], quest: ANSWERED }];
		const gone = join(quests, "QEST-20261216-NOSUCH");
		const torn = hypha(ENDED);
		writeFileSync(join(torn, "README.md"), "no front matter here\n");

		for (const dir of [gone, torn]) {
			expect(ended(dir, "GEC99M", seen)).toMatch(
				/^The tie that says so, that it draws from QEST-20261215-GEC99M, the hypha GEC99M extends, could not be written in its record \(.+\)\.$/u,
			);
		}
		expect(readme(torn)).toBe("no front matter here\n");
	});

	it.skipIf(process.getuid?.() === 0)(
		"says a tie its record's file would not take",
		() => {
			const dir = hypha(ENDED);
			chmodSync(join(dir, "README.md"), 0o444);
			chmodSync(dir, 0o555);

			try {
				expect(
					ended(dir, "GEC99M", [{ addresses: ["GEC99M"], quest: ANSWERED }]),
				).toContain("could not be written in its record");
			} finally {
				chmodSync(dir, 0o755);
			}
			expect(ties(dir)).toEqual([]);
		},
	);
});
