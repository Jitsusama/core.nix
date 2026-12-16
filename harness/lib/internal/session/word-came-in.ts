/**
 * Whether words a session quotes came in to it since a time: in a
 * line a person wrote, or in a peer's message.
 *
 * A cell's mission changes only on a new word from who asked for the
 * cell (extensions/quest-workflow/verbs/mission.ts), and a cell that
 * says so quotes the word. What it quotes is looked for here in what
 * its log holds from outside it, so its own reply, a tool's answer and
 * what the harness said under its header are none: a cell that had
 * moved past its mission wrote itself a reason, and the reason read
 * as well as a word would have.
 *
 * It finds that the words came in, and never who from: a peer that is
 * not the cell's asker is read as one. The quote is kept beside the
 * change it made (the quest's Journey), so whose word it was can be
 * read there after.
 */

import { zonedTimeOf } from "../../mesh/zoned-time.ts";
import { isRecord } from "../record.ts";
import { isPersonText, userTextOf } from "./driven.ts";

/** The custom type a peer's message is kept under in a session's log. */
const PEERS_MESSAGE = "mesh";

/** The marks a quote is wrapped in, which are none of its words. */
const QUOTE_MARKS =
	/^[\s"'`\u00ab\u00bb\u2018\u2019\u201c\u201d]+|[\s"'`\u00ab\u00bb\u2018\u2019\u201c\u201d]+$/gu;

/** `text` as it is compared: one blank for each run, in lower case. */
const plain = (text: string) => text.replace(/\s+/gu, " ").trim().toLowerCase();

/** What `content` says, whether pi kept it as a text or as parts. */
function textOf(content: unknown): string | undefined {
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return undefined;
	return content
		.map((part) =>
			isRecord(part) && typeof part.text === "string" ? part.text : "",
		)
		.join(" ");
}

/**
 * What `entry` holds that came in from outside the session: a line a
 * person wrote or a peer's message, or nothing.
 */
function cameIn(entry: unknown): string | undefined {
	const typed = userTextOf(entry);
	if (typed !== undefined) return isPersonText(typed) ? typed : undefined;
	if (!isRecord(entry) || entry.type !== "custom_message") return undefined;
	return entry.customType === PEERS_MESSAGE ? textOf(entry.content) : undefined;
}

/**
 * When `entry` was written, or nothing where its date can't be read:
 * pi has dated entries by a count of milliseconds and by an ISO time.
 */
function writtenAt(entry: unknown): number | undefined {
	const dated = isRecord(entry) ? entry.timestamp : undefined;
	const at =
		typeof dated === "number" ? dated : Date.parse(zonedTimeOf(dated) ?? "");
	return Number.isFinite(at) ? at : undefined;
}

/**
 * Whether `quote` reads word for word, whatever its spacing, case and
 * the quote marks around it, in something that came in to the session
 * whose log is `entries` after `since`, an ISO time. An entry with no
 * date that can be read is taken as said before it, and a quote of
 * nothing came in nowhere.
 */
export function wordCameIn(
	entries: readonly unknown[],
	since: string,
	quote: string,
): boolean {
	const wanted = plain(quote.replace(QUOTE_MARKS, ""));
	if (wanted === "") return false;
	const from = Date.parse(since);
	return entries.some((entry) => {
		const at = writtenAt(entry);
		if (at === undefined || !(at > from)) return false;
		const said = cameIn(entry);
		return said !== undefined && plain(said).includes(wanted);
	});
}
