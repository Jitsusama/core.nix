/**
 * A session whose trees are worktrees of one checkout, carried from
 * one home and arrived in another, through real git: for the tests
 * of trees cut beside one another (arrive-cut-beside.test.ts) and of
 * trees cut ahead of their carry (trees-ahead-arrive.test.ts).
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Exec } from "../../../../../lib/core/exec/index.ts";
import { carryAway } from "../../../../../lib/internal/carry/carry-away.ts";
import type { HandedTree } from "../../../../../lib/internal/carry/handover.ts";
import { git } from "../../../../support/git-fixture.ts";
import { arrivals, fakeClock, QUEST, SESSION } from "./arriving.ts";
import { cloneAt, exec, folder, worktreesOf } from "./machines.ts";
import { TREES } from "./room.ts";

/** Homes a session's worktrees leave and arrive in, each folder made kept in `made`. */
export function worktreesCarried(made: string[]) {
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

	return { carried, carriedWorktrees, arrivingHome, arriveAt };
}

/**
 * Has the done file in the handover folder `from` say of its tree
 * `at` what `more` adds, as a carry that brought that would.
 */
export function saidOfTree(
	from: string,
	at: number,
	more: Partial<HandedTree>,
): void {
	const done = join(from, `${SESSION}.done.json`);
	const said = JSON.parse(readFileSync(done, "utf8"));
	said.trees[at] = { ...said.trees[at], ...more };
	writeFileSync(done, JSON.stringify(said));
}

/** How the tree `name` under `home` stands: its checkout, branch, head and the file it changed. */
export async function standing(home: string, name: string) {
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
