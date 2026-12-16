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
 *
 * The name is the purpose's own words, so it carries no owner before
 * a slash as the convention for a branch a session names does: who
 * the owner is is the host's to say, which nothing here asks. A
 * session that wants the name its convention gives asks with `branch`
 * that name and `from` the held one.
 */

import { realpathSync } from "node:fs";
import { displayPath } from "../../ui/path.ts";
import type { Exec } from "../exec/index.ts";
import { BRANCH_NAME_BUDGET, safeBranchName } from "./author.ts";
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

/** Whether the clone at `checkout` has `ref`. */
async function has(
	exec: Exec,
	checkout: string,
	ref: string,
): Promise<boolean> {
	const there = await exec("git", [
		"-C",
		checkout,
		"rev-parse",
		"--verify",
		"--quiet",
		ref,
	]);
	return there.code === 0;
}

/**
 * What `request` becomes where another checkout of its clone holds its
 * branch, or nothing where none does, the request names no local
 * checkout, or the tree it asks for is the one that holds it.
 *
 * `standsAt` answers every place the tree a request asks for stands or
 * would: where it would be cut, and where one already written down
 * for the same ask is. A branch held at one of them is the tree
 * itself, already cut, which the broker hands over; a branch held
 * anywhere else is somebody's other work.
 */
export async function besideHeld(
	exec: Exec,
	request: WorktreeRequest,
	standsAt: (asked: WorktreeRequest) => readonly string[],
): Promise<BesideHeld | undefined> {
	const checkout = request.repo.localPath;
	if (checkout === undefined) return undefined;
	const isOwn = (at: string, asked: WorktreeRequest): boolean =>
		standsAt(asked).some((own) => real(own) === real(at));
	const held = await heldAt(exec, checkout, request.branch);
	if (held === undefined || isOwn(held, request)) return undefined;
	const where = `${request.branch} is checked out at ${displayPath(held)}, and git keeps one checkout per branch`;
	const beside = `${where}, so a tree beside it goes on a new branch made from it`;
	// Named in a refusal as well as used: asked again from the held
	// branch by its bare name, a tree would start where a clone nobody
	// pulls has it, however far behind.
	const from = await startOf(exec, checkout, request.branch);
	const ask = `Ask again with \`branch\` a new name of your own and \`from\` ${from}.`;
	const made = branchNamed(request.purpose);
	if (made === undefined || made === request.branch) {
		return {
			refusal: `${beside}, and this purpose makes no name for one. ${ask}`,
		};
	}
	if (made.length > BRANCH_NAME_BUDGET) {
		return {
			refusal: `${beside}, and this purpose would make one's name ${made.length} characters, where a branch's keeps under ${BRANCH_NAME_BUDGET}. ${ask}`,
		};
	}
	const own: WorktreeRequest = { ...request, branch: made };
	const holder = await heldAt(exec, checkout, made);
	if (holder !== undefined && isOwn(holder, own)) {
		return {
			request: own,
			said: `${where}, so this tree is on the branch of its own it was cut on before, ${made}.`,
			from: request.branch,
		};
	}
	// A branch of that name the clone has, or origin alone, is somebody's
	// other work: a tree cut at it would stand on that, not on a branch
	// made from the held one, whatever this said.
	const here = await has(exec, checkout, `refs/heads/${made}`);
	if (here || (await has(exec, checkout, `refs/remotes/origin/${made}`))) {
		return {
			refusal: `${beside}; ${made}, as this purpose would name one, is a branch ${here ? "here" : "origin has"} already. ${ask}`,
		};
	}
	return {
		request: { ...own, baseBranch: from },
		said: `${where}, so this tree is on a new branch of its own, ${made}, made from ${from}.`,
		from,
	};
}
