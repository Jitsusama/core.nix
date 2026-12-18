/**
 * What an arrival writes down of the trees it took
 * (lib/internal/carry/arrived-by.ts), through real git: the carry it
 * came by and each tree, by its folder here and its name in that
 * carry's done file. A release of a tree is noted for the session's
 * next done file only where its last arrival took that tree
 * (released.ts), so a tree an arrival refused, while an older one
 * stood at its place, is never said to have been given back, and the
 * copy the other machine holds, the only one, is let go by nobody.
 * The last case here walks the whole road a tree given back takes,
 * with a real carry and a real arrival at each end.
 */

import { readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivedBy,
	arrivedDir,
} from "../../../../lib/internal/carry/arrived-by.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { givenBackHere } from "../../../../lib/internal/carry/given-back.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import { leftBy, leftDir } from "../../../../lib/internal/carry/left-by.ts";
import {
	noteReleased,
	releasedBy,
	releasedDir,
} from "../../../../lib/internal/carry/released.ts";
import { treeRecordDir } from "../../../../lib/internal/work-records.ts";
import { arrivals, QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

/** The folders a case made, and the machine state it wrote, each gone after it. */
const made: string[] = [];
afterEach(() => {
	removeAll(made);
	for (const dir of [arrivedDir(), releasedDir(), leftDir(), treeRecordDir()]) {
		rmSync(dir, { recursive: true, force: true });
	}
});

const { carried, arriveAt } = arrivals(made);

/** What the done file in `from` says. */
const doneIn = (from: string) =>
	JSON.parse(readFileSync(doneFileOf(from, SESSION), "utf8"));

describe("an arrival of the session asked for", () => {
	it("writes down the carry it came by and the tree it took, by its folder here and its name there", async () => {
		const { from } = await carried();
		const home = folder(made, "arriving");

		const { whole } = await arriveAt(home, from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(arrivedBy(SESSION)).toEqual({
			carry: doneIn(from).at,
			took: [{ at: join(home, "src", "app"), named: "~/src/app" }],
		});
	});

	it("has a release of that tree noted by the name and the carry that brought it", async () => {
		const { from } = await carried();
		const home = folder(made, "arriving");
		await arriveAt(home, from);

		noteReleased(SESSION, join(home, "src", "app"));

		expect(releasedBy(SESSION)).toEqual([
			{ path: "~/src/app", carry: doneIn(from).at },
		]);
	});

	// The tree that stands there is an older one of this machine's:
	// released, it says nothing of the one the other machine sent.
	it("writes down no tree it refused, so a release of the one that stood there is noted by nobody", async () => {
		const { origin, from } = await carried();
		const home = folder(made, "arriving");
		const stood = await cloneAt(origin, join(home, "src", "app"));
		writeFileSync(join(stood, "mine.txt"), "mine\n");

		const { said } = await arriveAt(home, from);

		expect(said[0], "the tree's line").toMatchObject({ did: "refused" });
		expect(arrivedBy(SESSION)).toEqual({ carry: doneIn(from).at, took: [] });

		noteReleased(SESSION, stood);

		expect(releasedBy(SESSION)).toEqual([]);
	});

	it("writes over what the arrival before it wrote down", async () => {
		const { from } = await carried();
		const home = folder(made, "arriving");
		await arriveAt(home, from);
		const elsewhere = await bareOrigin(made);
		const tree = join(home, "src", "app");
		await exec("git", ["-C", tree, "remote", "set-url", "origin", elsewhere]);

		const { said } = await arriveAt(home, from);

		expect(said[0], "the tree's line").toMatchObject({ did: "refused" });
		expect(arrivedBy(SESSION)?.took).toEqual([]);
	});

	// A done file lies where a fenced command writes, and names
	// whatever session it likes.
	it("writes nothing down by a done file that names another session than the one asked to arrive", async () => {
		const { from } = await carried();
		const file = doneFileOf(from, SESSION);
		writeFileSync(file, JSON.stringify({ ...doneIn(from), session: "s-2" }));

		await arriveAt(folder(made, "arriving"), from);

		expect(arrivedBy(SESSION)).toBeUndefined();
		expect(arrivedBy("s-2")).toBeUndefined();
	});
});

describe("a session carried away, released from there and carried back", () => {
	// Both machines of a test keep their state in one folder, so the
	// word the first wrote of its carry is put aside while the other
	// machine's carry writes its own, and put back as the first's.
	it("is told at its arrival back of the tree it gave back, by the word this machine's own carry wrote, and its next carry from here may let that tree go", async () => {
		const { from, leaving } = await carried();
		const mine = doneIn(from);
		const noted = leftBy(SESSION);
		const aside = `${leftDir()}.kestrel`;
		made.push(aside);
		renameSync(leftDir(), aside);
		const far = folder(made, "arriving");
		await arriveAt(far, from);
		noteReleased(SESSION, join(far, "src", "app"));
		const others = join(from, "..", "osprey");
		await carryAway({
			exec,
			into: others,
			home: far,
			quest: QUEST,
			session: { id: SESSION, cwd: far },
			trees: [],
		});
		expect(doneIn(others).released, "what the other machine says").toEqual([
			{ path: "~/src/app", carry: mine.at },
		]);
		rmSync(leftDir(), { recursive: true, force: true });
		renameSync(aside, leftDir());

		await arriveAt(leaving, others);

		expect(arrivedBy(SESSION)).toEqual({
			carry: doneIn(others).at,
			took: [],
			givenBack: { carry: mine.at, trees: ["~/src/app"] },
		});
		const tree = join(leaving, "src", "app");
		expect(
			givenBackHere({
				exec,
				home: leaving,
				into: from,
				quest: QUEST,
				session: SESSION,
				trees: [tree],
			}),
			"what its next carry from here is given to let go",
		).toEqual({ trees: [{ tree, path: "~/src/app" }], noted });
	});
});
