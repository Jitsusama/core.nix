/**
 * The quest's own record of the trees an arrival brought to this
 * machine.
 *
 * A quest's README lists each of its trees for the machine it was cut
 * or adopted on, and every verb that acts on a tree acts only on this
 * machine's (../quest/workspace/tree-place.ts). A carry moved the
 * folder and never the record, so a tree that arrived stood under the
 * record of the machine it left: the quest's claim skipped it, a
 * session standing in it found no quest, tree-release and tree-expand
 * refused it, and its next carry, which takes the trees the quest
 * lists here (quest-trees-along.ts), left it behind.
 *
 * So once its trees have come, the arrival lists each for this
 * machine from the record the quest keeps of it for another, in one
 * write under the quest's lock, which reads the record it copies and
 * writes the copy with no other writer between. It writes only where
 * the quest keeps such a record: a README is its quest's own sessions'
 * to write, while a done file lies where a fenced command can write
 * one, so by a done file's word alone the quest claims no folder.
 *
 * What it writes is what adopting the tree here would: the tree as
 * `adopted`, whatever the machine it left made it as. This machine's
 * quest tool made no folder of it, the arrival may have fetched into
 * one that stood here before, and the provider that made it elsewhere
 * is not the one that would unmake what an arrival made. So no
 * provider prunes it when the quest ends; a carried tree goes then
 * by the work tool's record of it, where nothing in it would be lost
 * (../quest/workspace/carried-here.ts), and this record goes with it.
 * The provider and zones the record names go
 * along as what is known of the tree, the branch is the one it
 * arrived on, and a repository is named only where it stands here.
 * No alias is added for the branch: its name is a done file's word.
 *
 * The same tree is known across machines by its place: the same path,
 * or the same path within a home, since homes are spelled by machine;
 * and a checkout that stands in the `src` of the folder the quest
 * names, as a heavy checkout lays one, is that folder's. An arrival names a tree
 * by its place under home, which on a room leads through a link into
 * the room's shared trees, so the place it really stands at is asked
 * first and the one it is named by after.
 *
 * What it leaves: the record of the machine the tree left stands as it
 * was, since this machine can't tell whether the folder still stands
 * there; a tree the quest lists on no other machine, as one only a
 * session's work records held or one whose record names no machine,
 * is listed nowhere by this, and nothing tells that from a tree whose
 * place the matching missed; and a quest whose README isn't on this
 * machine when its trees have come, as off a share, gets none and is
 * not tried again. A README two machines change at once is the
 * share's to settle, as for any write of a tree.
 */

import { existsSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import type { QuestTree } from "../../quest/types.ts";
import { mutateQuestFrontMatter } from "../quest/fields/mutate.ts";
import { placedHere, treePlace } from "../quest/workspace/tree-place.ts";
import { messageOf } from "./message.ts";

/** A tree as an arrival says it came: where it stands, and on which branch. */
export interface Laid {
	readonly path: string;
	readonly branch: string;
}

/** What became of the records an arrival owed its quest. */
export interface Listings {
	/** Each tree this call listed, by the folder the quest names. */
	readonly listed: readonly string[];
	/**
	 * Why nothing was written where something may have been owed, and
	 * the trees it may have been owed for: those found owed, or every
	 * tree that came where the README couldn't be read to tell.
	 */
	readonly unlisted?: { readonly why: string; readonly of: readonly string[] };
}

/**
 * What is said of trees whose records may be owed and weren't
 * written, with what that costs and what mends it. Its why may hold
 * a file's own words, so it is said on one line.
 */
export function unlistedSaid(unlisted: Required<Listings>["unlisted"]): string {
	const of = unlisted.of.map((path) => JSON.stringify(path)).join(", ");
	return `its hypha's record wasn't written for ${of}, so each the hypha lists on another machine reads as that machine's still and a carry of the hypha's trees onward leaves it here; hypha tree-adopt with its folder as cwd lists one, forced where it is a clone: ${oneLine(unlisted.why)}`;
}

/** A home as machines spell one, before what lies within it. */
const HOME = /^\/(?:home|Users|var\/home)\/[^/]+(?=\/)/;

/** `path` with a home it lies in, this machine's `home` or another's, as `~`. */
function withinHome(path: string, home: string): string {
	return path.startsWith(`${home}/`)
		? `~${path.slice(home.length)}`
		: path.replace(HOME, "~");
}

/**
 * The folder on this machine the quest's record at `listed` names,
 * where the tree laid at `path` is that record's: `path` itself, or
 * the folder its `src` is.
 */
function namedHere(
	listed: string,
	path: string,
	home: string,
): string | undefined {
	const named = withinHome(listed, home);
	if (named === withinHome(path, home)) return path;
	return named === withinHome(dirname(path), home) && path.endsWith("/src")
		? dirname(path)
		: undefined;
}

/** Where `path` really stands, or `path` itself where that can't be asked. */
function realOf(path: string): string {
	try {
		return realpathSync(path);
	} catch {
		// A folder gone or shut since it was laid: it is known as named.
		return path;
	}
}

/**
 * Lists each tree of `laid` in the README of the quest at `questDir`
 * as this machine's, from the last record the quest keeps of it for
 * another machine; answers what became of them. `home` is this
 * machine's, by which a path within another's is known.
 */
export function listArrived(
	questDir: string,
	laid: readonly Laid[],
	home: string = homedir(),
): Listings {
	// A quest that isn't on this machine lists nothing here.
	if (laid.length === 0 || !existsSync(join(questDir, "README.md"))) {
		return { listed: [] };
	}
	const owed: string[] = [];
	const unwritten = (why: string): Listings => ({
		listed: [],
		unlisted: { why, of: owed.length > 0 ? owed : laid.map((l) => l.path) },
	});
	try {
		const outcome = mutateQuestFrontMatter(
			questDir,
			(quest) => {
				const trees = [...(quest.trees ?? [])];
				for (const one of laid) {
					const record = recordFor(trees, one, home);
					if (record === undefined) continue;
					trees.push(record);
					owed.push(record.path);
				}
				return owed.length === 0 ? undefined : { ...quest, trees };
			},
			{ op: "tree-arrive" },
		);
		return outcome.ok ? { listed: owed } : unwritten(outcome.guidance);
	} catch (error) {
		return unwritten(messageOf(error));
	}
}

/**
 * The record to write for the tree `laid`: none where the quest lists
 * it on this machine already, or on no other.
 */
function recordFor(
	trees: readonly QuestTree[],
	laid: Laid,
	home: string,
): QuestTree | undefined {
	const stands = realOf(laid.path);
	let found: { readonly left: QuestTree; readonly path: string } | undefined;
	for (const tree of trees) {
		const path =
			namedHere(tree.path, stands, home) ??
			namedHere(tree.path, laid.path, home);
		if (path === undefined) continue;
		const place = treePlace(tree);
		if (place === "here") return undefined;
		if (place === "elsewhere") found = { left: tree, path };
	}
	if (found === undefined) return undefined;
	const { host: _left, branch: _stood, repoRoot, ...known } = found.left;
	const root = repoRoot?.replace(HOME, home);
	return placedHere({
		...known,
		path: found.path,
		branch: laid.branch,
		origin: "adopted",
		...(root !== undefined && existsSync(root) ? { repoRoot: root } : {}),
	});
}
