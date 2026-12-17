/**
 * What a resume stages before it asks git to continue, and what it
 * answers when git won't.
 *
 * Git continues a halted replay only from an index that matches the
 * tree: every clash added, and no tracked file left changed beside it.
 * The work tools give no way to stage, so resume does both. A clashed
 * file is staged once it is plainly settled (`settledIn`). A tracked
 * file that never clashed is staged when it changed while the replay
 * stood halted (`takeEdits`): settling a clash often takes an edit
 * elsewhere, as a name the base replaced, and git starts a replay only
 * from a clean tree, so such a change was made to settle it. Left
 * unstaged, git refused on stdout alone, and resume answered with a bare
 * exit code, five times in four sessions in one day.
 *
 * An untracked file is never staged: nothing says it belongs to the
 * commit. Git refuses for one only where a commit still to replay writes
 * the same path, and then the answer names it (`inTheWay`). Whatever git
 * refuses for, its own words are passed on from both streams (`gitSaid`).
 */

import type { Exec, ExecResult } from "../exec/index.ts";
import { pathInTree, readPlainAll } from "./plain-file.ts";
import { ask, conflictedIn } from "./tree-git.ts";

/** A conflict marker git writes at the start of a line; `=======` alone is a heading underline too. */
const MARKER = /^(?:<{7}|>{7}|\|{7})(?:[ \t]|$)/m;

/** How far into a file git looks for a NUL to call it binary. */
const BINARY_SNIFF = 8000;

/** These paths as git reads them from any folder of the tree, no glob among them. */
const literal = (paths: readonly string[]) =>
	paths.map((path) => `:(top,literal)${path}`);

/** What git said as it failed, both streams, or its exit code when it said nothing. */
export function gitSaid(result: ExecResult, what: string): string {
	const said = [result.stderr.trim(), result.stdout.trim()]
		.filter((stream) => stream !== "")
		.join("\n");
	return said || `${what} exited ${result.code}`;
}

/**
 * Which of these unmerged paths are plainly settled in the working tree.
 *
 * Plainly means a text file both sides changed, which is the one conflict
 * git writes markers into, with every marker gone. Anything else has no
 * marker to remove, so its file says nothing about whether anyone settled
 * it: a binary file holds one side's bytes untouched, and when one side
 * deleted or added the file, what is left is one side's version as git
 * left it. Staging any of those would choose a side nobody chose. A file
 * removed from the tree is left too, since removing it is a choice to
 * make with git rather than one to read off the disk.
 */
async function settledIn(
	exec: Exec,
	treePath: string,
	conflicted: readonly string[],
): Promise<readonly string[]> {
	if (conflicted.length === 0) return [];
	const top = await ask(exec, treePath, ["rev-parse", "--show-toplevel"]);
	const listed = await exec("git", [
		"-C",
		treePath,
		"ls-files",
		"-u",
		"-z",
		"--full-name",
		"--",
		":(top)",
	]);
	if (top === undefined || listed.code !== 0) return [];

	// Each entry is `mode object stage\tpath`; stages 2 and 3 are the two sides.
	const sides = new Map<string, Set<string>>();
	for (const entry of listed.stdout.split("\0")) {
		const tab = entry.indexOf("\t");
		if (tab < 0) continue;
		const stage = entry.slice(0, tab).split(" ")[2] ?? "";
		const path = entry.slice(tab + 1);
		sides.set(path, (sides.get(path) ?? new Set()).add(stage));
	}

	return conflicted.filter((path) => {
		const stages = sides.get(path);
		if (!stages?.has("2") || !stages.has("3")) return false;
		// A link or a fifo at a conflicted path, or a link at a folder on
		// the way to it, is never settled by reading it: a link would read
		// outside the tree, a fifo hold the replay.
		const at = pathInTree(top, path);
		if (at === undefined) return false;
		const content = readPlainAll(at);
		if (content === undefined) return false;
		if (content.subarray(0, BINARY_SNIFF).includes(0)) return false;
		return !MARKER.test(content.toString("utf8"));
	});
}

/**
 * Stage each clashed file that is plainly settled, and answer the paths
 * still unmerged after it, or why git wouldn't stage them.
 */
export async function stageSettled(
	exec: Exec,
	treePath: string,
): Promise<{ left: readonly string[] } | { refused: string }> {
	const conflicted = await conflictedIn(exec, treePath);
	const plain = await settledIn(exec, treePath, conflicted);
	if (plain.length === 0) return { left: conflicted };
	const added = await exec("git", [
		"-C",
		treePath,
		"add",
		"--",
		...literal(plain),
	]);
	if (added.code !== 0) return { refused: gitSaid(added, "git add") };
	return { left: await conflictedIn(exec, treePath) };
}

/**
 * Stage every tracked file changed in the tree and answer which, for a
 * halt with nothing left unmerged. A removed file is staged as removed.
 * Submodules are left as they are, since git continues past them, and
 * so is every untracked file.
 */
export async function takeEdits(
	exec: Exec,
	treePath: string,
): Promise<{ taken: readonly string[] } | { refused: string }> {
	const listed = await exec("git", [
		"-C",
		treePath,
		"diff",
		"--name-only",
		"-z",
		"--no-relative",
		"--ignore-submodules",
		"--diff-filter=u",
	]);
	// Unlisted, git says the same of them itself when asked to continue.
	if (listed.code !== 0) return { taken: [] };
	const taken = listed.stdout.split("\0").filter((path) => path !== "");
	if (taken.length === 0) return { taken };
	const added = await exec("git", [
		"-C",
		treePath,
		"add",
		"--",
		...literal(taken),
	]);
	return added.code === 0 ? { taken } : { refused: gitSaid(added, "git add") };
}

/** What a refusal says of the files a resume staged before git refused. */
export function stagedLine(taken: readonly string[]): string {
	return `Staged beside the settled files, as changed while the replay stood halted: ${taken.join(", ")}.`;
}

/**
 * The untracked files git refused to continue for, said with what to do,
 * or nothing when it refused for something else. Git names each on a
 * line of its own behind a tab, in whatever language it speaks, so its
 * words are searched for paths and git is asked which are untracked.
 * It says to move them, never to remove them: an untracked file is work
 * nothing brings back.
 */
export async function inTheWay(
	exec: Exec,
	treePath: string,
	said: string,
): Promise<string | undefined> {
	const named = said
		.split("\n")
		.filter((line) => line.startsWith("\t"))
		.map((line) => line.slice(1).trimEnd())
		.filter((path) => path !== "");
	if (named.length === 0) return undefined;
	const listed = await exec("git", [
		"-C",
		treePath,
		"ls-files",
		"--others",
		"--exclude-standard",
		"-z",
		"--full-name",
		"--",
		...literal(named),
	]);
	if (listed.code !== 0) return undefined;
	const untracked = listed.stdout.split("\0").filter((path) => path !== "");
	if (untracked.length === 0) return undefined;
	const them = untracked.length === 1 ? "it" : "them";
	return `Untracked and in the way of a commit still to replay: ${untracked.join(", ")}. Move ${them} aside, then resume.`;
}
