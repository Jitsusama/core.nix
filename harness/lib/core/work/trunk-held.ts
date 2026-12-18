/**
 * Bringing a remote's trunk into a checkout that lacks its tip, for a
 * push that was stopped on its own machine.
 *
 * A machine may run a hook before every push that reads what the push
 * would send. One such hook reads a new branch's commits as those no
 * tip of the remote's reaches, asking the remote itself for its tips
 * and keeping only the ones the checkout holds; the checkout's own
 * record of the remote's trunk is never read. A trunk that moved
 * since the checkout last fetched has a tip the checkout lacks, so
 * every merge the trunk took since the newest tip that is held reads
 * as the branch's own. On 18 December 2026 a push of one commit, cut
 * from a trunk minutes old, was refused for a line a merge on
 * the trunk had added, in a file the commit never touched.
 *
 * So a push stopped on this machine, which git says with no ref the
 * remote rejected, has the remote asked for its trunk's tip
 * (`publish.ts`). Where the
 * checkout lacks that commit the trunk is fetched, and the push is
 * tried once more. Where it holds it nothing is fetched and the
 * refusal stands, since the hook then read the branch as it is.
 *
 * A checkout whose fetches its owner rules (`fetch-rules.ts`) is left
 * as it is: its trunk is heavy to fetch and moves under every push,
 * so a refusal there would cost a fetch each time and mend nothing.
 */

import type { Exec, ExecResult } from "../exec/index.ts";
import type { FetchRules } from "./fetch-rules.ts";
import { ask, ONE_REF } from "./tree-git.ts";

/**
 * Brings `remote`'s trunk into the tree at `treePath` where the tree
 * lacks its tip, answering the trunk's branch name; nothing where the
 * tree holds the tip already, the remote or its trunk can't be read,
 * the fetch fails or the checkout's fetches are ruled.
 */
export type BringsTrunk = (
	treePath: string,
	remote: string,
) => Promise<string | undefined>;

/** What bringing a trunk in runs. */
export interface TrunkDeps {
	readonly exec: Exec;
	/** The fetch rule of the checkout whose common git folder is given. */
	readonly rules?: FetchRules;
}

/** What git says of a ref the remote itself turned down, a stale lease too. */
const REMOTE_REJECTED = /\[(?:remote )?rejected\]/;

/** What git says last of a push that sent less than it was asked to. */
const SOME_REFS_FAILED = "failed to push some refs";

/**
 * Whether a push was stopped on this machine, as a hook run before it
 * stops one: git says its refs failed and names none the remote
 * rejected. A remote never reached, a sign-in it refused and a
 * machine its host refuses end otherwise, with no such line, so none
 * of them is taken for this.
 */
export function stoppedHere(result: ExecResult): boolean {
	const said = `${result.stderr}\n${result.stdout}`;
	return (
		result.code !== 0 &&
		said.includes(SOME_REFS_FAILED) &&
		!REMOTE_REJECTED.test(said)
	);
}

/** Where a remote's own branches are named. */
const HEADS = "refs/heads/";

/** The branch a remote's HEAD names, as `ls-remote --symref` says it. */
const NAMED = /^ref: refs\/heads\/(\S+)\tHEAD$/;

/** The commit a remote's HEAD is at, as `ls-remote` says it. */
const TIP = /^([0-9a-f]{40,64})\tHEAD$/;

/** Whether the checkout of the tree at `treePath` has its fetches ruled. */
async function ruled(
	exec: Exec,
	rules: FetchRules | undefined,
	treePath: string,
): Promise<boolean> {
	if (rules === undefined) return false;
	const gitDir = await ask(exec, treePath, [
		"rev-parse",
		"--path-format=absolute",
		"--git-common-dir",
	]);
	// A checkout git can't place is fetched by nobody's leave.
	return gitDir === undefined || (await rules(gitDir)) !== undefined;
}

/** One that brings a remote's trunk into a tree lacking its tip. */
export function createTrunkBringer(deps: TrunkDeps): BringsTrunk {
	const { exec, rules } = deps;
	return async (treePath, remote) => {
		if (await ruled(exec, rules, treePath)) return undefined;
		const asked = await exec("git", [
			"-C",
			treePath,
			...ONE_REF,
			"ls-remote",
			"--symref",
			"--",
			remote,
			"HEAD",
		]);
		if (asked.code !== 0) return undefined;
		const lines = asked.stdout.split("\n");
		const trunk = lines.map((line) => NAMED.exec(line)?.[1]).find(Boolean);
		const tip = lines.map((line) => TIP.exec(line)?.[1]).find(Boolean);
		if (trunk === undefined || tip === undefined) return undefined;
		const held = await exec("git", [
			"-C",
			treePath,
			"cat-file",
			"-e",
			`${tip}^{commit}`,
		]);
		if (held.code === 0) return undefined;
		// The refspec is spelled out, so the tracking ref is written even in
		// a checkout whose configured fetch is narrower than the trunk.
		const fetched = await exec("git", [
			"-C",
			treePath,
			...ONE_REF,
			"fetch",
			"-q",
			"--no-tags",
			"--",
			remote,
			`+${HEADS}${trunk}:refs/remotes/${remote}/${trunk}`,
		]);
		return fetched.code === 0 ? trunk : undefined;
	};
}
