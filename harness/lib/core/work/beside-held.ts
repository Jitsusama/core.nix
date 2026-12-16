/**
 * A worktree asked at a branch another checkout holds.
 *
 * git keeps one checkout per branch, so a tree asked at `main` beside
 * a main checkout standing on it can only fail, and so can one asked
 * at a branch another tree stands on. The cut used to hand git the ask
 * and pass on its refusal, with a remedy the tool had no parameter
 * for: on 16 December seven sessions on one machine were each refused
 * so, and each asked again at a new branch. Whoever asks for a tree at
 * a held branch wants its work to start from, so the ask is turned
 * into the one that works before git is called: a new branch of the
 * tree's own, named for its purpose and made from the held one.
 *
 * The new branch starts where origin has the held branch when the
 * clone's own is behind it or level, as a main checkout nobody pulls
 * is, and where the clone has it when that holds commits origin
 * lacks, which are the work the asker came for.
 */

import { realpathSync } from "node:fs";
import { displayPath } from "../../ui/path.ts";
import type { Exec } from "../exec/index.ts";
import { safeBranchName } from "./author.ts";
import type { TreeRequest } from "./tree.ts";

/** A worktree request, the only kind a held branch gets in the way of. */
type WorktreeRequest = Extract<TreeRequest, { intent: "worktree" }>;

/** What a request at a held branch becomes. */
export type BesideHeld =
	/** The request to make instead, and the sentence that says so. */
	| { request: WorktreeRequest; said: string; from: string }
	/** Why no request can be made for it, with the way to ask. */
	| { refusal: string };

/** Where a path really leads, or the path itself where that can't be read. */
function real(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// A folder that is gone leads nowhere else: compared as written.
		return path;
	}
}

/**
 * The checkout of the clone at `checkout` that stands on `branch`, or
 * nothing where none does or git can't say. Read from git's own list
 * of the clone's worktrees, which names the main checkout first.
 */
export async function heldAt(
	exec: Exec,
	checkout: string,
	branch: string,
): Promise<string | undefined> {
	const listed = await exec("git", [
		"-C",
		checkout,
		"worktree",
		"list",
		"--porcelain",
	]);
	if (listed.code !== 0) return undefined;
	let at: string | undefined;
	for (const line of listed.stdout.split("\n")) {
		if (line.startsWith("worktree ")) at = line.slice("worktree ".length);
		else if (line === `branch refs/heads/${branch}`) return at;
	}
	return undefined;
}

/**
 * A branch name made of a purpose: small letters, digits, dots and
 * slashes kept, everything else a hyphen, or nothing where that leaves
 * no name git takes.
 */
export function branchNamed(purpose: string): string | undefined {
	const named = purpose
		.toLowerCase()
		.replace(/[^a-z0-9./]+/g, "-")
		.replace(/^[-/.]+|[-/.]+$/g, "");
	return safeBranchName(named);
}

/**
 * What a new branch beside `branch` starts from: origin's, where the
 * clone has one and its own branch holds nothing origin's lacks, and
 * otherwise the clone's own.
 */
async function startOf(
	exec: Exec,
	checkout: string,
	branch: string,
): Promise<string> {
	const behind = await exec("git", [
		"-C",
		checkout,
		"merge-base",
		"--is-ancestor",
		`refs/heads/${branch}`,
		`refs/remotes/origin/${branch}`,
	]);
	return behind.code === 0 ? `origin/${branch}` : branch;
}

/**
 * What `request` becomes where another checkout of its clone holds its
 * branch, or nothing where none does, the request names no local
 * checkout, or the tree it asks for is the one that holds it.
 *
 * `standsAt` is every place the tree asked for stands or would: where
 * it would be cut, and where one already written down for the same
 * ask is. A branch held at one of them is the tree itself, already
 * cut, which the broker hands over.
 */
export async function besideHeld(
	exec: Exec,
	request: WorktreeRequest,
	standsAt: readonly string[],
): Promise<BesideHeld | undefined> {
	const checkout = request.repo.localPath;
	if (checkout === undefined) return undefined;
	const held = await heldAt(exec, checkout, request.branch);
	if (held === undefined) return undefined;
	const holder = real(held);
	if (standsAt.some((own) => real(own) === holder)) return undefined;
	const where = `${request.branch} is checked out at ${displayPath(held)}, and git keeps one checkout per branch`;
	const own = branchNamed(request.purpose);
	const ask = `Ask again with \`branch\` a new name of your own and \`from\` ${request.branch}.`;
	if (own === undefined || own === request.branch) {
		return {
			refusal: `${where}, so a tree beside it goes on a new branch made from it, and this purpose names none. ${ask}`,
		};
	}
	const there = await exec("git", [
		"-C",
		checkout,
		"rev-parse",
		"--verify",
		"--quiet",
		`refs/heads/${own}`,
	]);
	if (there.code === 0) {
		// One a tree stands on is the tree this ask cut before, which the
		// broker hands over; one nothing stands on is somebody's other work.
		if ((await heldAt(exec, checkout, own)) !== undefined) {
			return {
				request: { ...request, branch: own },
				said: `${where}, so this tree is on the branch of its own it was cut on before, ${own}.`,
				from: request.branch,
			};
		}
		return {
			refusal: `${where}, so a tree beside it goes on a new branch made from it; ${own}, as this purpose would name one, is a branch here already. ${ask}`,
		};
	}
	const from = await startOf(exec, checkout, request.branch);
	return {
		request: { ...request, branch: own, baseBranch: from },
		said: `${where}, so this tree is on a new branch of its own, ${own}, made from ${from}.`,
		from,
	};
}
