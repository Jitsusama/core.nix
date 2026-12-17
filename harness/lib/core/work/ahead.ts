/**
 * What a halted replay still has ahead of it that may halt the same way.
 *
 * Git replays a commit at a time, so a branch whose commits each change a
 * file the base changed too halts once for each of them. On 16 December a
 * branch of several commits, replayed onto a main that had gained about
 * 250, halted five times over a list both had added to, and each halt
 * read as the last: nothing said that more commits were to come, or that
 * they changed the same file. Its writer learned the count by meeting
 * it, and squashed the branch after the fact to stop it.
 *
 * So a halt names the commits still to replay that change a path now in
 * conflict. Which of them will halt can't be known before the conflict
 * in hand is settled, since each is merged against what that settling
 * leaves; that they change the same file is what git can say now, and it
 * is enough to choose between settling each in turn and abandoning to
 * replay the branch another way.
 */

import { isAbsolute, join } from "node:path";
import type { Exec } from "../exec/index.ts";
import { readPlain } from "./plain-file.ts";
import { ask } from "./tree-git.ts";

/** A commit still to replay, as a halt names it. */
interface AheadCommit {
	/** Its short name, as git abbreviates it. */
	readonly commit: string;
	readonly subject: string;
}

/** What is still to replay after the commit a replay halted on. */
export interface Ahead {
	/** How many commits are still to replay. */
	readonly left: number;
	/** Those of them that change a path now in conflict, in replay order. */
	readonly again: readonly AheadCommit[];
}

/** The most of git's list of what is still to replay that is read. */
const TODO_LIMIT = 4 * 1024 * 1024;

/** How many commits git is asked about in one call, to keep its arguments short. */
const ASKED_AT_ONCE = 200;

/** A commit git has still to pick, as it writes one in its list. */
const PICK = /^(?:pick|p)[ \t]+([0-9a-f]{7,64})(?:[ \t]|$)/;

/** The commits git has still to pick in the replay under way, in order. */
async function stillToPick(exec: Exec, treePath: string): Promise<string[]> {
	const said = await ask(exec, treePath, [
		"rev-parse",
		"--git-path",
		"rebase-merge/git-rebase-todo",
	]);
	if (said === undefined) return [];
	const todo = readPlain(
		isAbsolute(said) ? said : join(treePath, said),
		TODO_LIMIT,
	);
	if (todo === undefined) return [];
	return todo.split("\n").flatMap((line) => {
		const commit = PICK.exec(line)?.[1];
		return commit === undefined ? [] : [commit];
	});
}

/**
 * What the replay halted in `treePath` has still to replay that changes one
 * of the `conflicted` paths, given from the top of the tree as git names
 * them. Undefined when no commit ahead changes one, when nothing is
 * conflicted, or when git won't say: a halt is never failed over it.
 */
export async function aheadOf(
	exec: Exec,
	treePath: string,
	conflicted: readonly string[],
): Promise<Ahead | undefined> {
	if (conflicted.length === 0) return undefined;
	const picks = await stillToPick(exec, treePath);
	const again: AheadCommit[] = [];
	for (let from = 0; from < picks.length; from += ASKED_AT_ONCE) {
		// Each commit is judged against its own parent and none is walked
		// from, so only those that change a path are said, in the order asked.
		// A signature's lines, where the person's config shows them, would
		// stand among the commits'.
		const said = await exec("git", [
			"-C",
			treePath,
			"log",
			"--no-walk=unsorted",
			"--no-show-signature",
			"--format=%h%x09%s",
			...picks.slice(from, from + ASKED_AT_ONCE),
			"--",
			...conflicted.map((path) => `:(top,literal)${path}`),
		]);
		if (said.code !== 0) return undefined;
		for (const line of said.stdout.split("\n")) {
			const tab = line.indexOf("\t");
			if (tab < 0) continue;
			again.push({
				commit: line.slice(0, tab),
				subject: line.slice(tab + 1),
			});
		}
	}
	return again.length === 0 ? undefined : { left: picks.length, again };
}
