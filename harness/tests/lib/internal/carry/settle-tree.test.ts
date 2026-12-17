/**
 * Taking a carried tree's bundle, through real git.
 *
 * A bundle holds the commits no remote has, and the tree it arrives in
 * already holds all they stand on. Fetched from, git walks every file
 * of what the tree holds to be sure the bundle joins it: in a tree of
 * a store the size of a monorepo's that took five seconds an arrival
 * on 17 December, for a bundle of one commit. Unpacked, the bundle's
 * own check of what it stands on is all git makes, so the cases here
 * keep how git is asked beside what the tree then holds, and that a
 * bundle which left out what its commits name is still refused.
 */

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { HandedTree } from "../../../../lib/internal/carry/handover.ts";
import { gitIn } from "../../../../lib/internal/carry/origin-view.ts";
import { takeBundle } from "../../../../lib/internal/carry/settle-tree.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	bareOrigin,
	cloneAhead,
	cloneAt,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * A tree here that holds origin's main, and the bundle of what a
 * checkout elsewhere has on `topic-app` past it, as its done file
 * names it; with each git the taking asks kept.
 */
async function arriving() {
	const origin = await bareOrigin(made);
	const leaving = await cloneAhead(
		origin,
		join(folder(made, "leaving"), "app"),
		"app",
	);
	const from = folder(made, "handover");
	const bundle = join(from, "app.bundle");
	await git(
		leaving,
		"bundle",
		"create",
		"-q",
		bundle,
		"origin/main..topic-app",
	);
	const here = await cloneAt(origin, join(folder(made, "arriving"), "app"));
	const tree: HandedTree = {
		path: here,
		origin,
		branch: "topic-app",
		head: await git(leaving, "rev-parse", "HEAD"),
		needs: [],
		bundle: "app.bundle",
	};
	const asks: (readonly string[])[] = [];
	const kept = gitIn((command, args) => {
		asks.push(args);
		return exec(command, args);
	}, here);
	const take = () => takeBundle(kept, tree, from);
	return { leaving, bundle, here, tree, asks, take };
}

/**
 * Writes over `bundle` one of the same commit of `leaving` whose pack
 * leaves out what that commit names at `path`, its topmost folder
 * where `path` is empty; answers the name of what was left out.
 */
async function leftOut(
	leaving: string,
	bundle: string,
	path: string,
): Promise<string> {
	const base = await git(leaving, "rev-parse", "origin/main");
	const head = await git(leaving, "rev-parse", "HEAD");
	const out = await git(leaving, "rev-parse", `HEAD:${path}`);
	const all = await git(leaving, "rev-list", "--objects", "origin/main..HEAD");
	const brought = all
		.split("\n")
		.map((line) => line.split(" ")[0])
		.filter((id) => id !== out);
	const pack = execFileSync(
		"git",
		["-C", leaving, "pack-objects", "--stdout", "-q"],
		{ input: `${brought.join("\n")}\n` },
	);
	const said = `# v2 git bundle\n-${base} base\n${head} refs/heads/topic-app\n\n`;
	writeFileSync(bundle, Buffer.concat([Buffer.from(said), pack]));
	return out;
}

describe("taking a carried tree's bundle", () => {
	it("brings the tree its head with no fetch, which walks all the tree holds", async () => {
		const { here, tree, asks, take } = await arriving();

		expect(await take(), "nothing is said against it").toBeUndefined();

		expect(
			await git(here, "cat-file", "-t", tree.head),
			"the head is in the tree",
		).toBe("commit");
		expect(
			asks.filter((args) => args.includes("fetch")),
			"git is asked for no fetch",
		).toEqual([]);
	});

	it("says why where the bundle stands on a commit the tree lacks", async () => {
		const { here, take } = await arriving();
		await git(here, "update-ref", "-d", "refs/remotes/origin/main");
		await git(here, "checkout", "-q", "--orphan", "apart");
		await git(here, "update-ref", "-d", "refs/heads/main");
		await git(here, "reflog", "expire", "--expire=now", "--all");
		await git(here, "gc", "-q", "--prune=now");

		expect(await take()).toMatch(/^git couldn't take its bundle: /);
	});

	it("says why where the bundle was cut short on its way", async () => {
		const { bundle, take } = await arriving();
		const whole = readFileSync(bundle);
		writeFileSync(bundle, whole.subarray(0, whole.length - 20));

		expect(await take()).toMatch(/^git couldn't take its bundle: /);
	});

	// What a fetch's walk refused and unpacking alone would take: its
	// head would stand under a branch over a hole.
	it("names a file its commits name that the bundle left out", async () => {
		const { leaving, bundle, take } = await arriving();
		const file = await leftOut(leaving, bundle, "work.txt");

		expect(await take()).toBe(
			`Its bundle didn't bring ${file}, which its commits name.`,
		);
	});

	it("says why where the bundle left out a folder its commits name", async () => {
		const { leaving, bundle, take } = await arriving();
		await leftOut(leaving, bundle, "");

		expect(await take()).toMatch(
			/^Its bundle didn't bring a folder its commits name: /,
		);
	});
});
