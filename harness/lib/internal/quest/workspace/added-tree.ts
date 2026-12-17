/**
 * A tree a hypha added, written down in the work tool's records for
 * the session that added it.
 *
 * A hypha's README lists its trees, and a README says nothing of who
 * works in one. A carry takes the trees the records name its session
 * on, and of those its hypha lists, only one whose record names
 * sessions that all left
 * (`harness/lib/internal/carry/quest-trees-along.ts`): so a tree only
 * the README lists stays behind when the session that asked for it
 * is carried, with what is committed in it since. The record is what
 * says whose it is, to the carry and to everything else that reads
 * one.
 *
 * What the record changes besides. The tree is judged as the
 * session's own by the room its carry goes to: one that room refuses
 * keeps the session here, running, where a hypha's tree it refused
 * was left behind and the carry went. The fence grants a session the
 * trees the records name it on, off a room always and on a room only
 * below its own trees folder
 * (`harness/lib/internal/sandbox/sandbox-trees.ts`), so a fenced
 * session writes in the tree it added; its presence names the tree
 * among what it holds. The record says the hypha cut the
 * tree ({@link ADDED}), which no broker loads, so no sweep and no
 * release of the work tool's takes it: the hypha gives it back
 * (`hypha tree-release`, or its end). It names the session and no
 * process, as an arrival's does, since a hypha's tree is held for as
 * long as its hypha lists it, by whichever pi runs the session: so
 * the work tool never takes it for the one worktree a call that names
 * none means.
 *
 * A record that names the folder already, as where a tree was given
 * back and one cut at its place again, keeps its key and gains the
 * session. It is filed under a name made of its place, never one the
 * broker would file a tree of its own by
 * (`harness/lib/internal/carry/arrival-holds.ts`).
 */

import { homedir } from "node:os";
import type { QuestResult } from "../../../core/quest/verbs/shared.ts";
import type { HeldTree } from "../../../core/work/broker.ts";
import { createTreeMemory } from "../../../core/work/memory.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { keyOf, NO_PROCESS } from "../../carry/arrival-holds.ts";
import { messageOf } from "../../carry/message.ts";
import { ADDED, treeRecordDir } from "../../work-records.ts";

/** Where an added tree is written down. */
export interface AddedPlaces {
	/** The folder of the work broker's records. */
	readonly records: string;
	readonly home: string;
}

/**
 * A `tree-add` answer with its tree written down for `session`, and
 * what a carry does with the tree said after it where it couldn't
 * be. A refusal is answered as it was, and so is an answer to a
 * session with no id, which nothing carries.
 */
export async function withAddedHeld(
	result: QuestResult,
	session: string | undefined,
	places?: AddedPlaces,
): Promise<QuestResult> {
	if (!result.ok || session === undefined) return result;
	const tree = result.details?.tree;
	const path =
		typeof tree === "object" && tree !== null && "path" in tree
			? tree.path
			: undefined;
	if (typeof path !== "string") return result;
	const unheld = await holdAddedTree(path, session, places);
	return unheld === undefined
		? result
		: { ...result, message: `${result.message}\n\n${unheld}` };
}

/**
 * Write the tree a hypha added at `path` down as held by `session`.
 * Answers nothing once the records name the session on it, and else
 * what a carry then does with the tree, and why.
 */
export async function holdAddedTree(
	path: string,
	session: string,
	places: AddedPlaces = { records: treeRecordDir(), home: homedir() },
): Promise<string | undefined> {
	try {
		const memory = createTreeMemory(places.records, {
			sessions: () => [session],
		});
		const found = memory.recall().find((tree) => tree.path === path);
		if (found?.sessions?.includes(session)) return undefined;
		const held: HeldTree = found ?? {
			identity: { key: keyOf(path, places.home, ADDED), shareable: false },
			path,
			providerId: ADDED,
		};
		await memory.rememberHeldByUs(held, NO_PROCESS);
		return undefined;
	} catch (error) {
		return `A carry of this session leaves this tree here: the work tool's records couldn't be written to say the session holds it (${oneLine(messageOf(error))}). Push what is committed in it before the session is carried.`;
	}
}
