/**
 * What a cell's record says of its work in prose, for a need to be
 * routed by (need-route.ts): its session's name and the repository it
 * names, and never the folder its session runs in.
 *
 * A cell's title is its window's, which pi composes of its mark, the
 * session's name and the base name of the folder it runs in
 * (presence.ts). Routing read the whole of it, so the folder counted
 * as a word of the cell's work. On 17 December 2026 the node listed
 * 473 cells and 207 of them held `worker`, the home folder a session
 * on a worker machine starts in, and others a tree's folder named for
 * a hypha: a need saying worker and one more word found a cell by two
 * words where it worked on one, which no rule on a fit of one word
 * (need-one-word.ts) sees.
 *
 * A record says the repository its folder is a checkout of in `repo`,
 * where it is one. A node's stub of a cell on another machine carries
 * no `repo` today, so such a cell draws no need by its repository's
 * name unless a subject of its hypha says it.
 */

import { titleWork, windowTitle } from "./presence.ts";

/**
 * The session's name in a window `title`, with pi's mark and the
 * folder taken off; nothing for a session with no name, whose title
 * is the mark and the folder alone. A title that is no window's is
 * its own name, whole.
 */
function nameIn(title: string): string {
	const work = titleWork(title);
	return title === windowTitle(undefined, work) ? "" : work;
}

/**
 * The prose a record's `title` and `repo` say of a cell's work, each
 * as the node listed it and read only where it is text.
 */
export function workSaid(title: unknown, repo: unknown): string {
	return [typeof title === "string" ? nameIn(title) : undefined, repo]
		.filter((one) => typeof one === "string")
		.join(" ");
}
