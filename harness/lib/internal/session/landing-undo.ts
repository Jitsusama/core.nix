/**
 * What undoes a merged change, said with its landing.
 *
 * A session takes a step it can undo without asking and tells its
 * person after (Joel's notices page, 15 December: "A merge it can
 * revert goes ahead, and you're told afterwards"). Told after is only
 * worth its name when what undoes the step is told with it, and the
 * commit to revert doesn't exist until the merge is made, so no
 * session can be asked for it beforehand: it is worked out here, from
 * the commit the merge made and how the host made it.
 */

/**
 * How a host put a change onto its base: a commit of two parents, one
 * commit of the whole change, or the change's own commits again.
 */
export type MergeHow = "merge" | "squash" | "rebase";

/** What is known of a merge once it is made. */
export interface Merged {
	/** The commit it landed as, when its host named one. */
	readonly commit?: string | undefined;
	/** The branch it landed on, when its host named one. */
	readonly onto?: string | undefined;
	/** How its host put it there, when that can be told. */
	readonly how?: MergeHow | undefined;
}

/**
 * The line that undoes `merged`, or nothing where its host named no
 * commit. A merge commit is reverted against its first parent and a
 * squash as the one commit it is, each as the command to type. A
 * rebase lands several commits, of which the host names the last, and
 * a merge whose making can't be told may be any of the three, so
 * those are said in words rather than as a command that may revert
 * the wrong thing.
 */
export function undoOf(merged: Merged): string | undefined {
	const commit = merged.commit?.trim();
	if (!commit) return undefined;
	if (merged.how === "merge") return `git revert -m 1 ${commit}`;
	if (merged.how === "squash") return `git revert ${commit}`;
	const onto = merged.onto?.trim();
	const where = onto ? ` onto ${onto}` : "";
	return merged.how === "rebase"
		? `revert the commits it brought${where}, the last of them ${commit}`
		: `revert ${commit}${onto ? ` on ${onto}` : ""}, with -m 1 where it is a merge commit`;
}
