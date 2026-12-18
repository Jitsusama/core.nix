/**
 * What the person's answer from away is given back to its inbox as,
 * where the seat that took it ends, or its pi takes no more, with the
 * answer's words still held in memory (steer-handed.ts): a talk of
 * theirs, never the answer as its writer put it.
 *
 * An answer written again answers nothing. The first seat's take
 * already did what the answer does: their words ended the ask at
 * their side, and a look's record says it answered before its words
 * are handed on. So the seat that follows would read the same answer
 * against an ask no longer standing or a look already answered, and
 * say it lost. Worse, the file given back bears no mark of this
 * machine's node, which drops a steer's mark as it answers for it
 * (lib/mesh/steer-vouch.ts): a node that knows the word vouches for
 * none of it, and an answer no node vouches for is not taken and its
 * words are dropped, where a talk's are kept.
 *
 * So what goes back is the words the session was to read, as a talk
 * under the answer's own writer, time and talk. Their words to an ask
 * go under the frame for words written to an earlier ask
 * (steer-unshown.ts), naming the line they were shown where this seat
 * still holds it, since the ask is over by the time they are read and
 * the seat that follows remembers none of this one's askings. Nothing
 * of the ask or the look is undone: no row returns and nothing rings.
 *
 * Known and kept: where the next seat's node knows the word, the talk
 * reaches the session under the harness's header, as a writer's nobody
 * vouches for, so the session may rest nothing done in the person's
 * name on it and may ask them anew, until a session gives a steer back
 * through its node; where it is read as theirs, the next seat's frame
 * goes round the one written here, and their pause is said lifted a
 * second time, at the time the first seat said it.
 */

import { unshown } from "../../../lib/internal/session/askings.ts";
import { type Steer, steerWrittenAt } from "../../../lib/mesh/steer.ts";
import { SAID_BY_A_PAGE } from "../../../lib/mesh/steer-vouch.ts";
import type { Want } from "../../../lib/mesh/want.ts";
import { steerText, type WroteEarlier } from "../steer.ts";

/** Which answer a steer given back as a talk was: words to an ask, or a look's. */
export type Answered = "ask" | "look";

/**
 * The talk `answer` is given back as, saying `text`: its writer and
 * its talk kept, and when it was written, which its file's name said
 * where the answer said none, since the file given back is named for
 * now. What it answered and what it gave are left off, so the next
 * take reads words and no answer. A page's stays a page's.
 */
export function talkOf(answer: Steer, text: string): Omit<Steer, "file"> {
	const at = answer.at ?? steerWrittenAt(answer);
	return {
		text,
		...(at === undefined ? {} : { at }),
		...(answer.from === undefined ? {} : { from: answer.from }),
		...(answer.id === undefined ? {} : { id: answer.id }),
		...(answer.page ? { asked: SAID_BY_A_PAGE } : {}),
	};
}

/**
 * What the person's words to an ask are given back as: `framed`,
 * their words as the session was to read them, under the frame for
 * words written to an earlier ask. Words this seat framed so already
 * (`wrote`), as written to an asking that gave way, keep that frame.
 * Words that answered what stood are said written to that ask, by the
 * line `shown` says it under, since their answer ended it; where this
 * seat holds no such line they are said written to an earlier ask it
 * no longer holds, which is leave for nothing.
 */
export function wordsBack(
	framed: Steer,
	wrote: WroteEarlier | undefined,
	shown: Pick<Want, "said"> | undefined,
): string {
	if (wrote !== undefined && wrote.to.asking !== "again") {
		return steerText(framed, { busy: false }, wrote);
	}
	const { kind } = unshown(framed.want ?? "");
	const was = shown === undefined ? {} : { was: shown.said };
	const to = { asking: "none", kind, ...was } as const;
	return steerText(framed, { busy: false }, { to });
}
