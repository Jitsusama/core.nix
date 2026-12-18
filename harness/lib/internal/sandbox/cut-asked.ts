/**
 * What the work tool asks before it cuts a tree: whether pi's git
 * would run in the tree once it stands.
 *
 * pi's git runs in a tree among the work tool's only where the
 * sandbox keeps its repository's settings and hooks read-only, or a
 * cloud machine's layout accepts the repository (`tree-git.ts`). That
 * was asked only of a tree already cut: a session named a large
 * repository's bare store as the checkout, a whole tree of 50 GB was
 * checked out, the commit was refused in it, and its release could
 * only set it aside whole. So the same question is asked here of the
 * checkout a cut names, before git fetches or checks anything out,
 * and a no is said with the way that works on that machine and fence.
 *
 * Only that one refusal is answered ahead. A checkout whose git can't
 * be found from its files, or is laid out as git itself would refuse,
 * is left to the cut, which says what git finds.
 */

import { guardsGitFolder } from "../fence/fence.ts";
import { thisMachine } from "../machine/machine.ts";
import { roomLayout } from "../room/layout.ts";
import {
	doorFor,
	foundGit,
	type GitRules,
	real,
	repositoryOf,
	roomAccepts,
	treeGit,
	whatToDo,
	within,
} from "./tree-git.ts";

/** A cut as it is asked: from which checkout, to where, and of what kind. */
export interface CutAsked {
	/** The checkout the tree would be cut from. */
	readonly checkout: string;
	/** Where the tree would stand. */
	readonly path: string;
	readonly intent: "worktree" | "snapshot";
}

/**
 * The git folder of the repository `checkout` answers to, read from
 * its files as pi's git guard reads them, or nothing where they name
 * none a tree could be cut from.
 */
function repositoryGit(checkout: string, home: string): string | undefined {
	const found = foundGit(checkout);
	if (found.kind === "repository") return found.git;
	return found.kind === "tree" ? treeGit(found.top, home)?.common : undefined;
}

/** The verb that cuts a tree outside the work tool's folder, and what it does there. */
function byTheHypha(asked: CutAsked, door: string): string {
	const cut = door === "" ? "Cut" : `${door}Else cut`;
	const verb = `with \`hypha tree-add\`, its cwd ${asked.checkout}: that verb cuts with the tree provider registered for that checkout, outside the work tool's folder, where pi's git holds this session to no such rule`;
	return asked.intent === "snapshot"
		? `${cut} a tree ${verb}, and check the commit out in it, detached.`
		: `${cut} it ${verb}, and records the tree on the hypha, so \`work branch\`, \`work record\` and \`work push\` take it by its path.`;
}

/**
 * Why no tree is cut as `asked` on `machine`, or nothing where pi's
 * git would run in it: what `gitRun` answers for a worktree of an
 * unkept repository, asked before the tree is there. It ends on the
 * way that works: for a session whose commands are sandboxed, a
 * checkout the fence keeps; for one with no sandbox, refused only for
 * where the work tool cuts, the hypha's own verb from that checkout.
 */
export function cutRefused(
	asked: CutAsked,
	rules: GitRules,
	machine: string = thisMachine(),
): string | undefined {
	if (!(rules.fenced || within(asked.path, rules.trees))) return undefined;
	const common = repositoryGit(asked.checkout, rules.home);
	if (common === undefined) return undefined;
	const top = repositoryOf(common);
	if (
		guardsGitFolder(real(common), rules.home, rules.disk) ||
		roomAccepts(top, rules.room ?? roomLayout())
	) {
		return undefined;
	}
	const opening = `On ${machine}, no tree is cut from ${asked.checkout}: the sandbox doesn't keep its settings and hooks read-only`;
	const door = doorFor(top, rules.home);
	return rules.fenced
		? `${opening}, so a sandboxed command could have set what git runs there, and pi runs git outside the sandbox. Nothing is checked out. ${door}${whatToDo(real(common), rules.home)}`
		: `${opening}, and the work tool cuts its trees in ${rules.trees}, which any session's sandboxed commands write, so pi's git would not run in the tree, and \`work record\`, \`work status\` and \`work push\` would each be refused there. Nothing is checked out. ${byTheHypha(asked, door)}`;
}
