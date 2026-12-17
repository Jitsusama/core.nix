/**
 * A second pass over a finished reply: what the session is asked once
 * its reply to its person is written, and which replies earn the ask.
 *
 * A reply fails its reader mostly by what its writer could not see
 * while writing it: a name the reader was never given, a point that
 * leans on one said later, the whole left out because the writer held
 * it in mind. Standing guidance moves that little at the reasoning
 * effort a live session runs at. Reading the finished draft as its
 * reader will, in a turn of its own, moves it more than any wording
 * measured. On 17 December, over 70 replies a person had rejected,
 * replayed from his logs with two models, drafts written under
 * guidance in the system prompt headed off 19 and 21 in 100 of his
 * complaints, and the same drafts written again after this ask headed
 * off 27 and 34, by one auditor. Against its own draft the second
 * reply was better at 17 of the 140 and worse at 2. On 40 of the 70
 * nothing was tuned; there the drafts headed off 7 and 10 and the
 * second replies 20 and 20.
 *
 * The words are a second model trial's, changed in two ways. They
 * name the reader, as the reply note does. And they say to keep a
 * closing line a harness reads: with the first words, over 24
 * replies that had put to the person a choice that was his, the
 * second reply put every one the draft had, but 1 of 41 drafts that
 * closed on such a line lost its label.
 *
 * It has to be a turn of its own. The same ask said beforehand, as
 * guidance to draft in thought, reread and send the mended reply,
 * headed off no more than the guidance alone, though both models
 * thought longer.
 *
 * The second reply runs longer than its draft, by a third to a half
 * where nothing was tuned, and that is where its gain is: the same
 * words with "no longer than the draft" added headed off 15 and 12
 * there, not 20 and 20. It is the session's own, so it can say what
 * the draft left out; a rewrite by a model shown only the draft made
 * it plainer and no longer, and headed off 15.
 */

/** What the ask is kept as in a session's log. */
export const REREAD_TYPE = "reread";

/**
 * The fewest words a reply has before it is read again: about four
 * lines. On an answer of a line or two a second pass costs more than
 * it mends.
 */
export const REREAD_MIN_WORDS = 60;

/** The lines a reply may close on that a harness reads, by how they open. */
const CLOSING_MARKS = ["Needs you:", "Done:", "Blocked:", "Waiting:"];

/** The ask, for a reader called `reader`. */
export function rereadNote(reader: string): string {
	const marks = CLOSING_MARKS.map((mark) => `\`${mark}\``);
	return [
		"[The harness asks, no person wrote this]",
		`Before this reaches ${reader}, read your draft as they will:`,
		"they have seen none of your work and read it once.",
		"Find each place where they would have to stop and work out what",
		"you mean, a name they have not been given, or a point that",
		"depends on something said later.",
		"Then write the reply again, whole, with those places mended.",
		`Where the draft closes on a line that opens ${marks.slice(0, -1).join(", ")}`,
		`or ${marks.at(-1)}, close on that line as it stands, with the lines`,
		"under it.",
		"Send only the new reply.",
	].join(" ");
}

/**
 * Whether a second reply is enough of one to take its draft's place:
 * at least half the draft's words. On the replays none ran under nine
 * tenths of its draft, so one far shorter is likelier a remark on the
 * ask than the reply written again.
 */
export function replacesDraft(draft: string, second: string): boolean {
	return wordsIn(second) * 2 >= wordsIn(draft);
}

/** Whether a reply is long enough to be read again. */
export function earnsReread(reply: string): boolean {
	return wordsIn(reply) >= REREAD_MIN_WORDS;
}

/** How many words a text holds. */
function wordsIn(text: string): number {
	return text.split(/\s+/).filter((word) => word !== "").length;
}
