/**
 * Every post a session makes in the person's name, said as one
 * landing a change and kept in the session's log.
 *
 * A review or a remark that lands is written to the machine's own
 * record (`lib/core/review/posting/posted.ts`), which nothing shows
 * the person. So it is said as a landing as well
 * (`lib/internal/session/landings.ts`), for whatever reads a
 * session's landings to show them: one landing a
 * change a session, named by the change with «posts» after it and
 * said again at each post, with the newest post as its words and how
 * many posts it stands for. It bears no `person` line, which asks
 * them to try something, and no `url`, which a merge says. An
 * approval past the list stays a landing of its own beside it
 * (`draft-approved.ts`), since taking it back hangs on that one.
 */

import type { Posted } from "../../../lib/core/review/posting/posted.ts";
import { isRecord } from "../../../lib/internal/record.ts";
import {
	isLanding,
	type Post,
	sayLanded,
} from "../../../lib/internal/session/landings.ts";
import { cutWhole, oneLine } from "../../../lib/mesh/one-line.ts";
import type { Says } from "./draft-approved.ts";

/** The session-log entry a post's landing is kept under. */
export const POSTED_ENTRY = "review-posted";

/** The most of a change's page or label a landing carries. */
const CHANGE_MOST = 300;

/** The most of an author's name a landing carries. */
const AUTHOR_MOST = 100;

/** The verdicts a landing says; any other is left out. */
const VERDICTS = ["comment", "request-changes", "approve"] as const;

/**
 * The landing's name for the posts on the change `label`: the whole
 * label, since a reader folds a session's landings by this name and
 * two changes of one number in two places would else read as one.
 */
function refOf(label: string): string {
	return `${oneLine(label)} posts`;
}

/** How many posts `branch` holds under the name `ref`. */
function postsIn(branch: readonly unknown[], ref: string): number {
	for (let at = branch.length - 1; at >= 0; at -= 1) {
		const entry = branch[at];
		if (
			isRecord(entry) &&
			entry.type === "custom" &&
			entry.customType === POSTED_ENTRY &&
			isLanding(entry.data) &&
			entry.data.ref === ref
		) {
			return entry.data.posted?.posts ?? 0;
		}
	}
	return 0;
}

/** The newest post in a line, as the landing's words. */
function words(post: Posted, verdict: Post["verdict"]): string {
	if (post.what === "remark") return `Remarked on ${post.change}`;
	if (verdict === "approve") return `Approved ${post.change}`;
	if (verdict === "request-changes") {
		return `Asked for changes on ${post.change}`;
	}
	return `Reviewed ${post.change}`;
}

/**
 * Say on pi's bus, and keep in the session's log, that `post` landed,
 * where anything of it did: the one landing its change has in this
 * session, said again with one more post counted, read from the
 * entries `branch` holds.
 */
export function sayPosted(
	pi: Says,
	branch: readonly unknown[],
	post: Posted,
): void {
	if (post.landed <= 0) return;
	const ref = refOf(post.change);
	const verdict = VERDICTS.find((one) => one === post.verdict);
	const author = post.author === undefined ? "" : oneLine(post.author);
	const landing = sayLanded(pi.events, {
		ref,
		what: words(post, verdict),
		posted: {
			kind: post.what,
			change: cutWhole(oneLine(post.url ?? post.change), CHANGE_MOST),
			...(author === "" ? {} : { author: cutWhole(author, AUTHOR_MOST) }),
			...(post.what === "review" && verdict !== undefined ? { verdict } : {}),
			on: post.on.by,
			posts: postsIn(branch, ref) + 1,
		},
	});
	try {
		pi.appendEntry(POSTED_ENTRY, landing);
	} catch {
		// A runtime a reload replaced has no log to write to: the landing
		// said beside it still shows the post.
	}
}
