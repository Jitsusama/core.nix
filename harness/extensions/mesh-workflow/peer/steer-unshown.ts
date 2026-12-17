/**
 * The frame over the person's words that named no asking, written to a
 * want that has said more than one ask (`../steer.ts` hands them on
 * under it), and how a frame quotes a session's own line.
 */

import { plainQuotes } from "../../../lib/mesh/one-line.ts";

/** A session's own line as the frame quotes it: with no bracket to close the frame early, nor a mark a reader may take to end the quotation. */
export const quoted = (line: string): string =>
	`"${plainQuotes(line.replaceAll("]", ")"))}"`;

/**
 * How the frame goes on over words that named no asking, written to a
 * want that has said more than one ask. Nothing shows which of them
 * the person read, so the session judges by the words themselves and
 * acts on nothing where it can't tell: a yes to one question is no
 * yes to the next, and their words are never kept from the session.
 *
 * Words that plainly answer what stands are taken for it, since
 * turning every bare yes back would cost the person an act each time.
 * The one hole in that is closed by the clock (VV0WMB, 17 December
 * 2026): an ask said less than a minute before their line came can't
 * be shown read, so there (`before`) a line that would answer the ask
 * before it alike is held to neither, and asked about anew, once.
 */
export function unshownFrame(
	asks: string | undefined,
	before?: string,
): string {
	const open =
		", in a line that names no ask of yours. You have asked them more than one thing under the question it came for, and nothing shows which of them they read.";
	const earlier =
		"act on them only where nothing you have learned since changes what it rested on.";
	const unsure =
		"Where you can't tell, act on nothing, say so and ask them anew.";
	const tell =
		"Tell them first, in one sentence, which ask you took their line for.";
	if (asks === undefined) {
		return `${open} You ask them nothing that takes an answer now. Judge by their words which earlier ask they answer, and ${earlier} ${unsure} Their line settles no ask by itself. ${tell}`;
	}
	const judge =
		before === undefined
			? `Judge by their words which ask they answer. Where they plainly answer what you ask now, take them as that answer. Where they answer an earlier ask, ${earlier} ${unsure}`
			: `You said it less than a minute before their line came, so nothing shows they read it, and the ask before it was: ${quoted(before)}. Judge by their words which of the two they answer. Where their words would answer both alike, as a bare yes would, you can't tell: act on nothing, tell them in one line which two asks they could mean and ask them anew, once. Where they plainly answer one and not the other, take them as that answer, the earlier ask's only where nothing you have learned since changes what it rested on. Where they answer neither, act on nothing, say so and ask them anew.`;
	return `${open} What you ask them now: ${quoted(asks)}. ${judge} Their line settles no ask by itself: what you ask now stands until your reply takes it back or asks it again. ${tell}`;
}
