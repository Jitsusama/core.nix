/**
 * The ask of a want its session put by the line a reply closed on.
 *
 * A reply marked `Needs you:` and a run ended blocked said a line and
 * no choices, so a launcher could show the ask and offer nothing for
 * it: the person had to go to the session's window to answer. On 10
 * December Joel said that nothing may wait on him that he can't act on
 * where he is. Such a want now says an ask of no choices that takes
 * their own words, which is what a launcher reads to offer them a
 * place to write. An older harness says no ask there, so a reader that
 * offers words only where the want says so never writes to one that
 * would refuse them.
 *
 * The ask takes no words itself. No panel waits for them: they are a
 * line of the person's to the session, and only whoever was given the
 * answer knows who wrote it. So its `take` answers {@link LINE}, and
 * the mesh, which reads who wrote an answer, hands the words on as the
 * person's talk where they are the person's own and refuses them where
 * they are not (`extensions/mesh-workflow/steer.ts`).
 */

import type { AskedWant } from "./wants.ts";

/** What an ask's `take` answers of words it leaves to be handed on as a line. */
export const LINE = "line";

/** The ask of no choices that takes words, and leaves them to be handed on. */
export const LINE_ASK: AskedWant = {
	choices: [],
	allowOther: true,
	take: () => LINE,
};
