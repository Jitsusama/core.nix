/**
 * The ref a checkout keeps for a published branch on its remote: that
 * the remote's fetch brings the branch in, and that the ref says what
 * a push left there. `publish.ts` asks both around each push.
 */

import type { Exec } from "../exec/index.ts";
import { ask } from "./tree-git.ts";

/** Whether one fetch refspec brings a remote's ref in. */
export function refspecCovers(refspec: string, ref: string): boolean {
	const spec = refspec.trim().replace(/^\+/, "");
	// A negative refspec leaves refs out rather than bringing them in.
	if (spec.startsWith("^")) return false;
	const source = spec.split(":")[0] ?? "";
	const star = source.indexOf("*");
	if (star === -1) return source === ref;
	const before = source.slice(0, star);
	const after = source.slice(star + 1);
	return (
		ref.length >= before.length + after.length &&
		ref.startsWith(before) &&
		ref.endsWith(after)
	);
}

/**
 * Have the remote's fetch bring the branch in, when it does not yet.
 *
 * Git keeps a branch's tracking ref, resolves its upstream and works out
 * a lease only through the remote's fetch refspec. A checkout whose fetch
 * is narrowed to a few branches, as a large repository's often is, left a
 * published branch with none of the three, so every later lease was
 * refused as stale, saying the remote had moved when nothing had. This
 * is what `git remote set-branches --add` is for, and it adds one branch,
 * the one being published, so the checkout stays narrow.
 */
export async function fetchesBranch(
	exec: Exec,
	treePath: string,
	remote: string,
	branch: string,
): Promise<void> {
	const listed = await exec("git", [
		"-C",
		treePath,
		"config",
		"--get-all",
		`remote.${remote}.fetch`,
	]);
	const refspecs = listed.code === 0 ? listed.stdout.split("\n") : [];
	const ref = `refs/heads/${branch}`;
	if (refspecs.some((refspec) => refspecCovers(refspec, ref))) return;
	await exec("git", [
		"-C",
		treePath,
		"remote",
		"set-branches",
		"--add",
		remote,
		branch,
	]);
}

/**
 * Record what the remote now holds of a branch, as its tracking ref.
 *
 * A push writes it where the fetch covers the branch, but a push that
 * found the remote already there writes nothing, and a branch whose
 * fetch was only just added then had no tracking ref until the next
 * fetch. After a push that succeeded the remote holds exactly what was
 * pushed, so this writes no guess.
 */
export async function recordRemote(
	exec: Exec,
	treePath: string,
	remote: string,
	branch: string,
	pushed: string | undefined,
): Promise<void> {
	if (pushed === undefined) return;
	const ref = `refs/remotes/${remote}/${branch}`;
	const recorded = await ask(exec, treePath, [
		"rev-parse",
		"--verify",
		"-q",
		ref,
	]);
	if (recorded === pushed) return;
	await exec("git", ["-C", treePath, "update-ref", ref, pushed]);
}
