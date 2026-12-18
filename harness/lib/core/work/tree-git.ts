/**
 * Asking git about one tree, as the commits, rebases, stacks and
 * carries do before they act.
 */

import type { Exec } from "../exec/index.ts";

/**
 * What a push is run with, before its `push`, so git says ids whole.
 *
 * Git sizes the table a push prints by finding a unique short id for
 * both ends of every ref the remote advertises, the push's own or not.
 * On a remote of over a million refs that is most of a minute, paid by
 * a push, a dry run and a delete alike. Asked for whole ids it looks
 * none up, and still says its table and its "Everything up-to-date",
 * which a quiet push would not. An argument of the one call: no
 * setting of the checkout's is written, though git hands it on to
 * each hook that call runs, whose own git then says whole ids too.
 *
 * The queue lets the dry run past the walks' turn by its exact words
 * (walk-steps.ts's `DRY_PUSH`), these among them: a word changed
 * here is changed there, and publish-check's case holds the two
 * together. A git older than 2.31 reads `no` as no number and ends
 * every such call; none that old is run here.
 */
export const WHOLE_IDS = ["-c", "core.abbrev=no"] as const;

/**
 * How a remote is asked what it holds of one ref: by protocol 2,
 * under which it answers with that ref alone where an older protocol
 * sends every ref it has, and stopping rather than waiting on a link
 * sending under a kilobyte a second for half a minute.
 */
export const ONE_REF = [
	"-c",
	"protocol.version=2",
	"-c",
	"http.lowSpeedLimit=1024",
	"-c",
	"http.lowSpeedTime=30",
] as const;

/**
 * Read one git value, scoped to the tree, or undefined when git fails
 * or says nothing.
 *
 * Every call is scoped with `-C`, because the exec seam has no working
 * directory of its own: an unscoped git call runs wherever the process
 * happens to sit and answers confidently about the wrong repository.
 */
export async function ask(
	exec: Exec,
	treePath: string,
	args: readonly string[],
): Promise<string | undefined> {
	const result = await exec("git", ["-C", treePath, ...args]);
	if (result.code !== 0) return undefined;
	const said = result.stdout.trim();
	return said === "" ? undefined : said;
}

/**
 * The trunk of `remote`, origin unless another is named, as a ref, or
 * nothing when the checkout has no trunk of that remote's to judge by.
 * A local trunk is not asked, since a commit on it may never have been
 * pushed.
 *
 * The remote's HEAD is taken only when it names one of the remote's own
 * branches and that branch is there: one left dangling by a rename, or
 * pointed at a local branch by hand, falls back to the remote's main
 * rather than judging by something that is not the remote's trunk.
 */
export async function remoteTrunk(
	exec: Exec,
	checkout: string,
	remote = "origin",
): Promise<string | undefined> {
	// Where the remote's own branches are tracked; trunk must be one of them.
	const refs = `refs/remotes/${remote}/`;
	const git = (...args: string[]) => exec("git", ["-C", checkout, ...args]);
	const there = async (ref: string) =>
		(await git("rev-parse", "--verify", "--quiet", `${ref}^{commit}`)).code ===
		0;
	const head = await git("symbolic-ref", "--quiet", `${refs}HEAD`);
	const named = head.code === 0 ? head.stdout.trim() : "";
	if (named.startsWith(refs) && named !== `${refs}HEAD` && (await there(named)))
		return named;
	const main = `${refs}main`;
	return (await there(main)) ? main : undefined;
}

/** Paths git reports as unmerged. */
export async function conflictedIn(
	exec: Exec,
	treePath: string,
): Promise<readonly string[]> {
	const said = await ask(exec, treePath, [
		"diff",
		"--name-only",
		"--diff-filter=U",
	]);
	return said === undefined ? [] : said.split("\n").filter((one) => one !== "");
}
