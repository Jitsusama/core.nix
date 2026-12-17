/**
 * The frames over the person's words that answer no ask standing as
 * they read it: words that named no asking, written to a want that
 * has said more than one ask, and words written to an asking that
 * gave way (`../steer.ts` hands them on under each), and how a frame
 * quotes a session's own line.
 */

import type { Askings } from "../../../lib/internal/session/askings.ts";
import { plainQuotes } from "../../../lib/mesh/one-line.ts";
import type { WroteEarlier } from "../steer.ts";

/** What handing an answer on reads of a session's memory of its askings. */
export type AskingsRead = Pick<Askings, "of" | "standing">;

/** What their words were written to, where it was an approval and the session asks one now, which still waits for a pick. */
export const TO_APPROVAL = { asking: "approval" } as const;

/** What their words were written to, where it was an approval and the session asks none now. */
export const TO_APPROVAL_OVER = { asking: "approval-over" } as const;

/** What their words were written to, where it was an approval now over and the session asks another, which waits for a pick. */
export interface ToOtherApproval {
	readonly asking: "approval-other";
	/** The id of the approval they wrote to. */
	readonly over: string;
	/** The id of the approval the session asks now. */
	readonly stands: string;
}

/** What words written to an approval, which answer none, were written to. */
export type ToApproval =
	| typeof TO_APPROVAL
	| typeof TO_APPROVAL_OVER
	| ToOtherApproval;

/**
 * What words written to the approval `want` were written to: one that
 * was over where the session asks none (`asks`), and where it asks
 * one, that one only where it goes by the id they wrote to. `stands`
 * is the id of the approval the session says now, as its memory of
 * its askings heard it; where that heard none, nothing tells the two
 * apart and the line says an approval waits, theirs or one asked
 * since.
 */
export function writtenToApproval(
	want: string,
	asks: boolean,
	stands: string | undefined,
): ToApproval {
	if (!asks) return TO_APPROVAL_OVER;
	if (stands === undefined || stands === want) return TO_APPROVAL;
	return { asking: "approval-other", over: want, stands };
}

/** When the want `id` began, to the second, as its id says it. */
const began = (id: string): string =>
	id.slice(id.indexOf("@") + 1).replace(/\.\d+(?=Z$)/, "");

/** A session's own line as the frame quotes it: with no bracket to close the frame early, nor a mark a reader may take to end the quotation. */
const quoted = (line: string): string =>
	`"${plainQuotes(line.replaceAll("]", ")"))}"`;

/**
 * How the frame goes on over words written to an asking that gave way
 * to another ask, or to none. They are said under the frame itself,
 * in the one message the words come in, so no road hands a session a
 * yes to one question with nothing saying it was written to another.
 * The words are KP0L6A's ruling of 16 December 2026: where the
 * session still holds the earlier ask's line, their line is their
 * answer to that ask alone, and only where nothing the session has
 * learned since they were shown it changes what the ask rested on
 * (VV0WMB, the same day); where it holds none, it has no ask to take
 * them as answering, and they are leave for nothing.
 *
 * Words written to an approval answer it in no case, since only a
 * pick does: the frame says so, and whether the session asks one now,
 * which stands for their pick whatever they wrote (DM2UB0, 17 December
 * 2026). Where the one it asks now is not the one they wrote to, the
 * frame says theirs was over and another waits, each by when it
 * began, and never that the one they wrote to still waits.
 */
export function earlierFrame({ to, asks }: WroteEarlier): string {
	const none = to.asking === "none";
	const now = asks === undefined ? "" : `: ${quoted(asks)}`;
	const tell =
		"Tell them first, in one sentence, that their line came for an earlier ask and what you did with it.";
	if (to.asking === "over") {
		return `, in a line written to an ask of yours that was over by the time it came: answered already, or what it asked done, ended or asked anew. Take their line as their word to you and not as the answer to anything you ask now: it is leave for nothing. ${tell}`;
	}
	if (to.asking === "approval") {
		return ", in a line written to an approval you asked them for, while an approval of yours still waits for their pick: that one, or one you asked since. Only their pick answers an approval, so their words approve nothing and refuse nothing: run nothing it holds on them, answer it for them in no way and take it back on their words only where they plainly ask that. Take their line as their word to you. Tell them first, in one sentence, that the approval still waits for their pick and what you did with their line.";
	}
	if (to.asking === "approval-other") {
		return `, in a line written to an approval of yours, asked at ${began(to.over)}, that was over by the time it came: answered, taken back or given way. Another approval of yours, asked at ${began(to.stands)}, waits for their pick, and their line was not written to it. Only their pick answers an approval, so their words approve nothing and refuse nothing: run nothing it holds on them, answer it for them in no way and take it back on their words only where they plainly ask that. Take their line as their word to you, and as leave for nothing. Tell them first, in one sentence, that the approval they wrote to was over, that another waits for their pick and what you did with their line.`;
	}
	if (to.asking === "approval-over") {
		return `, in a line written to an approval of yours that was over by the time it came: answered, taken back or asked before this session was opened anew. Their words approve nothing and answer nothing you ask now: take them as their word to you, and as leave for nothing. ${tell}`;
	}
	if (to.was === undefined) {
		const stands = none
			? "You ask them nothing in its place now"
			: `What you ask them now may not be that ask${now}`;
		const kept = none ? "" : ": that ask stands as it is";
		return `, in a line written to an earlier ask of yours, whose words this session no longer holds. ${stands}. Their line settles nothing you ask now and is leave for nothing${kept}. ${tell}`;
	}
	// They said yes to what they were shown, not to what it became: the
	// session acts only where nothing learned since changes that.
	const bound =
		"only where nothing you have learned since they were shown it changes what it rested on; where something has, act on nothing, say so and ask them anew.";
	const take = none
		? `You ask them nothing now. Take their line as their answer to that earlier ask ${bound} It is leave for nothing else.`
		: `What you ask them now is another ask${now}. Take their line as their answer to the earlier ask ${bound} It settles nothing you ask now and is leave for nothing you ask now: that ask stands as it is.`;
	return `, in a line written to an earlier ask of yours: ${quoted(to.was)}. ${take} ${tell}`;
}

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
