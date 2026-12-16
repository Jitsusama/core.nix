/**
 * Who said words a session quotes, where they came in to it since a
 * time: the person, in a line they wrote, or a peer, in a message.
 *
 * A cell's mission changes only on a new word from who asked for the
 * cell (extensions/quest-workflow/verbs/mission.ts), and a cell that
 * says so quotes the word. What it quotes is looked for here in what
 * its log holds from outside it, so its own reply, a tool's answer and
 * what the harness said are none: a cell that had moved past its
 * mission wrote itself a reason, and the reason read as well as a word
 * would have. A peer's message is read from the messages its delivery
 * keeps, never from the text the session was shown, which holds the
 * harness's sentences about them, other peers' work at a glance and
 * the session's own words said back to it.
 *
 * It answers who said them and never whether that is who asked for
 * the cell, and nothing is held on its answer: a word really said can
 * lie outside what it reads (before a log rolled, to the quest's other
 * session, in an answer to a tool), so a cell that quotes one is not
 * told nobody said it. What it finds is kept beside the change (the
 * quest's Journey), where a word it found reads apart from one it did
 * not.
 */

import { RESUMED_TEXT } from "../../mesh/steer.ts";
import { zonedTimeOf } from "../../mesh/zoned-time.ts";
import { isOwnWordsAsk } from "../quest/sessions/necromass.ts";
import { isRecord } from "../record.ts";
import { isPersonText, userTextOf } from "./driven.ts";

/** The custom type a delivery of peers' messages is kept under in a session's log. */
const PEERS_MESSAGES = "mesh";

/** Who a line the person wrote is from, as the answer names them. */
export const THE_PERSON = "the person";

/**
 * The fewest words a quote is looked for with. One or two read in
 * most of what anybody says, so finding them says nothing of a word.
 */
export const QUOTE_FEWEST_WORDS = 3;

/** The marks a quote is wrapped in, which are none of its words. */
const QUOTE_MARKS =
	/^[\s"'`\u00ab\u00bb\u2018\u2019\u201c\u201d]+|[\s"'`\u00ab\u00bb\u2018\u2019\u201c\u201d]+$/gu;

/** `text` as it is compared: one blank for each run, in lower case. */
const plain = (text: string) => text.replace(/\s+/gu, " ").trim().toLowerCase();

/** What came in, and who from. */
interface CameIn {
	readonly from: string;
	readonly said: string;
}

/**
 * Whether `typed`, a user's message, holds the person's own words:
 * not a line under the harness's header, and neither of the two the
 * harness writes under none.
 */
const isPersons = (typed: string) =>
	isPersonText(typed) && typed !== RESUMED_TEXT && !isOwnWordsAsk(typed);

/** The peers' messages the delivery `details` keeps, each with its sender. */
function peersSaid(details: unknown): readonly CameIn[] {
	const messages = isRecord(details) ? details.messages : undefined;
	if (!Array.isArray(messages)) return [];
	return messages.flatMap((one) =>
		isRecord(one) &&
		typeof one.text === "string" &&
		typeof one.from === "string"
			? [{ from: one.from, said: one.text }]
			: [],
	);
}

/**
 * What `entry` holds that came in from outside the session: a line
 * the person wrote, or the peers' messages of one delivery.
 */
function cameIn(entry: unknown): readonly CameIn[] {
	const typed = userTextOf(entry);
	if (typed !== undefined) {
		return isPersons(typed) ? [{ from: THE_PERSON, said: typed }] : [];
	}
	if (!isRecord(entry) || entry.type !== "custom_message") return [];
	return entry.customType === PEERS_MESSAGES ? peersSaid(entry.details) : [];
}

/**
 * When `entry` was written, or nothing where its date can't be read:
 * pi has dated entries by a count of milliseconds and by an ISO time.
 */
export function writtenAt(entry: unknown): number | undefined {
	const dated = isRecord(entry) ? entry.timestamp : undefined;
	const at =
		typeof dated === "number" ? dated : Date.parse(zonedTimeOf(dated) ?? "");
	return Number.isFinite(at) ? at : undefined;
}

/**
 * Who said `quote`, word for word whatever its spacing, case and the
 * quote marks around it, in something that came in to the session
 * whose log is `entries` after `since`, an ISO time: a peer's address,
 * or {@link THE_PERSON}. Nothing where it reads in none, or is fewer
 * than {@link QUOTE_FEWEST_WORDS} words. An entry with no date that
 * can be read is taken as said before the time.
 */
export function wordCameIn(
	entries: readonly unknown[],
	since: string,
	quote: string,
): string | undefined {
	const wanted = plain(quote.replace(QUOTE_MARKS, ""));
	if (wanted.split(" ").length < QUOTE_FEWEST_WORDS) return undefined;
	const from = Date.parse(since);
	for (const entry of entries) {
		const at = writtenAt(entry);
		if (at === undefined || !(at > from)) continue;
		const found = cameIn(entry).find((one) => plain(one.said).includes(wanted));
		if (found !== undefined) return found.from;
	}
	return undefined;
}
