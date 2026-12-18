/**
 * A prompt its person clears from away, giving no yes and no no.
 *
 * An ask held in an open panel could leave its person's list only by
 * an answer: a pick, or their words. One they no longer meant to
 * answer stood, and its session's turn waited behind it, for a steer
 * waits until the panel is answered. So a prompt whose asker names
 * what clears it (`PromptCloser.cleared`) says on its row that it
 * clears, and a clearing that reaches its want takes the prompt down
 * as its closer does: it answers as a cancel, and its asker tells the
 * call it was cleared. The ask tool's call returns saying so, and a
 * guard's gate refuses its call (lib/guardian/unanswered.ts).
 *
 * A clearing never grants and is no answer, so nothing reads it as a
 * pick or as words. It still acts in the person's name, so it is taken
 * only where this machine's node vouched it was given at a window of
 * their own (`givenAtWindow`), as a gate's pick is, whatever the
 * prompt asks: a question's pick is taken by its name, a clearing of
 * it is not. One that came for a prompt already answered or coming
 * down did nothing.
 */

import { givenAtWindow } from "../../internal/session/given-by.ts";
import {
	type Became,
	GONE,
	TAKEN,
	UNVOUCHED,
} from "../../internal/session/took.ts";
import type { PromptCloser } from "../types.ts";

/**
 * What the ask of a prompt closed by `closer` takes a clearing with,
 * or nothing where its asker named none: `over` says whether an answer
 * from away was taken already.
 */
export function clearing(
	closer: PromptCloser | undefined,
	over: () => boolean = () => false,
): { clear?: () => Became } {
	const cleared = closer?.cleared;
	if (cleared === undefined) return {};
	return {
		clear: () => {
			if (over()) return GONE;
			if (!givenAtWindow()) return UNVOUCHED;
			return cleared() ? TAKEN : GONE;
		},
	};
}
