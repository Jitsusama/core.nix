/**
 * The quest's own record of a tree an arrival laid on this machine.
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
 * So as each tree comes, the arrival lists it for this machine from
 * the record the quest keeps of it for another. It writes only where
 * the quest keeps such a record: a README is its quest's own sessions'
 * to write, while a done file lies where a fenced command can write
 * one, so by a done file's word alone the quest claims no folder. And
 * it writes only of a folder the arrival itself laid, at the place it
 * laid it. What the record says of how the tree came to the quest
 * goes along, since the tree is the same tree; the branch is the one
 * it arrived on, and a repository it names is kept only where that
 * stands on this machine.
 *
 * The same tree is known across machines by its place: the same path,
 * or the same path within a home, since homes are spelled by machine;
 * and a checkout that stands in the `src` of the folder the quest
 * names, as World lays one, is that folder's. An arrival names a tree
 * by its place under home, which on a room leads through a link into
 * the room's shared trees, so the place it really stands at is asked
 * first and the one it is named by after.
 *
 * What it leaves: the record of the machine the tree left stands as it
 * was, since this machine can't tell whether the folder still stands
 * there; a tree the quest lists on no machine, as one only a session's
 * work records held, is listed nowhere by this; and a quest whose
 * README isn't on this machine, as off a share, gets none.
 */

import { existsSync, readFileSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { oneLine } from "../../mesh/one-line.ts";
import type { QuestTree } from "../../quest/types.ts";
import { parseQuestFrontMatter } from "../quest/documents/frontmatter.ts";
import { treePlace } from "../quest/workspace/tree-place.ts";
import { addTreeToQuest } from "../quest/workspace/trees.ts";
import { messageOf } from "./message.ts";

/** A tree as an arrival says it came: where it stands, and on which branch. */
export interface Laid {
	readonly path: string;
	readonly branch: string;
}

/**
 * What became of the record: `listed` where this call wrote it,
 * `none` where there was none to write, and why where one was owed
 * and wasn't written.
 */
export type Listing = "listed" | "none" | { readonly unlisted: string };

/**
 * What is said of a tree `laid` whose record was owed and not written,
 * with what that costs and what mends it. Its why may hold a file's
 * own words, so it is said on one line.
 */
export function unlistedSaid(
	laid: Laid,
	listing: { readonly unlisted: string },
): string {
	return `${JSON.stringify(laid.path)} isn't listed as this machine's in its quest's record, so its quest reads it as another machine's and a carry of the quest's trees onward leaves it here; quest tree-adopt from within it lists it: ${oneLine(listing.unlisted)}`;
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

/**
 * Lists the tree `laid` in the README of the quest at `questDir` as
 * this machine's, from the last record the quest keeps of it for
 * another machine; answers what became of it. `home` is this
 * machine's, by which a path within another's is known.
 */
export function listArrived(
	questDir: string,
	laid: Laid,
	home: string = homedir(),
): Listing {
	const readme = join(questDir, "README.md");
	// A quest that isn't on this machine lists nothing here.
	if (!existsSync(readme)) return "none";
	try {
		const quest = parseQuestFrontMatter(readFileSync(readme, "utf8"));
		if (!quest) return { unlisted: `${readme} reads as no quest's README` };
		const record = recordFor(quest.frontMatter.trees ?? [], laid, home);
		if (record === undefined) return "none";
		const added = addTreeToQuest(questDir, record);
		if (!added.ok) return { unlisted: added.reason };
		return added.added ? "listed" : "none";
	} catch (error) {
		return { unlisted: messageOf(error) };
	}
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
	const { host: _left, branch: _stood, repoRoot, ...kept } = found.left;
	return {
		...kept,
		path: found.path,
		branch: laid.branch,
		...(repoRoot !== undefined && existsSync(repoRoot) ? { repoRoot } : {}),
	};
}
