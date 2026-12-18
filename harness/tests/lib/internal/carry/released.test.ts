/**
 * The note of the trees a session released on a machine it had
 * arrived on with them, and what its next done file from there says
 * of them.
 *
 * A session carried between two machines and back released sixteen of
 * its twenty trees, and its next carry from the other machine brought
 * all sixteen back (18 December): the copies stood there still, and
 * nothing said the session had given them back. A tree a done file
 * doesn't name says nothing of that, since one an arrival refused is
 * absent too; so the release itself is noted, and said. And it is
 * noted only of a tree the session's last arrival took, with the
 * carry that brought it: a release of any other tree says nothing of
 * the copy another machine sent.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivedBy,
	noteArrived,
	standingOf,
} from "../../../../lib/internal/carry/arrived-by.ts";
import type { Handover } from "../../../../lib/internal/carry/handover.ts";
import {
	dropReleased,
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

/** The carry the session last arrived by, as its done file's time names it. */
const CARRY = "2026-12-18T09:00:00.000Z";

/** A home, and where the notes of its releases and arrivals lie. */
function noting() {
	const home = folder(made, "home");
	const state = folder(made, "state");
	const dirs = {
		released: join(state, "released"),
		arrived: join(state, "arrived"),
	};
	/** Has the session's last arrival have taken each of `names`, a folder of home. */
	const took = (names: readonly string[], carry = CARRY) => {
		for (const name of names) mkdirSync(join(home, name), { recursive: true });
		noteArrived(
			SESSION,
			{
				carry,
				took: names.map((name) => ({
					at: join(home, name),
					named: `~/far/${name}`,
				})),
			},
			dirs.arrived,
		);
	};
	const release = (name: string, session = SESSION) =>
		noteReleased(session, join(home, name), dirs);
	return { home, dirs, took, release };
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
	it("keeps each its last arrival took, as that carry named it and with the carry, in the order released", () => {
		const { dirs, took, release } = noting();
		took(["one", "two"]);

		release("one");
		release("two");

		expect(releasedBy(SESSION, dirs.released)).toEqual([
			{ path: "~/far/one", carry: CARRY },
			{ path: "~/far/two", carry: CARRY },
		]);
	});

	// A tree cut here, or one that stood here while the one another
	// machine sent was refused, was sent by no carry.
	it("notes nothing of a tree its last arrival didn't take", () => {
		const { dirs, took, release } = noting();
		took(["one"]);

		release("cut-here");

		expect(releasedBy(SESSION, dirs.released)).toEqual([]);
		expect(existsSync(dirs.released), "a note was written").toBe(false);
	});

	it("notes nothing where the session arrived here by no carry", () => {
		const { dirs, release } = noting();

		release("one");

		expect(releasedBy(SESSION, dirs.released)).toEqual([]);
	});

	it("notes one released by a path that reaches its folder through a link", () => {
		const { home, dirs, took } = noting();
		took(["trees/one"]);
		symlinkSync(join(home, "trees"), join(home, "linked"));

		noteReleased(SESSION, join(home, "linked", "one"), dirs);

		expect(releasedBy(SESSION, dirs.released)).toEqual([
			{ path: "~/far/trees/one", carry: CARRY },
		]);
	});

	it("keeps a tree released twice once, as the newest", () => {
		const { dirs, took, release } = noting();
		took(["one", "two"]);

		for (const name of ["one", "two", "one"]) release(name);

		expect(releasedBy(SESSION, dirs.released).map(({ path }) => path)).toEqual([
			"~/far/two",
			"~/far/one",
		]);
	});

	it("keeps another session's apart", () => {
		const { dirs, took, release } = noting();
		took(["one"]);
		release("one");

		expect(releasedBy("s-2", dirs.released)).toEqual([]);
	});

	it("keeps the newest of more than it holds", () => {
		const { dirs, took, release } = noting();
		const names = Array.from(
			{ length: MOST_RELEASED + 1 },
			(_, at) => `t-${at}`,
		);
		took(names);

		for (const name of names) release(name);

		const kept = releasedBy(SESSION, dirs.released);
		expect(kept).toHaveLength(MOST_RELEASED);
		expect(kept[0]?.path, "the oldest kept").toBe("~/far/t-1");
		expect(kept.at(-1)?.path, "the newest").toBe(`~/far/t-${MOST_RELEASED}`);
	});

	it("writes nothing for a session whose id names no file", () => {
		const { dirs, took, release } = noting();
		took(["one"]);

		release("one", "../s-1");

		expect(existsSync(dirs.released), "a note was written").toBe(false);
		expect(
			readdirSync(join(dirs.released, "..")).sort(),
			"what lies beside the notes' folder",
		).toEqual(["arrived"]);
	});

	it("says nothing against a release where the note can't be written", () => {
		const { dirs, took, release } = noting();
		took(["one"]);
		// A file where the notes' folder would be made.
		writeFileSync(dirs.released, "");

		expect(() => release("one")).not.toThrow();
		expect(releasedBy(SESSION, dirs.released)).toEqual([]);
	});

	it("reads a note that is no list of releases as none", () => {
		const { dirs } = noting();
		mkdirSync(dirs.released, { recursive: true });
		const texts = [
			"{",
			'{"released":[{"path":"~/one","carry":"c"}]}',
			'["~/one"]',
			'[{"path":"~/one","carry":"c"}]',
			'[{"at":"/home/one","path":"~/../up","carry":"c"}]',
			'[{"at":"/home/one","path":"~/one"}]',
		];
		for (const text of texts) {
			writeFileSync(join(dirs.released, `${SESSION}.json`), text);

			expect(releasedBy(SESSION, dirs.released), text).toEqual([]);
		}
	});

	it("is taken away by the session's next arrival, and then says nothing", () => {
		const { dirs, took, release } = noting();
		took(["one"]);
		release("one");

		dropReleased(SESSION, dirs.released);

		expect(releasedBy(SESSION, dirs.released)).toEqual([]);
		expect(
			existsSync(join(dirs.released, `${SESSION}.json`)),
			"its note lies there",
		).toBe(false);
		expect(() => dropReleased(SESSION, dirs.released)).not.toThrow();
	});
});

describe("what a done file says of the trees its session released", () => {
	it("says each noted release whose folder it doesn't hand on", () => {
		const { home, dirs, took, release } = noting();
		took(["one", "two"]);
		release("one");
		release("two");

		expect(releasedSaid(SESSION, [], home, dirs.released)).toEqual({
			released: [
				{ path: "~/far/one", carry: CARRY },
				{ path: "~/far/two", carry: CARRY },
			],
		});
	});

	// Cut again at the place it was released from, it goes with the
	// session: whatever stands there is no tree given back.
	it("says nothing of one whose folder it hands on, however that is spelled", () => {
		const { home, dirs, took, release } = noting();
		took(["trees/one", "two"]);
		release("trees/one");
		release("two");
		symlinkSync(join(home, "trees"), join(home, "linked"));

		const said = releasedSaid(
			SESSION,
			[{ path: "~/linked/one" }],
			home,
			dirs.released,
		);

		expect(said).toEqual({ released: [{ path: "~/far/two", carry: CARRY }] });
	});

	it("says no word at all where it released none, or hands on each", () => {
		const { home, dirs, took, release } = noting();
		took(["one"]);

		expect(releasedSaid(SESSION, [], home, dirs.released)).toEqual({});

		release("one");

		expect(
			releasedSaid(SESSION, [{ path: "~/one" }], home, dirs.released),
		).toEqual({});
	});
});

describe("the trees a done file says its session released", () => {
	it("are read each with the carry that brought it", () => {
		const released = [
			{ path: "~/trees/one", carry: CARRY },
			{ path: "/rooms/kept/w-a/src", carry: CARRY },
		];

		expect(releasedIn(saying(released))).toEqual(released);
	});

	it("are none where it says none, or says them by path alone as no carry is told from", () => {
		for (const released of [undefined, null, "~/one", ["~/one"], {}, 7]) {
			expect(releasedIn(saying(released)), JSON.stringify(released)).toEqual(
				[],
			);
		}
	});

	it("leave out what names no place or no carry", () => {
		const released = [
			{ path: "~/one", carry: CARRY },
			{ path: "two", carry: CARRY },
			{ path: "~/../up", carry: CARRY },
			{ path: "~/three" },
			{ path: "~/four", carry: "" },
			{ path: "~/five", carry: "x".repeat(65) },
			{ path: "~/six", carry: 7 },
			null,
		];

		expect(releasedIn(saying(released))).toEqual([
			{ path: "~/one", carry: CARRY },
		]);
	});

	it("are the last of more than a note holds", () => {
		const released = Array.from({ length: MOST_RELEASED + 5 }, (_, at) => ({
			path: `~/t-${at}`,
			carry: CARRY,
		}));

		const read = releasedIn(saying(released));

		expect(read).toHaveLength(MOST_RELEASED);
		expect(read.at(-1)?.path).toBe(`~/t-${MOST_RELEASED + 4}`);
	});
});

describe("what an arrival writes down", () => {
	const ARRIVED = {
		carry: CARRY,
		took: [{ at: "/home/w/trees/one", named: "~/trees/one" }],
		givenBack: {
			file: "/scratch/handover/kestrel/s-1.done.json",
			done: "1:2:3:4",
			carry: "2026-12-18T08:00:00.000Z",
			trees: [
				{ path: "~/trees/two" },
				{ path: "~/trees/three", patch: "5:6:7:8" },
			],
		},
	};

	it("is read back as it was written, the last arrival's over the one before", () => {
		const { dirs } = noting();
		noteArrived(SESSION, { carry: "an-earlier-carry", took: [] }, dirs.arrived);

		noteArrived(SESSION, ARRIVED, dirs.arrived);

		expect(arrivedBy(SESSION, dirs.arrived)).toEqual(ARRIVED);
	});

	it("is taken away by an arrival that has nothing to say", () => {
		const { dirs } = noting();
		noteArrived(SESSION, ARRIVED, dirs.arrived);

		noteArrived(SESSION, undefined, dirs.arrived);

		expect(arrivedBy(SESSION, dirs.arrived)).toBeUndefined();
		expect(
			existsSync(join(dirs.arrived, `${SESSION}.json`)),
			"its file lies there",
		).toBe(false);
	});

	it("reads as no arrival where it says no carry, is no record or names no session's file", () => {
		const { dirs } = noting();
		mkdirSync(dirs.arrived, { recursive: true });
		for (const text of ["{", "[]", '{"took":[]}', '{"carry":7,"took":[]}']) {
			writeFileSync(join(dirs.arrived, `${SESSION}.json`), text);

			expect(arrivedBy(SESSION, dirs.arrived), text).toBeUndefined();
		}
		expect(arrivedBy("../s-1", dirs.arrived)).toBeUndefined();
	});

	it("leaves out a tree taken that names no whole folder here or no place there, and a word of trees given back that is cut short", () => {
		const { dirs } = noting();
		mkdirSync(dirs.arrived, { recursive: true });
		writeFileSync(
			join(dirs.arrived, `${SESSION}.json`),
			JSON.stringify({
				...ARRIVED,
				took: [
					...ARRIVED.took,
					{ at: "trees/one", named: "~/trees/one" },
					{ at: "/home/w/trees/two", named: "~/../two" },
					{ at: "/home/w/trees/three" },
				],
				givenBack: { ...ARRIVED.givenBack, done: undefined },
			}),
		);

		expect(arrivedBy(SESSION, dirs.arrived)).toEqual({
			carry: CARRY,
			took: ARRIVED.took,
		});
	});
});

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
