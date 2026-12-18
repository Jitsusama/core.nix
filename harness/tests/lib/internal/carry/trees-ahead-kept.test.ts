/**
 * What stands cut ahead on a machine over every session
 * (lib/internal/carry/trees-ahead-kept.ts), through real git: the
 * trees of a session no pass has named for a day are taken away by
 * the next ask, whoever's, and no more are cut than a machine keeps.
 */

import { existsSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	cutAheadRecord,
	type TreesAheadAt,
	treesCutFor,
} from "../../../../lib/internal/carry/trees-ahead-asked.ts";
import {
	AHEAD_KEPT_MS,
	AHEAD_STAND_MOST,
	aheadStanding,
} from "../../../../lib/internal/carry/trees-ahead-kept.ts";
import { standsAhead } from "../../../../lib/internal/carry/trees-ahead-mark.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import { namedAhead, roomy } from "./support/cut-ahead.ts";
import { bareOrigin, exec, folder, removeAll } from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import { worktreesCarried } from "./support/worktrees-carried.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carriedWorktrees, arrivingHome, arriveAt } = worktreesCarried(made);

/** Another session of the same hypha, which asks after the first. */
const LATER = "later-session";

/** A session's `count` worktrees carried from kestrel, and osprey, where trees are cut ahead. */
async function keptOf(count: number) {
	const origin = await bareOrigin(made);
	const { from, handed } = await carriedWorktrees(origin, count);
	const { home } = await arrivingHome(origin);
	const at: TreesAheadAt = {
		exec,
		home,
		trees: join(home, TREES),
		workspaces: dirname(dirname(dirname(from))),
		records: folder(made, "state"),
		machine: "osprey",
		now: Date.now(),
		disk: roomy,
	};
	const of = { quest: QUEST, session: SESSION, from: "kestrel" };
	return { at, home, of, from, named: namedAhead(handed) };
}

/** Sets the record at `file` as written `ago` milliseconds before now. */
function writtenAgo(file: string, ago: number): void {
	const then = new Date(Date.now() - ago);
	utimesSync(file, then, then);
}

describe("a session's trees cut ahead that no pass has named for a day", () => {
	it("are taken away by another session's ask, with their record, and said", async () => {
		const { at, home, of, named } = await keptOf(2);
		await treesCutFor({ ...of, trees: named }, at);
		const record = cutAheadRecord(at.records, of);
		writtenAgo(record, AHEAD_KEPT_MS + 60_000);

		const said = await treesCutFor({ ...of, session: LATER }, at);

		expect(said).toMatchObject({ aged: 2, taken: 0, cut: 0 });
		expect(existsSync(join(home, TREES, "app-0")), "the first aged tree").toBe(
			false,
		);
		expect(existsSync(join(home, TREES, "app-1")), "the second aged tree").toBe(
			false,
		);
		expect(existsSync(record), "the aged session's record").toBe(false);
		expect(aheadStanding(at.records, home)).toBe(0);
	}, 60_000);

	it("stay while a pass has written their record within the day, and for their own session's ask", async () => {
		const { at, home, of, named } = await keptOf(2);
		await treesCutFor({ ...of, trees: named }, at);
		const record = cutAheadRecord(at.records, of);
		writtenAgo(record, AHEAD_KEPT_MS - 60_000);

		const others = await treesCutFor({ ...of, session: LATER }, at);

		expect(others.aged).toBeUndefined();
		expect(aheadStanding(at.records, home)).toBe(2);

		writtenAgo(record, AHEAD_KEPT_MS + 60_000);
		const own = await treesCutFor({ ...of, trees: named }, at);

		expect(own).toMatchObject({ stands: 2, taken: 0 });
		expect(own.aged).toBeUndefined();
		expect(aheadStanding(at.records, home)).toBe(2);
	}, 60_000);

	it("stay where a record written since names them, as after their session changed machine, and only the old record goes", async () => {
		const { at, home, of, named } = await keptOf(2);
		await treesCutFor({ ...of, trees: named }, at);
		const old = cutAheadRecord(at.records, of);
		// The session runs on tern now, whose passes name the same trees.
		const since = await treesCutFor({ ...of, from: "tern", trees: named }, at);
		expect(since).toMatchObject({ stands: 2, cut: 0 });
		writtenAgo(old, AHEAD_KEPT_MS + 60_000);

		const said = await treesCutFor({ ...of, session: LATER }, at);

		expect(said.aged).toBeUndefined();
		expect(existsSync(old), "the record no pass writes any more").toBe(false);
		for (const name of ["app-0", "app-1"]) {
			expect(standsAhead(join(home, TREES, name), home)?.session, name).toBe(
				SESSION,
			);
		}
		expect(aheadStanding(at.records, home)).toBe(2);
	}, 60_000);

	it("are its session's once it arrived in them, and stay two days on", async () => {
		const { at, home, of, from, named } = await keptOf(2);
		await treesCutFor({ ...of, trees: named }, at);
		const arrived = await arriveAt(home, from);
		expect(arrived.whole, "everything came").toBe(true);
		writtenAgo(cutAheadRecord(at.records, of), 2 * AHEAD_KEPT_MS);

		const said = await treesCutFor({ ...of, session: LATER }, at);

		expect(said.aged).toBeUndefined();
		expect(aheadStanding(at.records, home)).toBe(0);
		expect(
			[0, 1].map((n) => existsSync(join(home, TREES, `app-${n}`, "README.md"))),
			"the trees its session works in",
		).toEqual([true, true]);
	}, 60_000);

	it("leave one that holds a file git doesn't, with its record, and one an arrival took up", async () => {
		const { at, home, of, named } = await keptOf(2);
		await treesCutFor({ ...of, trees: named }, at);
		const record = cutAheadRecord(at.records, of);
		writeFileSync(join(home, TREES, "app-0", "stray.txt"), "somebody's\n");
		// As an arrival leaves one it took up: its mark gone.
		const taken = standsAhead(join(home, TREES, "app-1"), home);
		expect(taken).toBeDefined();
		await exec("git", [
			"-C",
			join(home, TREES, "app-1"),
			"checkout",
			"-q",
			"-b",
			"topic-1",
		]);
		await exec("git", [
			"-C",
			join(home, TREES, "app-1"),
			"commit",
			"-q",
			"--allow-empty",
			"-m",
			"its session's",
		]);
		writtenAgo(record, AHEAD_KEPT_MS + 60_000);

		const said = await treesCutFor({ ...of, session: LATER }, at);

		expect(said.aged).toBeUndefined();
		expect(
			existsSync(join(home, TREES, "app-0", "stray.txt")),
			"the file git doesn't hold",
		).toBe(true);
		expect(existsSync(join(home, TREES, "app-1")), "the arrival's tree").toBe(
			true,
		);
		expect(existsSync(record), "the record of a tree that stays").toBe(true);
	}, 60_000);
});

describe("the trees a machine keeps cut ahead", () => {
	it("are no more than 256 over every session: one named past them is left to its arrival", async () => {
		const { at, home, of, named } = await keptOf(3);
		// Another session's record, naming a tree that stands 254 times over.
		await treesCutFor({ ...of, trees: named.slice(0, 1) }, at);
		const first = cutAheadRecord(at.records, of);
		const one = JSON.parse(await exec("cat", [first]).then((r) => r.stdout));
		writeFileSync(
			first,
			JSON.stringify({
				...one,
				trees: Array.from({ length: AHEAD_STAND_MOST - 1 }, () => one.trees[0]),
			}),
		);
		expect(aheadStanding(at.records, home)).toBe(AHEAD_STAND_MOST - 1);

		const said = await treesCutFor(
			{ ...of, session: LATER, trees: named.slice(1) },
			at,
		);

		expect(said).toMatchObject({
			cut: 1,
			left: 1,
			why: [
				"This machine keeps no more trees cut ahead than stand on it now, so its arrival makes it.",
			],
		});
		expect(existsSync(join(home, TREES, "app-1")), "the last tree kept").toBe(
			true,
		);
		expect(existsSync(join(home, TREES, "app-2")), "the tree past them").toBe(
			false,
		);
	}, 60_000);
});
