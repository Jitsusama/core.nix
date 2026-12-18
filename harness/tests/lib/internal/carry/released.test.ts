/**
 * The note of the trees a session released on a machine, and what its
 * next done file from there says of them.
 *
 * A session carried between two machines and back released sixteen of
 * its twenty trees, and its next carry from the other machine brought
 * all sixteen back (18 December): the copies stood there still, and
 * nothing said the session had given them back. A tree a done file
 * doesn't name says nothing of that, since one an arrival refused is
 * absent too; so the release itself is noted, and said.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Handover } from "../../../../lib/internal/carry/handover.ts";
import {
	MOST_RELEASED,
	noteReleased,
	releasedBy,
	releasedIn,
	releasedSaid,
} from "../../../../lib/internal/carry/released.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const SESSION = "s-1";

/** A home and the folder its notes lie in. */
function noting(): { home: string; dir: string } {
	const home = folder(made, "home");
	return { home, dir: join(folder(made, "state"), "released") };
}

/** A done file that says `released` and nothing else of note. */
const saying = (released: unknown): Handover => ({
	session: SESSION,
	quest: "QEST-20261218-A",
	cwd: "~",
	trees: [],
	released,
});

describe("noting a tree a session released", () => {
	it("keeps each within home, in the order they were released", () => {
		const { home, dir } = noting();

		noteReleased(SESSION, join(home, "trees", "app-one"), home, dir);
		noteReleased(SESSION, join(home, "trees", "app-two"), home, dir);

		expect(releasedBy(SESSION, dir)).toEqual([
			"~/trees/app-one",
			"~/trees/app-two",
		]);
	});

	it("keeps one outside home by its whole path", () => {
		const { home, dir } = noting();

		noteReleased(SESSION, "/world/trees/w-a/src", home, dir);

		expect(releasedBy(SESSION, dir)).toEqual(["/world/trees/w-a/src"]);
	});

	it("keeps a tree released twice once, as the newest", () => {
		const { home, dir } = noting();
		for (const name of ["one", "two", "one"]) {
			noteReleased(SESSION, join(home, name), home, dir);
		}

		expect(releasedBy(SESSION, dir)).toEqual(["~/two", "~/one"]);
	});

	it("keeps another session's apart", () => {
		const { home, dir } = noting();
		noteReleased(SESSION, join(home, "one"), home, dir);

		expect(releasedBy("s-2", dir)).toEqual([]);
	});

	it("keeps the newest of more than it holds", () => {
		const { home, dir } = noting();
		for (let at = 0; at <= MOST_RELEASED; at += 1) {
			noteReleased(SESSION, join(home, `t-${at}`), home, dir);
		}

		const kept = releasedBy(SESSION, dir);
		expect(kept).toHaveLength(MOST_RELEASED);
		expect(kept[0], "the oldest kept").toBe("~/t-1");
		expect(kept.at(-1), "the newest").toBe(`~/t-${MOST_RELEASED}`);
	});

	it("writes nothing for a session whose id names no file", () => {
		const { home, dir } = noting();

		noteReleased("../s-1", join(home, "one"), home, dir);

		expect(releasedBy("../s-1", dir)).toEqual([]);
		expect(releasedBy("s-1", dir)).toEqual([]);
	});

	it("says nothing against a release where the note can't be written", () => {
		const { home, dir } = noting();
		// A file where the notes' folder would be made.
		writeFileSync(dir, "");

		expect(() =>
			noteReleased(SESSION, join(home, "one"), home, dir),
		).not.toThrow();
		expect(releasedBy(SESSION, dir)).toEqual([]);
	});

	it("reads a note that is no list of places as none", () => {
		const { dir } = noting();
		mkdirSync(dir, { recursive: true });
		for (const text of ["{", '{"released":["~/one"]}', '"~/one"']) {
			writeFileSync(join(dir, `${SESSION}.json`), text);

			expect(releasedBy(SESSION, dir), text).toEqual([]);
		}
	});

	it("leaves out of a note what is no place", () => {
		const { dir } = noting();
		mkdirSync(dir, { recursive: true });
		writeFileSync(
			join(dir, `${SESSION}.json`),
			JSON.stringify(["~/one", "two", 3, null, "~/../up", "~/one"]),
		);

		expect(releasedBy(SESSION, dir)).toEqual(["~/one"]);
	});

	it("writes the note whole, as a list a reader of the file sees", () => {
		const { home, dir } = noting();
		noteReleased(SESSION, join(home, "one"), home, dir);

		expect(readFileSync(join(dir, `${SESSION}.json`), "utf8")).toBe(
			'["~/one"]\n',
		);
	});
});

describe("what a done file says of the trees its session released", () => {
	it("says each noted tree the session doesn't hold as it leaves", () => {
		const { home, dir } = noting();
		noteReleased(SESSION, join(home, "one"), home, dir);
		noteReleased(SESSION, join(home, "two"), home, dir);

		expect(releasedSaid(SESSION, [], dir)).toEqual({
			released: ["~/one", "~/two"],
		});
	});

	it("leaves out one it holds again, which it carries", () => {
		const { home, dir } = noting();
		noteReleased(SESSION, join(home, "one"), home, dir);
		noteReleased(SESSION, join(home, "two"), home, dir);

		expect(releasedSaid(SESSION, [{ path: "~/one" }], dir)).toEqual({
			released: ["~/two"],
		});
	});

	it("says nothing where it released none, so its done file reads as before", () => {
		const { home, dir } = noting();
		noteReleased(SESSION, join(home, "one"), home, dir);

		expect(releasedSaid("s-2", [], dir)).toEqual({});
		expect(releasedSaid(SESSION, [{ path: "~/one" }], dir)).toEqual({});
	});

	it("says the same at a second leaving, since a carry that failed is made again", () => {
		const { home, dir } = noting();
		noteReleased(SESSION, join(home, "one"), home, dir);

		releasedSaid(SESSION, [], dir);

		expect(releasedSaid(SESSION, [], dir)).toEqual({ released: ["~/one"] });
	});
});

describe("reading what a done file says was released", () => {
	it("reads each place, once", () => {
		expect(releasedIn(saying(["~/one", "/world/two", "~/one"]))).toEqual([
			"~/one",
			"/world/two",
		]);
	});

	it("reads none where it says none, as an older harness's says none", () => {
		const { released: _, ...older } = saying([]);

		expect(releasedIn(older)).toEqual([]);
	});

	it("reads none where what it says is no list", () => {
		for (const said of ["~/one", { 0: "~/one" }, 7, null]) {
			expect(releasedIn(saying(said)), JSON.stringify(said)).toEqual([]);
		}
	});

	it("leaves out what is no place, and reads no more than a note holds", () => {
		const many = Array.from(
			{ length: MOST_RELEASED + 5 },
			(_, at) => `~/t-${at}`,
		);

		expect(releasedIn(saying(["one", 2, "~/../up", "~/ok"]))).toEqual(["~/ok"]);
		expect(releasedIn(saying(many))).toHaveLength(MOST_RELEASED);
	});
});
