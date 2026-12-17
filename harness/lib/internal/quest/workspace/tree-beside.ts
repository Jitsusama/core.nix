/**
 * A tree cut for a hypha under the name its ask gives, else the
 * hypha's own, else one beside that.
 *
 * `tree-add` names a tree for its hypha where the call names none,
 * so every session of one hypha asked for the same tree, and a
 * provider hands a hypha no tree that stands. The lanes of one hypha,
 * each asking for a tree of its own beside the lead's, were refused
 * in the provider's words «pick a different name», which nothing said
 * the call takes: 5 times in 5 sessions on one machine on 17 December
 * 2026. A session asking so is cut a tree named for the hypha and
 * for itself instead.
 *
 * Only once the provider has refused the hypha's own name, and only
 * where the hypha lists a tree of that provider's under that name on
 * this machine: what stands there is then known to be the hypha's
 * tree, where a folder nobody listed may be anybody's. And only for a
 * session that didn't add it, by this machine's record of who did
 * (`added-tree.ts`): the one that did has its tree, and is told how
 * to name another. A tree no record names, as one cut before those
 * records were kept, is read as another session's.
 */

import { realpathSync } from "node:fs";
import {
	ok,
	type QuestResult,
	refuse,
} from "../../../core/quest/verbs/shared.ts";
import type {
	CreateTreeInput,
	TreeHandle,
	TreeProvider,
} from "../../../core/tree/index.ts";
import { sessionAddress } from "../../../mesh/address.ts";
import type { QuestTree } from "../../../quest/types.ts";
import { type AddedTree, addedTreesRead } from "./added-tree.ts";
import { checkoutFolder, treesHere } from "./tree-place.ts";
import { addTreeToQuest, listTreesOnQuest } from "./trees.ts";

/** A hypha's ask for a tree. */
export interface TreeAsked {
	/** The folder of the hypha's record. */
	readonly questDir: string;
	/** The hypha's own name for a tree: its id in lower case. */
	readonly own: string;
	/** The name the ask gave, where it gave one. */
	readonly named: string | undefined;
	/** The asking session, where it has an id. */
	readonly session: string | undefined;
	/** The provider of the repository asked of, and what it is asked. */
	readonly provider: TreeProvider;
	readonly create: Omit<CreateTreeInput, "name">;
	/** Told each tree once it is cut and listed. */
	readonly added: (handle: TreeHandle) => void;
}

/**
 * Cut the tree `asked` for and list it on its hypha, answering where
 * it stands or why none was cut.
 */
export async function cutForHypha(asked: TreeAsked): Promise<QuestResult> {
	try {
		return await cut(asked, asked.named || asked.own);
	} catch (error) {
		const failed = `Tree create failed: ${said(error)}`;
		return asked.named ? refuse(failed) : cutBeside(asked, failed);
	}
}

/**
 * The answer to an ask that named no tree and was refused the hypha's
 * own name with `failed`: a tree cut beside the one the hypha lists
 * under that name, for a session that didn't add it; how a tree is
 * named, for any other; and `failed` alone where the hypha lists none.
 */
async function cutBeside(
	asked: TreeAsked,
	failed: string,
): Promise<QuestResult> {
	const listed = listTreesOnQuest(asked.questDir);
	const stands = listed.ok
		? standsFirst(listed.trees, asked.own, asked.provider.id, asked.session)
		: undefined;
	if (stands === undefined) return refuse(failed);
	const nameOne = `This hypha lists ${stands.first.path} under its own name here: work in a tree it lists, or pass \`name\` to cut another under a name of your own.`;
	if (stands.beside === undefined) return refuse(`${failed} ${nameOne}`);
	try {
		return await cut(
			asked,
			stands.beside,
			` This hypha's tree under its own name, ${stands.first.path}, isn't one this session added, so this one is cut beside it as ${stands.beside}; pass \`name\` to name a tree yourself.`,
		);
	} catch (error) {
		return refuse(`Tree create failed: ${said(error)} ${nameOne}`);
	}
}

/**
 * Cut a tree under `name` and list it on the hypha, answering where it
 * stands and `beside`, what is said of a tree cut beside another.
 * Throws what the provider does.
 */
async function cut(
	asked: TreeAsked,
	name: string,
	beside = "",
): Promise<QuestResult> {
	const handle = await asked.provider.create({ ...asked.create, name });
	const tree = {
		path: handle.path,
		branch: handle.branch,
		repoRoot: handle.repoRoot,
		providerId: handle.providerId,
		origin: "scaffolded" as const,
	};
	const result = addTreeToQuest(asked.questDir, tree);
	if (!result.ok) return refuse(result.reason);
	asked.added(handle);
	return ok(`Tree ready at ${handle.path}.${beside}`, { tree });
}

/** What a failed cut said. */
function said(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** What stands under a hypha's own name, and the tree to cut beside it. */
interface StandsFirst {
	/** The tree the hypha lists here under its own name. */
	readonly first: QuestTree;
	/**
	 * The name a tree beside it is cut under for the asking session;
	 * nothing where that session added the first, or has no id.
	 */
	readonly beside?: string;
}

/**
 * The tree among `trees` that `provider` cut on this machine under the
 * hypha's `own` name, with the name `session` is cut one beside it
 * under; nothing where the hypha lists no such tree.
 */
function standsFirst(
	trees: readonly QuestTree[],
	own: string,
	provider: string,
	session: string | undefined,
	added: readonly AddedTree[] = addedTreesRead(),
): StandsFirst | undefined {
	const first = treesHere(trees).find(
		(tree) => tree.providerId === provider && tree.branch === own,
	);
	if (first === undefined) return;
	const tag = session === undefined ? "" : tagOf(session);
	if (session === undefined || tag === "" || addedBy(first, session, added)) {
		return { first };
	}
	return { first, beside: `${own}-${tag}` };
}

/** A session's mesh address as a tree's name may hold it. */
function tagOf(session: string): string {
	return sessionAddress(session)
		.toLowerCase()
		.replace(/[^a-z0-9]/g, "");
}

/** Whether a record of this machine's says `session` added `tree`. */
function addedBy(
	tree: QuestTree,
	session: string,
	added: readonly AddedTree[],
): boolean {
	try {
		const folder = realpathSync(checkoutFolder(tree.path));
		return added.some(
			(record) => record.path === folder && record.sessions.includes(session),
		);
	} catch {
		// Its folder is gone or out of reach, so no record speaks of it.
		return false;
	}
}
