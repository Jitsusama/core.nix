/**
 * A session's trees that are worktrees of one checkout, where the
 * work tool cuts them, carried away from a cloud room through real
 * git: they are packed while one another are, though they share a
 * repository, and each goes with its own commits and its own changes
 * (lib/internal/carry/trees-packed.ts). So are they read for what a
 * session is told stays (lib/internal/carry/stays-unsaid.ts).
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import { whatStaysUnsaid } from "../../../../lib/internal/carry/stays-unsaid.ts";
import { PACKED_AT_ONCE } from "../../../../lib/internal/carry/trees-packed.ts";
import { QUEST, SESSION } from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAt,
	exec,
	folder,
	removeAll,
	treeNamed,
	worktreesOf,
} from "./support/machines.ts";
import { roomOf, TREES } from "./support/room.ts";

/** The cores every case's machine says it has: half of them is more than eight. */
const CORES = 24;

// Whatever machine runs the cases, so a bound of eight fails on each.
vi.mock("node:os", async (actual) => ({
	...(await actual<typeof import("node:os")>()),
	availableParallelism: () => CORES,
}));

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * How long each tree's first git is held for the others' to be
 * asked, at most: far past what twelve take on a busy machine, and
 * waited out only where they never come.
 */
const HELD_MS = 20_000;

/** How long a tree past those awaited has to be named, were one to be. */
const ONE_MORE_MS = 250;

/**
 * A room, a checkout under its home, and `count` worktrees of that
 * checkout where the work tool cuts trees: each on a branch of its
 * own with a commit no remote has, a change, a file never added and a
 * file git ignores.
 */
async function worktreesOnRoom(count: number) {
	const origin = await bareOrigin(made);
	const room = await roomOf(made, origin);
	const checkout = await cloneAt(origin, join(room.home, "src", "origin"));
	writeFileSync(join(checkout, ".git", "info", "exclude"), "*.log\n");
	const cut = await worktreesOf(checkout, join(room.home, TREES), count);
	for (const [at, tree] of cut.trees.entries()) {
		writeFileSync(join(tree, `draft-${at}.txt`), `never added in ${at}\n`);
		writeFileSync(join(tree, "kept.log"), "a build's output\n");
	}
	return { room, checkout, ...cut };
}

/**
 * An exec that holds each tree's first git until a git has named
 * `enough` of `trees`, or `HELD_MS` have passed, and says how many
 * had been named by then: none ends meanwhile, so none is named in
 * the place of one that ended, and a tree named past `enough` is
 * counted too once a moment more has passed.
 */
function heldUntilAsked(trees: readonly string[], enough: number) {
	const asked = new Set<string>();
	let together = 0;
	let opened: Promise<void> | undefined;
	const open = async (): Promise<void> => {
		const until = Date.now() + HELD_MS;
		while (asked.size < enough && Date.now() < until) await later(5);
		await later(ONE_MORE_MS);
		together = asked.size;
	};
	const through: Exec = async (command, args) => {
		const tree = treeNamed(args);
		if (tree !== undefined && trees.includes(tree) && !asked.has(tree)) {
			asked.add(tree);
			opened ??= open();
			await opened;
		}
		return exec(command, args);
	};
	return { through, together: () => together };
}

describe("worktrees of one checkout carried away from a cloud room", () => {
	it("are packed while one another are, each with its own commits and changes", async () => {
		// More than the eight every carry packed together until 18 December,
		// and one more than half the cores, which are all that go together.
		const count = CORES / 2 + 1;
		const { room, trees, heads } = await worktreesOnRoom(count);
		const held = heldUntilAsked(trees, CORES / 2);
		const into = join(folder(made, "scratch"), QUEST, "handover", "room");

		const away = await carryAway({
			exec: held.through,
			into,
			home: room.home,
			quest: QUEST,
			session: { id: SESSION, cwd: trees[0] ?? room.home },
			trees,
			room,
		});

		expect(CORES / 2, "more than every carry's eight").toBeGreaterThan(
			PACKED_AT_ONCE,
		);
		expect(held.together(), "trees being packed together").toBe(CORES / 2);
		expect(
			away.trees.map((one) => [one.kind, one.path]),
			"each carried, in the order given",
		).toEqual(trees.map((tree) => ["carried", tree]));
		const handed = away.handover.trees;
		expect(handed.map((tree) => [tree.branch, tree.head])).toEqual(
			heads.map((head, at) => [`topic-${at}`, head]),
		);
		for (const [at, tree] of handed.entries()) {
			const listed = await exec("git", [
				"bundle",
				"list-heads",
				join(into, tree.bundle ?? "none"),
			]);
			expect(listed.stdout.trim(), `the bundle of tree ${at}`).toBe(
				`${heads[at]} refs/heads/topic-${at}`,
			);
			const patch = readFileSync(join(into, tree.patch ?? "none"), "utf8");
			const drafts = [...patch.matchAll(/^\+\+\+ b\/(draft-\d+\.txt)$/gm)];
			expect(
				drafts.map((found) => found[1]),
				`the files never added in the patch of tree ${at}`,
			).toEqual([`draft-${at}.txt`]);
			expect(patch, `the change in the patch of tree ${at}`).toContain(
				`+changed in ${at}\n`,
			);
		}
	}, 60_000);

	it("are read for what stays while one another are", async () => {
		const { room, trees } = await worktreesOnRoom(CORES / 2 + 1);
		const held = heldUntilAsked(trees, CORES / 2);

		const said = await whatStaysUnsaid({
			exec: held.through,
			trees,
			room,
			to: "skiff",
			here: "a-room",
			folder: trees[0] ?? room.home,
			loose: async () => 0,
		});

		expect(held.together(), "trees being read together").toBe(CORES / 2);
		expect(
			(said ?? "").split("\n").filter((line) => line.includes("kept.log")),
		).toEqual(trees.map((tree) => `- ${tree}: 1 path git ignores: "kept.log"`));
	}, 60_000);
});
