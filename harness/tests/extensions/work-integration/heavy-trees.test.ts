/**
 * A tree whose index is heavy is asked its status only by name: tidy
 * and reclaim keep it unasked and say how to ask it, and a call that
 * names it among its paths asks it as any other.
 */

import { existsSync, readFileSync, truncateSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { isAbsolute, join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { GLYPH } from "../../../extensions/work-integration/render.ts";
import { heavyByNameOnly } from "../../../extensions/work-integration/tools/heavy-trees.ts";
import type { Exec } from "../../../lib/core/exec/index.ts";
import { HEAVY_INDEX_BYTES } from "../../../lib/core/work/sweep-light.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { idleMachine } from "../../core/work/support/idle-machine.ts";
import { git } from "../../support/git-fixture.ts";
import { checkout, scratchDir, work } from "./worked.ts";

const MIB = 1024 * 1024;

/** A status as the survey asks it of the tree at `path`. */
const statusOf = (path: string): string[] => [
	"-C",
	path,
	"-c",
	"core.fsmonitor=false",
	"--no-optional-locks",
	"status",
	"--porcelain=v1",
	"--untracked-files=normal",
];

/** An exec that answers clean, and the trees it was asked of. */
function answering(): { exec: Exec; ran: string[] } {
	const ran: string[] = [];
	return {
		ran,
		exec: async (_command, args) => {
			ran.push(args[1] ?? "");
			return { code: 0, stdout: "", stderr: "" };
		},
	};
}

const same = (path: string): string => path;

idleMachine();

describe("a status asked of heavy trees only by name", () => {
	it("asks a tree whose index is light", async () => {
		const { exec, ran } = answering();
		const asking = heavyByNameOnly(exec, [], same, () => HEAVY_INDEX_BYTES);

		const answer = await asking.exec("git", statusOf("/trees/light"));

		expect(answer.code).toBe(0);
		expect(ran).toEqual(["/trees/light"]);
		expect(asking.why("/trees/light")).toBeUndefined();
	});

	it("refuses a heavy tree unrun, and says its size and how to ask it", async () => {
		const { exec, ran } = answering();
		const asking = heavyByNameOnly(exec, [], same, () => 546 * MIB);

		const answer = await asking.exec("git", statusOf("/trees/heavy"));

		expect(answer.code, "as a status that failed").not.toBe(0);
		expect(ran, "trees git was asked of").toEqual([]);
		expect(asking.why("/trees/heavy")).toBe(
			"its index is 546 MB, all of which a status reads, so it is asked only by name: work tidy or work reclaim with it among paths asks it",
		);
	});

	it("asks a heavy tree the call named", async () => {
		const { exec, ran } = answering();
		const asking = heavyByNameOnly(
			exec,
			["/trees/heavy"],
			same,
			() => 546 * MIB,
		);

		const answer = await asking.exec("git", statusOf("/trees/heavy"));

		expect(answer.code).toBe(0);
		expect(ran).toEqual(["/trees/heavy"]);
		expect(asking.why("/trees/heavy")).toBeUndefined();
	});

	it("knows a named tree by the spelling two of its names share", async () => {
		const { exec, ran } = answering();
		const asking = heavyByNameOnly(
			exec,
			["/TREES/heavy"],
			(path) => path.toLowerCase(),
			() => 546 * MIB,
		);

		await asking.exec("git", statusOf("/trees/heavy"));

		expect(ran).toEqual(["/trees/heavy"]);
	});

	it("knows a tree by another spelling than the call named it by", async () => {
		const { exec, ran } = answering();
		const asking = heavyByNameOnly(
			exec,
			["/trees/heavy"],
			(path) => path.toLowerCase(),
			() => 546 * MIB,
		);

		await asking.exec("git", statusOf("/TREES/heavy"));

		expect(ran).toEqual(["/TREES/heavy"]);
	});

	it("knows a tree named from home, as an answer prints it", async () => {
		const { exec, ran } = answering();
		const asking = heavyByNameOnly(
			exec,
			["~/trees/heavy"],
			same,
			() => 546 * MIB,
		);
		const heavy = join(homedir(), "trees/heavy");

		await asking.exec("git", statusOf(heavy));

		expect(ran).toEqual([heavy]);
	});

	it("keeps a tree whose index can't be read plainly, whoever names it", async () => {
		const { exec, ran } = answering();
		const asking = heavyByNameOnly(
			exec,
			["/trees/odd"],
			same,
			() => Number.POSITIVE_INFINITY,
		);

		const answer = await asking.exec("git", statusOf("/trees/odd"));

		expect(answer.code, "as a status that failed").not.toBe(0);
		expect(ran, "trees git was asked of").toEqual([]);
		expect(asking.why("/trees/odd")).toBe(
			"where its index lies can't be read plainly, so it is kept unasked",
		);
	});
});

/** A worktree beside the checkout at a new branch `name`. */
async function spareTree(name: string): Promise<string> {
	const path = join(scratchDir(), name);
	await git(checkout(), "worktree", "add", "-q", "-b", name, path);
	return path;
}

/**
 * Make the tree at `path` heavy by its size alone: a shared index file
 * of holes beside its index, which git never reads as its index names
 * none, so its status answers as before.
 */
function madeHeavy(path: string): void {
	const named = readFileSync(join(path, ".git"), "utf8")
		.replace(/^gitdir: /, "")
		.trim();
	const gitDir = isAbsolute(named) ? named : resolve(path, named);
	const holes = join(gitDir, "sharedindex.holes");
	writeFileSync(holes, "");
	truncateSync(holes, HEAVY_INDEX_BYTES + 1);
}

describe("tidy and reclaim beside a heavy tree", () => {
	const HOW =
		"its index is 64 MB, all of which a status reads, so it is asked only by name: work tidy or work reclaim with it among paths asks it";

	it("does not take a heavy tree named only in the limit, or an unlisted light one", async () => {
		const heavy = await spareTree("heavy");
		madeHeavy(heavy);
		const light = await spareTree("light");
		const answer = await work({
			action: "reclaim",
			tree: checkout(),
			only: [heavy],
		});
		expect(answer.text).toContain(HOW);
		expect(answer.details).toMatchObject({ reclaimed: 0 });
		expect(existsSync(heavy), "the heavy tree was never offered").toBe(true);
		expect(existsSync(light), "the light tree was never named").toBe(true);
	});

	it("tidy keeps it unasked and says how to ask it", async () => {
		const heavy = await spareTree("heavy");
		madeHeavy(heavy);

		const answer = await work({ action: "tidy", tree: checkout() });

		expect(answer.text).toContain(
			`   ${GLYPH.refused} ${displayPath(heavy)}: ${HOW}`,
		);
		expect(answer.details).toMatchObject({ reclaimable: 0 });
	});

	it("reclaim keeps it, and says so beside the tree it takes", async () => {
		const heavy = await spareTree("heavy");
		madeHeavy(heavy);
		const light = await spareTree("light");

		const answer = await work({ action: "reclaim", tree: checkout() });

		expect(answer.text).toContain(
			`   ${GLYPH.refused} ${displayPath(heavy)}: ${HOW}`,
		);
		expect(answer.details).toEqual({
			ok: true,
			reclaimed: 1,
			setAside: 0,
			reclaimedPaths: [light],
		});
		expect(existsSync(light), "the light tree is taken").toBe(false);
		expect(existsSync(heavy), "the heavy tree stays").toBe(true);
	});

	it("reclaim asks it when the call names it, and takes it back", async () => {
		const heavy = await spareTree("heavy");
		madeHeavy(heavy);

		const answer = await work({
			action: "reclaim",
			tree: checkout(),
			paths: [heavy],
		});

		expect(answer.details).toEqual({
			ok: true,
			reclaimed: 1,
			setAside: 0,
			reclaimedPaths: [heavy],
		});
		expect(existsSync(heavy), "the heavy tree is taken").toBe(false);
	});

	it("reclaim says of a tree the call named why it stays, beside the tree it takes", async () => {
		const heavy = await spareTree("heavy");
		madeHeavy(heavy);
		writeFileSync(join(heavy, "unsaved.txt"), "work nobody committed");
		const light = await spareTree("light");

		const answer = await work({
			action: "reclaim",
			tree: checkout(),
			paths: [heavy],
		});

		expect(answer.text).toContain(`${displayPath(heavy)}: `);
		expect(answer.text).not.toContain("asked only by name");
		expect(answer.details).toEqual({
			ok: true,
			reclaimed: 1,
			setAside: 0,
			reclaimedPaths: [light],
		});
		expect(existsSync(light), "the light tree is taken").toBe(false);
		expect(existsSync(heavy), "the heavy tree stays").toBe(true);
	});

	it("tidy counts the heavy trees it passed by in its closing words", async () => {
		madeHeavy(await spareTree("heavy"));
		madeHeavy(await spareTree("heavier"));

		const answer = await work({ action: "tidy", tree: checkout() });

		expect(answer.text).toContain(
			"2 trees with a heavy index weren't asked: a status reads a tree's",
		);
	});
});
