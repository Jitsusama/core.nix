/**
 * What a release leaves for the session's next carry to say.
 *
 * A machine a session was carried from and came back to holds a copy
 * of each tree that carry left, and carried it back to a session that
 * had released it meanwhile (18 December, sixteen of twenty). A
 * release that goes through is noted for the session where its last
 * arrival here took the tree, so its next done file from here says
 * the tree was given back, by the name and the carry that brought it
 * (lib/internal/carry/released.ts). A tree cut here was sent by no
 * carry, and one whose release is refused was not given back: neither
 * is noted. A release of the session's share alone, of a tree another
 * session here holds too, is noted: the session gave the tree back,
 * and the copy the other machine holds is its own to let go.
 */

import { existsSync, realpathSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { systemFacts } from "../../../lib/core/process/index.ts";
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import { noteArrived } from "../../../lib/internal/carry/arrived-by.ts";
import { releasedBy } from "../../../lib/internal/carry/released.ts";
import {
	inItsSpace,
	tickedOwnerNow,
} from "../../../lib/internal/process-ticks.ts";
import { treeRecordDir } from "../../../lib/internal/work-records.ts";
import { HEADLESS } from "../support/review-extension.ts";
import { cut, work } from "./worked.ts";

/** The session these cases run in. */
const session = (): string => HEADLESS.sessionManager.getSessionId();

/** The carry the session last arrived here by. */
const CARRY = "2026-12-18T09:00:00.000Z";

/** Has the session's last arrival here have taken each of `paths`, named `~/far/<n>` there. */
function arrivedWith(paths: readonly string[]): void {
	noteArrived(session(), {
		carry: CARRY,
		took: paths.map((path, at) => ({
			at: realpathSync(path),
			named: `~/far/${at}`,
		})),
	});
}

it("notes a tree the session arrived here with, by the name and the carry that brought it", async () => {
	const { key, path } = await cut();
	arrivedWith([path]);

	const released = await work({ action: "release", tree: key });

	expect(released.details, "what the answer carries").toMatchObject({
		released: key,
	});
	expect(existsSync(path), "the tree's folder").toBe(false);
	expect(releasedBy(session())).toEqual([{ path: "~/far/0", carry: CARRY }]);
});

it("notes each of two trees released, the first first", async () => {
	const one = await cut("topic-one");
	const two = await cut("topic-two");
	arrivedWith([two.path, one.path]);

	await work({ action: "release", tree: one.key });
	await work({ action: "release", tree: two.key });

	expect(releasedBy(session()).map(({ path }) => path)).toEqual([
		"~/far/1",
		"~/far/0",
	]);
});

it("notes a tree of which only the session's share went, since another session here holds it too", async () => {
	const { key, path } = await cut();
	arrivedWith([path]);
	const memory = createTreeMemory(treeRecordDir());
	const [record] = memory.recall();
	if (record === undefined) throw new Error("the cut wrote no record");
	// Another session's process that runs while the test does: its parent.
	const theirs = await tickedOwnerNow(undefined, process.ppid);
	if (theirs === undefined) throw new Error("the parent process can't be read");
	memory.remember({
		...record,
		owners: [...(record.owners ?? []), inItsSpace(theirs, systemFacts)],
		sessions: [...(record.sessions ?? []), "another-session"],
	});

	const released = await work({ action: "release", tree: key });

	expect(released.details, "what the answer carries").toMatchObject({
		released: key,
		kept: 1,
	});
	expect(existsSync(path), "the tree's folder").toBe(true);
	expect(releasedBy(session())).toEqual([{ path: "~/far/0", carry: CARRY }]);
});

it("notes nothing of a tree cut here, which no carry sent", async () => {
	const arrived = await cut("topic-arrived");
	const here = await cut("topic-here");
	arrivedWith([arrived.path]);

	const released = await work({ action: "release", tree: here.key });

	expect(released.details).toMatchObject({ released: here.key });
	expect(releasedBy(session())).toEqual([]);
});

it("notes nothing of a tree whose release is refused", async () => {
	const { key, path } = await cut();
	arrivedWith([path]);
	// Work no commit holds, which a release would throw away.
	writeFileSync(join(path, "notes.txt"), "unsaved\n");

	const released = await work({ action: "release", tree: key });

	expect(released.details, "what the answer carries").toHaveProperty("error");
	expect(existsSync(path), "the tree's folder").toBe(true);
	expect(releasedBy(session())).toEqual([]);
});
