/**
 * A tree catching up with the commits it needs
 * (lib/internal/carry/catching-up.ts): the turn its fetches take, and
 * that a commit which came while it waited its turn isn't asked for
 * again. What a fetch brings, and why one fails, is held through real
 * git by the tests of arriving.
 */

import { describe, expect, it } from "vitest";
import {
	AT_ONCE,
	takeCommits,
	turnAt,
} from "../../../../lib/internal/carry/catching-up.ts";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
import type { ViewGit } from "../../../../lib/internal/carry/origin-view.ts";
import { inTurnByName } from "../../../../lib/internal/carry/several-at-once.ts";

const NEED = "a".repeat(40);
const HEAD = "b".repeat(40);

/** A tree with no bundle that needs `NEED` from origin's main. */
const tree: HandedTree = {
	path: "~/src/app",
	origin: "https://example.test/app.git",
	branch: "topic",
	head: HEAD,
	needs: [{ commit: NEED, on: "origin/main" }],
};

/**
 * A git that holds the commits in `here`, has a remote `origin`, and
 * keeps each fetch it is asked for in `fetched`, which brings `NEED`.
 */
function gitHolding(here: Set<string>) {
	const fetched: string[][] = [];
	const done = { code: 0, stdout: "", stderr: "", killed: false };
	const run = async (...args: string[]) => {
		if (args.includes("fetch")) {
			fetched.push(args);
			here.add(NEED);
		}
		return done;
	};
	const git: ViewGit = {
		run,
		ok: async (...args) =>
			args[0] === "cat-file"
				? here.has((args[2] ?? "").replace("^{commit}", ""))
				: args[0] === "remote",
		said: async () => undefined,
		fed: async () => done,
		within: () => ({ run, fed: async () => done }),
	};
	return { git, fetched };
}

describe("the turn a tree's fetches take", () => {
	it("is at once where the arrival gives none", async () => {
		expect(turnAt(undefined, "checkout")).toBe(AT_ONCE);
		expect(await AT_ONCE(async () => "went")).toBe("went");
	});

	it("is the one work under its name takes, where it gives one", async () => {
		const turn = turnAt(inTurnByName(), "checkout");
		const went: string[] = [];
		let end: () => void = () => {};
		const first = turn(
			() =>
				new Promise<void>((resolve) => {
					went.push("first");
					end = resolve;
				}),
		);
		const second = turn(async () => {
			went.push("second");
		});
		await new Promise((resolve) => setImmediate(resolve));
		expect(went, "with the first still going").toEqual(["first"]);

		end();
		await Promise.all([first, second]);

		expect(went).toEqual(["first", "second"]);
	});
});

describe("the commits a tree needs", () => {
	it("are fetched from the remote branch each was on, where they aren't here", async () => {
		const { git, fetched } = gitHolding(new Set([HEAD]));

		const why = await takeCommits(git, tree, "/handover", () => 60, AT_ONCE);

		expect(why).toBeUndefined();
		expect(fetched.map((args) => args.slice(-4))).toEqual([
			["-q", "--", "origin", "main"],
		]);
	});

	it("aren't fetched once another tree's fetch brought them as this one waited its turn", async () => {
		const here = new Set([HEAD]);
		const { git, fetched } = gitHolding(here);
		const whileWaiting: typeof AT_ONCE = (work) => {
			here.add(NEED);
			return work();
		};

		const why = await takeCommits(
			git,
			tree,
			"/handover",
			() => 60,
			whileWaiting,
		);

		expect(why).toBeUndefined();
		expect(fetched, "no fetch was asked for").toEqual([]);
	});

	it("says its time ran out before a fetch is asked for, where none is left", async () => {
		const { git, fetched } = gitHolding(new Set([HEAD]));

		const why = await takeCommits(git, tree, "/handover", () => 0, AT_ONCE);

		expect(why).toBe(
			`It needs ${NEED} from origin/main, but the 3600 seconds its tree had to reach origin all told ran out before it was asked for.`,
		);
		expect(fetched).toEqual([]);
	});
});
