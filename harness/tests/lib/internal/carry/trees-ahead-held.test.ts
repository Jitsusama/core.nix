/**
 * One ask at a time cuts a session's trees ahead
 * (lib/internal/carry/trees-ahead-held.ts), through real git: a
 * second waits for the first and cuts what it left, one that
 * outwaits it cuts nothing, a hold an ask that was killed left is
 * taken over, and what such an ask left staged is taken out by
 * another session's.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { cutAheadRead } from "../../../../lib/internal/carry/trees-ahead-record.ts";
import { git } from "../../../support/git-fixture.ts";
import { SESSION } from "./support/arriving.ts";
import { cuttingAhead, namedAhead } from "./support/cut-ahead.ts";
import { bareOrigin, removeAll } from "./support/machines.ts";
import { TREES } from "./support/room.ts";
import { worktreesCarried } from "./support/worktrees-carried.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { carriedWorktrees, arrivingHome } = worktreesCarried(made);

/** A process id no process here has. */
const NOBODY = 2 ** 31 - 1;

/** A session's `count` worktrees named ahead, the home they are cut in and the cut there. */
async function aheadOf(count: number) {
	const origin = await bareOrigin(made);
	const { from, handed } = await carriedWorktrees(origin, count);
	const { home, checkout } = await arrivingHome(origin);
	const staged = join(home, TREES, ".cut-ahead");
	/** Lays the hold an ask of `pid`, begun `ago` milliseconds back, would have on the session. */
	const held = (pid: number, ago = 0) => {
		const file = join(staged, ".asking", SESSION);
		mkdirSync(dirname(file), { recursive: true });
		writeFileSync(file, JSON.stringify({ pid, at: Date.now() - ago }));
		return file;
	};
	/** Lays the machine's turns to cut as held, each by an ask of the process `pids` names for it. */
	const turns = (pids: readonly number[]) =>
		pids.map((pid, at) => {
			const file = join(staged, ".asking", `.turn-${at}`);
			mkdirSync(dirname(file), { recursive: true });
			writeFileSync(file, JSON.stringify({ pid, at: Date.now() }));
			return file;
		});
	return {
		home,
		checkout,
		staged,
		held,
		turns,
		named: namedAhead(handed),
		...cuttingAhead(made, home, from),
	};
}

/** What a cut said of each tree, by its folder's name. */
const saidOf = (
	lines: readonly { readonly did: string; readonly path: string }[],
) => lines.map((line) => `${line.did} ${line.path.split("/").at(-1)}`).sort();

describe("a session's trees cut ahead by two asks", () => {
	it("are each cut once where the two come at once, the second saying they stand", async () => {
		const { home, named, cut, record } = await aheadOf(3);

		const [one, other] = await Promise.all([cut(named), cut(named)]);

		expect([saidOf(one), saidOf(other)].sort()).toEqual([
			["cut app-0", "cut app-1", "cut app-2"],
			["stands app-0", "stands app-1", "stands app-2"],
		]);
		expect(cutAheadRead(record).map((tree) => tree.path)).toEqual(
			[0, 1, 2].map((at) => join(home, TREES, `app-${at}`)),
		);
		// Neither a staged tree nor a hold is left where the trees lie.
		expect(readdirSync(join(home, TREES)).sort()).toEqual([
			"app-0",
			"app-1",
			"app-2",
		]);
	}, 60_000);

	it("are left by one that outwaits another still cutting them, which takes none away either", async () => {
		const { home, named, cut, held } = await aheadOf(2);
		await cut(named);
		const hold = held(process.pid);

		const lines = await cut([], { waits: 50 });
		const more = await cut(named, { waits: 50 });

		expect(lines).toEqual([]);
		expect(more.map((line) => ("why" in line ? line.why : line.did))).toEqual([
			"Another ask for its session was still cutting its trees, so this one cut none: the next cuts it, or its arrival makes it.",
			"Another ask for its session was still cutting its trees, so this one cut none: the next cuts it, or its arrival makes it.",
		]);
		expect(
			existsSync(join(home, TREES, "app-0")),
			"a tree the ask that named none would have taken away",
		).toBe(true);
		expect(existsSync(hold), "the other ask's hold").toBe(true);
	}, 60_000);

	it.each([
		["whose process is gone", NOBODY, 0],
		["that stood longer than an ask lives", process.pid, 181_000],
	])(
		"are cut over a hold %s",
		async (_, pid, ago) => {
			const { home, named, cut, held } = await aheadOf(1);
			held(pid, ago);

			const lines = await cut(named, { waits: 50 });

			expect(saidOf(lines)).toEqual(["cut app-0"]);
			expect(readdirSync(join(home, TREES))).toEqual(["app-0"]);
		},
		60_000,
	);
});

// A machine's launcher runs an ask at any fenced session's word, under
// any name it gives, outside every session's own limits.
describe("asks that cut at once on a machine, whatever sessions they name", () => {
	const here = process.pid;

	it("are four at the most: one past them cuts nothing and holds its session no longer", async () => {
		const { home, staged, named, cut, turns } = await aheadOf(2);
		const held = turns([here, here, here, here]);

		const lines = await cut(named, { waits: 50 });

		expect(lines.map((line) => ("why" in line ? line.why : line.did))).toEqual([
			"As many asks as this machine lets cut at once were still cutting, so this one cut none: the next cuts it, or its arrival makes it.",
			"As many asks as this machine lets cut at once were still cutting, so this one cut none: the next cuts it, or its arrival makes it.",
		]);
		expect(existsSync(join(home, TREES, "app-0")), "a tree cut").toBe(false);
		expect(readdirSync(join(staged, ".asking")).sort()).toEqual(
			held.map((file) => file.split("/").at(-1)),
		);
	}, 60_000);

	it("take the turn of an ask that was killed, and give it back", async () => {
		const { staged, named, cut, turns } = await aheadOf(1);
		turns([here, here, NOBODY, here]);

		const lines = await cut(named, { waits: 50 });

		expect(saidOf(lines)).toEqual(["cut app-0"]);
		expect(readdirSync(join(staged, ".asking")).sort()).toEqual([
			".turn-0",
			".turn-1",
			".turn-3",
		]);
	}, 60_000);
});

describe("what an ask that was killed left staged for another session", () => {
	it("is taken out by any ask once nothing has touched it for three minutes, and stays until then", async () => {
		const { home, checkout, staged, named, cut } = await aheadOf(1);
		const main = await git(checkout, "rev-parse", "origin/main");
		const theirs = join(staged, "another-session");
		await git(
			checkout,
			"worktree",
			"add",
			"-q",
			"--detach",
			join(theirs, "app-9"),
			main,
		);

		await cut(named);

		expect(readdirSync(theirs), "staged a moment ago").toEqual(["app-9"]);
		const long = new Date(Date.now() - 181_000);
		utimesSync(theirs, long, long);

		await cut(named);

		expect(readdirSync(join(home, TREES))).toEqual(["app-0"]);
		const listed = await git(checkout, "worktree", "list", "--porcelain");
		expect(listed, "git's entry for the staged tree").not.toContain("app-9");
	}, 60_000);
});
