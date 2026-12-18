/**
 * The machine's sweep of the trees a carry brought, where a tree
 * nobody holds stays for what git says of it, and where the machine's
 * reading isn't whole and the pass takes none. Whose a tree is and who
 * holds it are told in `carried-swept.test.ts`.
 */

import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import type { CarriedSight } from "../../../lib/core/work/carried-judged.ts";
import type { CarriedAsking } from "../../../lib/core/work/carried-swept.ts";
import { git } from "../../support/git-fixture.ts";
import {
	A_DAY_ON,
	AS,
	carriedPassRig,
	carriedTree,
	checkout,
	filed,
	lineOf,
	listedThenDue,
	MADE,
	pass,
	ran,
	recordAt,
	records,
	root,
	standing,
} from "./support/carried-pass.ts";

carriedPassRig();

describe("a carried tree nobody holds, by what git says of it", () => {
	it.each([
		[
			"a commit on it that no remote's branch holds",
			async (path: string) => {
				writeFileSync(join(path, "notes.txt"), "a thought\n");
				await git(path, "add", "notes.txt");
				await git(path, ...AS, "commit", "-qm", "a thought");
			},
			"1 commit on it is on no remote",
		],
		[
			"a commit only a ref of its own holds",
			async (path: string) => {
				writeFileSync(join(path, "notes.txt"), "a thought\n");
				await git(path, "add", "notes.txt");
				await git(path, ...AS, "commit", "-qm", "a thought");
				await git(path, "update-ref", "refs/worktree/kept", "HEAD");
				await git(path, "reset", "-q", "--hard", "HEAD~1");
			},
			"1 commit on it is on no remote",
		],
		[
			"a file changed and not committed",
			async (path: string) => {
				const [name = ""] = (await git(path, "ls-files")).split("\n");
				writeFileSync(join(path, name), "changed\n");
			},
			"it holds uncommitted work",
		],
		[
			"a file never added",
			async (path: string) => {
				writeFileSync(join(path, "notes.txt"), "half a thought\n");
			},
			"it holds uncommitted work",
		],
		[
			"a file never added, where its checkout's settings hide such files from a status",
			async (path: string) => {
				await git(checkout, "config", "status.showUntrackedFiles", "no");
				writeFileSync(join(path, "notes.txt"), "half a thought\n");
			},
			"it holds uncommitted work",
		],
		[
			"a lock against its removal",
			async (path: string) => {
				await git(checkout, "worktree", "lock", path);
			},
			"it is locked against removal",
		],
		[
			"an edit to a file git is told to assume unchanged",
			async (path: string) => {
				const [name = ""] = (await git(path, "ls-files")).split("\n");
				await git(path, "update-index", "--assume-unchanged", name);
				writeFileSync(join(path, name), "changed\n");
			},
			"git is told to assume a file of it unchanged",
		],
		[
			"a rebase under way",
			async (path: string) => {
				const own = await git(path, "rev-parse", "--absolute-git-dir");
				mkdirSync(join(own.trim(), "rebase-merge"));
			},
			"its git folder holds rebase-merge",
		],
		[
			"files a history guard moved aside",
			async (path: string) => {
				const own = await git(path, "rev-parse", "--absolute-git-dir");
				mkdirSync(join(own.trim(), "kept-aside"));
			},
			"its git folder holds kept-aside",
		],
	])("stands where it holds %s", async (_what, make, why) => {
		const path = await carriedTree();
		await pass(MADE);
		await make(path);

		const { told, logged } = await pass(A_DAY_ON);

		expect(lineOf(told, path)).toContain(`stays, since ${why}`);
		expect(standing(path)).toBe("stands");
		expect(readdirSync(records), "its record stands").toHaveLength(1);
		expect(logged, "nothing was asked of it").toEqual([]);
	});

	it("stands where its store's settings would have git read its refs elsewhere, and no git reads it", async () => {
		const path = await carriedTree();
		await git(checkout, "config", "extensions.refStorage", "reftable");

		const { told } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"stays, since no git of the sweep reads it:",
		);
		expect(ran, "no git of the pass's ran").toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("stands where it is a repository of its own, which this pass never removes whole", async () => {
		const path = join(root, "clone");
		await git(root, "clone", "-q", checkout, path);
		filed(path);

		const { told, logged } = await listedThenDue();

		expect(lineOf(told, path)).toContain(
			"stays, since it is a repository of its own, not a worktree",
		);
		expect(standing(join(path, ".git"))).toBe("stands");
		expect(logged, "nothing was asked of it").toEqual([]);
	});
});

describe("a machine whose reading isn't whole", () => {
	/** A due tree and the pass that would take it, asked as `more` says. */
	async function dueWith(
		more: Partial<CarriedAsking> & { sight?: CarriedSight },
	): Promise<{ path: string; told: string[] }> {
		const path = await carriedTree();
		await pass(MADE);
		const { told } = await pass(A_DAY_ON, more);
		return { path, told };
	}

	it("takes none where a record of the work tool's won't read", async () => {
		const path = await carriedTree();
		await pass(MADE);
		writeFileSync(recordAt("half-written"), '{"identity":');

		const { told } = await pass(A_DAY_ON);

		expect(told).toEqual([
			"carried trees: this machine took none, since the work tool's record half-written.json couldn't be read, and it may name a session on a tree; a pass once that record reads judges them.",
		]);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the node's word isn't read", async () => {
		const asked: string[] = [];
		const { path, told } = await dueWith({
			node: async () => "the node at its socket didn't answer",
			hyphae: async () => {
				asked.push("hyphae");
				return { naming: () => [], listing: () => [], present: new Set() };
			},
		});

		expect(told).toEqual([
			"carried trees: this machine took none, since its node's word wasn't read: the node at its socket didn't answer; a pass once the node answers judges them.",
		]);
		expect(asked, "the hyphae, asked though no node answered").toEqual([]);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the hyphae can't be read", async () => {
		const { path, told } = await dueWith({
			hyphae: async () => ({
				none: "a hypha was left out of the reading of the hyphae",
				once: "that is mended",
			}),
		});

		expect(told).toEqual([
			"carried trees: this machine took none, since a hypha was left out of the reading of the hyphae; a pass once that is mended judges them.",
		]);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the sweep doesn't see every process of the machine", async () => {
		const { path, told } = await dueWith({
			sight: { seesAll: async () => false },
		});

		expect(told[0]).toContain(
			"took none, since this sweep doesn't see every process of the machine",
		);
		expect(standing(path)).toBe("stands");
	});

	it("takes none where the list of what it would release can't be written", async () => {
		const path = await carriedTree();
		const listedAt = join(root, "a-folder");
		mkdirSync(listedAt);

		const { told } = await pass(A_DAY_ON, { listedAt });

		expect(told[0]).toContain(
			`took none, since the list of what it would release couldn't be written at ${listedAt}`,
		);
		expect(standing(path)).toBe("stands");
	});

	it("takes none while another pass of its kind holds its lock", async () => {
		const lockAt = join(root, "held.lock");
		writeFileSync(lockAt, `${process.pid}\n`);

		const { path, told } = await dueWith({ lockAt });

		expect(told.join("\n")).toContain(
			"another pass of this kind holds its lock",
		);
		expect(standing(path)).toBe("stands");
	});

	it("stops where the sweep stands down, saying how many it left", async () => {
		const one = await carriedTree("one");
		const two = await carriedTree("two");
		await pass(MADE);
		let asked = 0;

		const { told } = await pass(A_DAY_ON, {
			standsDownFor: async () => {
				asked += 1;
				return asked > 1 ? "a switch that stands armed" : undefined;
			},
		});

		expect([standing(one), standing(two)].sort()).toEqual(["gone", "stands"]);
		expect(told.at(-1)).toBe(
			"carried trees: this machine stood down for a switch that stands armed with 1 tree still to release; a pass after it releases the rest.",
		);
	});

	it("says so where the machine holds no tree a carry brought", async () => {
		const { told } = await pass(MADE);

		expect(told).toEqual([
			"carried trees: this machine holds no tree a carry brought.",
		]);
	});
});
