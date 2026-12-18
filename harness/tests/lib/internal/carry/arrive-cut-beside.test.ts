/**
 * A session's trees that arrive as worktrees of one checkout, through
 * real git (lib/internal/carry/cut-beside.ts): each is cut alone, they
 * are given their commits and their files beside one another, and
 * each stands as it would have made alone. A commit their bundles
 * left out is fetched into the checkout once. Then which trees go so,
 * and that a tree whose making reads what the one before it left
 * still waits for it.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { cutBeside } from "../../../../lib/internal/carry/cut-beside.ts";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
import { TREES_AT_ONCE } from "../../../../lib/internal/carry/tree-turns.ts";
import { git } from "../../../support/git-fixture.ts";
import { arrivals, fakeClock, QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
	worktreesOf,
} from "./support/machines.ts";
import { TREES } from "./support/room.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * How long the first tree's checkout is held for the others to reach
 * theirs, at most: far past what eight take on a busy machine, and
 * waited out only where they never come.
 */
const HELD_MS = 20_000;

/** How long is waited, once enough came, for one too many. */
const ONE_MORE_MS = 250;

/** How long the first fetch is held for a second to be asked. */
const SECOND_FETCH_MS = 1000;

/** The words that say a git cuts a worktree. */
const isCut = (args: readonly string[]) =>
	args.includes("worktree") && args.includes("add");

/** The words that say a git gives a tree its commits or its files. */
const settles = (args: readonly string[]) =>
	["unbundle", "rev-list", "checkout", "apply"].some((word) =>
		args.includes(word),
	);

/**
 * A leaving home with a checkout of `origin` and `count` worktrees of
 * it where the work tool cuts trees, each on `topic-<n>` with a commit
 * no remote has and a change, carried by one session: the handover
 * folder and each tree's head.
 */
async function carriedWorktrees(origin: string, count: number) {
	const leaving = folder(made, "leaving");
	const checkout = await cloneAt(origin, join(leaving, "src", "origin"));
	const cut = await worktreesOf(checkout, join(leaving, TREES), count);
	return { ...(await carried(leaving, cut.trees)), heads: cut.heads };
}

/**
 * Carries `trees` from the home `leaving` as one session's; answers
 * the handover folder and each tree as its done file names it.
 */
async function carried(leaving: string, trees: string[]) {
	const from = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	const away = await carryAway({
		exec,
		into: from,
		home: leaving,
		quest: QUEST,
		session: { id: SESSION, cwd: trees[0] ?? leaving },
		trees,
	});
	return { from, handed: away.handover.trees };
}

/** A home to arrive in, with a checkout of `origin` the fence guards. */
async function arrivingHome(origin: string) {
	const home = folder(made, "arriving");
	const checkout = await cloneAt(origin, join(home, "src", "origin"));
	return { home, checkout };
}

/** Arrives in `home`, keeping every line said, its commands run through `through`. */
async function arriveAt(home: string, from: string, through: Exec = exec) {
	const here = {
		trees: join(home, TREES),
		records: folder(made, "records"),
		turns: <T>(work: () => Promise<T>) => work(),
	};
	const { whole, said } = await arrivals(made).arriveAt(
		home,
		from,
		fakeClock(),
		[],
		here,
		through,
	);
	const trees = said.flatMap((line) => (line.kind === "tree" ? [line] : []));
	return { whole, trees };
}

/**
 * An exec that notes, as each worktree is cut, how many gits were
 * then cutting one and how many giving a tree its commits or files,
 * and that holds the first checkout until `enough` trees are at
 * theirs and a moment more has passed, or `held` milliseconds have.
 */
function watched(enough: number, held = HELD_MS) {
	const going = new Set<readonly string[]>();
	const seen = { cutsAtOnce: 0, settlingAtACut: 0, checkedOutTogether: 0 };
	let reached = 0;
	let open: () => void = () => {};
	const opened = new Promise<void>((resolve) => {
		open = resolve;
	});
	const through: Exec = async (command, args) => {
		if (isCut(args)) {
			const beside = [...going];
			seen.cutsAtOnce = Math.max(
				seen.cutsAtOnce,
				1 + beside.filter(isCut).length,
			);
			seen.settlingAtACut = Math.max(
				seen.settlingAtACut,
				beside.filter(settles).length,
			);
		}
		going.add(args);
		try {
			if (args.includes("checkout")) {
				reached += 1;
				if (reached === 1) {
					const until = Date.now() + held;
					while (reached < enough && Date.now() < until) await later(5);
					if (reached >= enough) await later(ONE_MORE_MS);
					seen.checkedOutTogether = reached;
					open();
				}
				await opened;
			}
			return await exec(command, args);
		} finally {
			going.delete(args);
		}
	};
	return { through, seen };
}

/** How the tree `name` under `home` stands: its checkout, branch, head and the file it changed. */
async function standing(home: string, name: string) {
	const tree = join(home, TREES, name);
	return {
		common: await git(
			tree,
			"rev-parse",
			"--path-format=absolute",
			"--git-common-dir",
		),
		branch: await git(tree, "symbolic-ref", "--short", "HEAD"),
		head: await git(tree, "rev-parse", "HEAD"),
		changed: readFileSync(join(tree, "README.md"), "utf8"),
	};
}

describe("a session's trees that arrive as worktrees of one checkout", () => {
	it("are cut one at a time and given their commits and files eight at a time, none cut meanwhile", async () => {
		const origin = await bareOrigin(made);
		const count = TREES_AT_ONCE + 2;
		const { from, heads } = await carriedWorktrees(origin, count);
		const { home, checkout } = await arrivingHome(origin);
		const { through, seen } = watched(TREES_AT_ONCE);

		const arrived = await arriveAt(home, from, through);

		expect(seen, "what went beside what").toEqual({
			cutsAtOnce: 1,
			settlingAtACut: 0,
			checkedOutTogether: TREES_AT_ONCE,
		});
		expect(arrived.whole, "everything came").toBe(true);
		expect(
			arrived.trees.map((line) => `${line.did} ${line.path}`),
			"said in the order the done file names them",
		).toEqual(heads.map((_, at) => `cloned ${join(home, TREES, `app-${at}`)}`));
		for (const [at, head] of heads.entries()) {
			expect(await standing(home, `app-${at}`), `tree ${at}`).toEqual({
				common: join(checkout, ".git"),
				branch: `topic-${at}`,
				head,
				changed: `changed in ${at}\n`,
			});
		}
	}, 120_000);

	it("stand whole each of six times eight arrive together", async () => {
		const origin = await bareOrigin(made);
		const { from, heads } = await carriedWorktrees(origin, TREES_AT_ONCE);
		const unwhole: string[] = [];

		for (let round = 0; round < 6; round++) {
			const { home } = await arrivingHome(origin);
			const arrived = await arriveAt(home, from);
			const refused = arrived.trees.flatMap((line) =>
				line.did === "refused" ? [`${line.path}: ${line.why}`] : [],
			);
			if (!arrived.whole || refused.length > 0) {
				unwhole.push(`round ${round}: ${refused.join("; ") || "not whole"}`);
				continue;
			}
			for (const [at, head] of heads.entries()) {
				const stands = await standing(home, `app-${at}`);
				if (stands.head !== head || stands.branch !== `topic-${at}`) {
					unwhole.push(`round ${round}: tree ${at} stands on ${stands.branch}`);
				}
			}
		}

		expect(unwhole, "arrivals that weren't whole").toEqual([]);
	}, 240_000);

	it("fetch a commit their bundles left out into the checkout once, the second finding it brought", async () => {
		const origin = await bareOrigin(made);
		const { home } = await arrivingHome(origin);
		// Pushed since the arriving checkout was made, so it lacks it.
		const ahead = await cloneAt(origin, join(folder(made, "ahead"), "origin"));
		await commit(ahead, "since.txt", "pushed since\n");
		await git(ahead, "push", "-q", "origin", "main");
		const { from } = await carriedWorktrees(origin, 2);
		let fetches = 0;
		const through: Exec = async (command, args) => {
			if (args.includes("fetch")) {
				fetches += 1;
				if (fetches === 1) {
					const until = Date.now() + SECOND_FETCH_MS;
					while (fetches < 2 && Date.now() < until) await later(5);
				}
			}
			return exec(command, args);
		};

		const arrived = await arriveAt(home, from, through);

		expect(
			{ whole: arrived.whole, fetches },
			"everything came, by one fetch",
		).toEqual({ whole: true, fetches: 1 });
	}, 60_000);

	it("is refused as it was alone where its changes don't apply, the others standing", async () => {
		const origin = await bareOrigin(made);
		const { from, heads, handed } = await carriedWorktrees(origin, 3);
		const { home, checkout } = await arrivingHome(origin);
		const patch = handed[1]?.patch ?? "none";
		expect(existsSync(join(from, patch)), "the second tree's patch").toBe(true);
		writeFileSync(join(from, patch), "no patch at all\n");

		const arrived = await arriveAt(home, from);

		expect(arrived.whole, "a refused tree isn't whole").toBe(false);
		expect(arrived.trees.map((line) => line.did)).toEqual([
			"cloned",
			"refused",
			"cloned",
		]);
		expect(arrived.trees[1]?.why).toMatch(/^Its changes didn't apply/);
		expect(
			existsSync(join(home, TREES, "app-1")),
			"the tree it cut is taken out",
		).toBe(false);
		const branches = await git(
			checkout,
			"for-each-ref",
			"--format=%(refname:short) %(objectname)",
			"refs/heads/topic-*",
		);
		expect(branches.split("\n"), "and its branch with it").toEqual([
			`topic-0 ${heads[0]}`,
			`topic-2 ${heads[2]}`,
		]);
	}, 60_000);
});

/** A tree as a done file names one: at `name` where the work tool cuts trees, on `branch`. */
function handed(
	origin: string,
	name: string,
	branch: string,
	more: Partial<HandedTree> = {},
): HandedTree {
	return {
		path: `~/${TREES}/${name}`,
		origin,
		branch,
		head: "0".repeat(40),
		needs: [],
		...more,
	};
}

/** The names of those of `trees` an arrival in `home` cuts beside one another, and how many gits it asked. */
async function besideIn(home: string, trees: readonly HandedTree[]) {
	let asked = 0;
	const counting: Exec = (command, args) => {
		asked += 1;
		return exec(command, args);
	};
	const cut = await cutBeside(
		counting,
		trees,
		{ home, trees: join(home, TREES) },
		join(folder(made, "scratch"), QUEST, "handover", "kestrel"),
	);
	return {
		names: trees
			.filter((tree) => cut.has(tree))
			.map((tree) => tree.path.split("/").at(-1)),
		asked,
	};
}

describe("which of an arrival's trees are cut beside one another", () => {
	it("are those a checkout the fence guards holds the origin of, on branches of their own", async () => {
		const origin = await bareOrigin(made);
		const { home } = await arrivingHome(origin);
		const trees = [
			handed(origin, "a", "topic-a"),
			handed(origin, "b", "topic-b"),
		];

		expect((await besideIn(home, trees)).names).toEqual(["a", "b"]);
	});

	it("is none where a single tree is cut, which asks no git", async () => {
		const origin = await bareOrigin(made);
		const { home } = await arrivingHome(origin);

		expect(await besideIn(home, [handed(origin, "a", "topic-a")])).toEqual({
			names: [],
			asked: 0,
		});
	});

	it("is none where no checkout the fence guards holds their origin, so each is cloned", async () => {
		const origin = await bareOrigin(made);
		const home = folder(made, "arriving");
		const trees = [
			handed(origin, "a", "topic-a"),
			handed(origin, "b", "topic-b"),
		];

		expect((await besideIn(home, trees)).names).toEqual([]);
	});

	it("leaves out a tree whose branch another names, as a disk that folds case reads it, or lies under", async () => {
		const origin = await bareOrigin(made);
		const { home } = await arrivingHome(origin);
		const trees = [
			handed(origin, "a", "topic"),
			handed(origin, "b", "Topic"),
			handed(origin, "c", "fix"),
			handed(origin, "d", "fix/deeper"),
			handed(origin, "e", "topic-e"),
			handed(origin, "f", "topic-f"),
		];

		expect((await besideIn(home, trees)).names).toEqual(["e", "f"]);
	});

	it("leaves out a tree that brings other branches, stands in a sparse checkout, already stands or has its branch checked out", async () => {
		const origin = await bareOrigin(made);
		const { home, checkout } = await arrivingHome(origin);
		await git(
			checkout,
			"worktree",
			"add",
			"-q",
			"-b",
			"topic-stands",
			join(home, TREES, "stands"),
		);
		await git(checkout, "branch", "topic-held");
		await git(checkout, "checkout", "-q", "topic-held");
		const trees = [
			handed(origin, "others", "topic-others", { others: { branches: [] } }),
			handed(origin, "sparse", "topic-sparse", {
				sparse: { cone: true, patterns: ["lib"] },
			}),
			handed(origin, "stands", "topic-stands"),
			handed(origin, "held", "topic-held"),
			handed(origin, "a", "topic-a"),
			handed(origin, "b", "topic-b"),
		];

		expect((await besideIn(home, trees)).names).toEqual(["a", "b"]);
	});
});

describe("two trees on one branch, arriving where a checkout holds their origin", () => {
	it("are made one after the other, the second refused for where the first stands", async () => {
		const origin = await bareOrigin(made);
		const leaving = folder(made, "leaving");
		const trees: string[] = [];
		for (const name of ["one", "two"]) {
			const checkout = await cloneAt(origin, join(leaving, "src", name));
			const tree = join(leaving, TREES, name);
			await git(checkout, "worktree", "add", "-q", "-b", "topic", tree);
			await commit(tree, `${name}.txt`, `made in ${name}\n`);
			trees.push(tree);
		}
		const { from } = await carried(leaving, trees);
		const { home } = await arrivingHome(origin);
		// The second is refused before any checkout of its own, so the
		// first's is held only a moment for one that never comes.
		const { through, seen } = watched(2, 300);

		const arrived = await arriveAt(home, from, through);

		expect(seen.checkedOutTogether, "trees checked out together").toBe(1);
		expect(arrived.trees.map((line) => [line.did, line.why])).toEqual([
			["cloned", undefined],
			[
				"refused",
				`Its branch topic is checked out at ${join(home, TREES, "one")}, which shares its branches, so it isn't moved from under it.`,
			],
		]);
	}, 60_000);
});
