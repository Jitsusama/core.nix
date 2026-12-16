/**
 * Showing a review the posting gate holds for the person's say to
 * them, on a row they answer with a press.
 *
 * Until 16 December a session nobody was behind was told to tell its
 * orchestrator what it would post, and one held for a showing was told
 * to show the review itself: either way the person met the review, if
 * they met it, in a session's own words, and had to type to let it go.
 * Joel, 14 December, of a request he did not expect: "i should be
 * prompted before posting". So a publish the gate refuses for want of
 * their say ({@link HeldRow}) writes the draft out as a document and
 * asks the mesh to lay its row (lib/internal/session/held-review.ts),
 * and keeps what it showed in the session's log, which a press to
 * post is held to (lib/core/review/posting/shown.ts).
 *
 * One row stands for a change. The same review is not shown twice
 * while its row is fresh, so a session that tries the publish again
 * raises nothing; a draft that changed is shown again, in the place
 * of the one before.
 */

import { mkdir, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionToolContext } from "@earendil-works/pi-coding-agent";
import type { ReviewDraft } from "../../../lib/core/review/index.ts";
import {
	SHOWN_ENTRY,
	showingOf,
	shownIn,
} from "../../../lib/core/review/posting/shown.ts";
import { askShown } from "../../../lib/internal/session/held-review.ts";
import { writtenAt } from "../../../lib/internal/session/person-behind.ts";
import type { HeldRow } from "../posting.ts";
import type { Says } from "./draft-approved.ts";

/**
 * How long a showing stands for its row: a row with choices leaves
 * the person's list a day after they open it unanswered, so past a
 * day the same review is shown again.
 */
export const SHOWN_STANDS_MS = 24 * 60 * 60 * 1000;

/** The folder a shown review's document is written under. */
const SHOWN_FOLDER = "review-shown";

/** Whether `draft` holds anything a publish would send. */
function sends(draft: ReviewDraft["state"]): boolean {
	return (
		draft.items.length > 0 ||
		draft.verdict !== undefined ||
		(draft.summary ?? "") !== ""
	);
}

/** Write `draft` out as a document, and answer its absolute path. */
async function written(draft: ReviewDraft): Promise<string> {
	const folder = join(tmpdir(), SHOWN_FOLDER);
	await mkdir(folder, { recursive: true });
	const file = join(folder, `${draft.id}.md`);
	await writeFile(file, `${draft.render().markdown}\n`);
	return file;
}

/**
 * Show `draft`, a review of the change `label` that `row` says waits
 * on the person, on its row, and answer what its refusal then says.
 * Nothing where it could not be shown, or holds nothing to send:
 * the refusal's own words stand.
 */
export async function shownOnRow(
	pi: Says,
	row: HeldRow,
	label: string,
	draft: ReviewDraft,
	ctx: ExtensionToolContext,
	signal: AbortSignal | undefined,
): Promise<string | undefined> {
	if (!sends(draft.state)) return undefined;
	const showing = showingOf(row.change, draft.state);
	const stood = shownIn(ctx.sessionManager.getEntries(), row.change, writtenAt);
	// The same review on a fresh row is not shown twice, unless they
	// pressed to post and it could not be read as the one they pressed on.
	if (
		!row.pressed &&
		stood !== undefined &&
		Date.now() - stood.at < SHOWN_STANDS_MS &&
		JSON.stringify(stood.showing) === JSON.stringify(showing)
	) {
		return row.why;
	}
	const remarks = draft.state.items.filter(
		(item) => item.kind === "finding" || item.kind === "reply",
	).length;
	const shown = await askShown(
		pi.events,
		{
			change: row.change,
			label,
			author: row.author,
			file: await written(draft),
			...(draft.state.verdict === undefined
				? {}
				: { verdict: draft.state.verdict }),
			remarks,
			held: row.held,
		},
		ctx,
		signal,
	);
	if (!shown.laid) return undefined;
	pi.appendEntry(SHOWN_ENTRY, showing);
	return row.why;
}
