/**
 * A carried tree's bundle, for the cases of taking one: the checkout
 * it leaves, the tree it arrives in, the bundle a carry writes of the
 * commits no remote has, and one of the same commits whose pack leaves
 * something out, as a bundle made wrongly or written by a command may.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import type { HandedTree } from "../../../../../lib/internal/carry/handover.ts";
import { git } from "../../../../support/git-fixture.ts";
import { bareOrigin, cloneAhead, cloneAt, commit, folder } from "./machines.ts";

/** Where a tree leaves from and where it arrives, with each git asked there kept. */
export interface Machines {
	readonly origin: string;
	readonly leaving: string;
	readonly here: string;
	readonly from: string;
	readonly asks: (readonly string[])[];
}

/**
 * A checkout that has a commit on `topic-app` past origin's main, and
 * a tree here that holds origin's main; `made` keeps their folders.
 */
export async function machines(made: string[]): Promise<Machines> {
	const origin = await bareOrigin(made);
	const leaving = await cloneAhead(
		origin,
		join(folder(made, "leaving"), "app"),
		"app",
	);
	const here = await cloneAt(origin, join(folder(made, "arriving"), "app"));
	return { origin, leaving, here, from: folder(made, "handover"), asks: [] };
}

/**
 * Bundles what the leaving checkout has past origin's main, as a carry
 * does, and answers the tree as its done file names it: standing on
 * origin's main, where the walk that made the bundle stopped.
 */
export async function bundled({ origin, leaving, here, from }: Machines) {
	const range = "origin/main..topic-app";
	await git(leaving, "bundle", "create", "-q", join(from, "app.bundle"), range);
	return {
		path: here,
		origin,
		branch: "topic-app",
		head: await git(leaving, "rev-parse", "topic-app"),
		needs: [
			{
				commit: await git(leaving, "rev-parse", "origin/main"),
				on: "origin/main",
			},
		],
		bundle: "app.bundle",
	} satisfies HandedTree;
}

/**
 * Writes over the tree's bundle one of the same commits whose pack
 * leaves out what its head names at `path`, its topmost folder where
 * `path` is empty; answers the name of what was left out.
 */
export async function leftOut(
	{ leaving, from }: Pick<Machines, "leaving" | "from">,
	tree: HandedTree & { readonly bundle: string },
	path: string,
): Promise<string> {
	const stoodOn = tree.needs.map((need) => need.commit);
	const out = await git(leaving, "rev-parse", `${tree.head}:${path}`);
	const all = await git(
		leaving,
		"rev-list",
		"--objects",
		tree.head,
		"--not",
		...stoodOn,
	);
	const brought = all
		.split("\n")
		.map((line) => line.split(" ")[0])
		.filter((id) => id !== out);
	const pack = execFileSync(
		"git",
		["-C", leaving, "pack-objects", "--stdout", "-q"],
		{ input: `${brought.join("\n")}\n` },
	);
	const said = [
		"# v2 git bundle",
		...stoodOn.map((commit) => `-${commit} stood on`),
		`${tree.head} refs/heads/${tree.branch}`,
		"",
		"",
	].join("\n");
	writeFileSync(
		join(from, tree.bundle),
		Buffer.concat([Buffer.from(said), pack]),
	);
	return out;
}

/** Commits `file`, in a folder of its own where it names one. */
export function commitDeep(tree: string, file: string): Promise<string> {
	mkdirSync(dirname(join(tree, file)), { recursive: true });
	return commit(tree, file, `in ${file}\n`);
}

/**
 * Moves origin's main on, known at both ends, and joins it into the
 * leaving checkout's branch in a commit that puts `joined.txt` in
 * place itself, which neither of the two it joins holds.
 */
export async function joinMain(
	made: string[],
	{ origin, leaving, here }: Machines,
): Promise<void> {
	const desk = await cloneAt(origin, join(folder(made, "desk"), "app"));
	await commit(desk, "theirs.txt", "on main since\n");
	await git(desk, "push", "-q", "origin", "main");
	await git(leaving, "fetch", "-q", "origin");
	await git(here, "fetch", "-q", "origin");
	await git(leaving, "merge", "-q", "--no-ff", "--no-edit", "origin/main");
	writeFileSync(join(leaving, "joined.txt"), "made in the joining\n");
	await git(leaving, "add", "joined.txt");
	await git(leaving, "commit", "-q", "--amend", "--no-edit");
}
