/**
 * What a session says that asks its person a question and then
 * answers a peer: the ask, and each way the reply to the peer may
 * end; and the cases of a reply that takes the question back, which
 * are the same with their person away and here.
 */

import { expect, it } from "vitest";
import { TAKEN_BACK_ENTRY } from "../../../../extensions/away-workflow/carry-on.ts";
import { QUESTION_STOOD_ENTRY } from "../../../../extensions/away-workflow/question-stands.ts";
import type { absentDesk } from "./absent-desk.ts";

/** The question's line, as it stands on their list. */
export const LINE = "say which of the two roads.";

/** The reply that asks it. */
export const ASKED = `There are two roads.\n\nNeeds you: ${LINE}`;

/** A reply to a peer that ends unmarked. */
export const TO_PEER = "Told the peer where its branch stands.";

/** One that ends `Waiting:` with no word of the question. */
export const WAITING = `${TO_PEER}\n\nWaiting: on the peer's answer to my question.`;

/** One that ends `Done:` with no word of the question. */
export const DONE = `${TO_PEER}\n\nDone: the peer has what it asked for.`;

/** One that ends on the mark that takes the question back. */
export const NOTHING = `${TO_PEER}\n\nNeeds you: nothing, the peer chose the road.`;

/** One whose `Waiting:` line says the question is asked no longer. */
export const OVER_WAITING =
	"The peer chose the road.\n\nWaiting: no longer asked, the peer chose the road; on its merge.";

/** One whose `Done:` line says so. */
export const OVER_DONE =
	"The peer chose the road.\n\nDone: no longer asked, the peer chose the road and the work is out.";

/**
 * The cases of a reply to a peer that takes the question back, for
 * the describe that calls it: `session` is the desk that asked.
 */
export function takesItBackWhereSaid(
	session: () => ReturnType<typeof absentDesk>,
): void {
	it("takes the question back where a Waiting: line says it is asked no longer, and says so in the log", async () => {
		await session().ends(OVER_WAITING);

		expect(session().stands()).toEqual([]);
		expect(session().logged(TAKEN_BACK_ENTRY)).toEqual([
			{
				asked: LINE,
				by: "Waiting: no longer asked, the peer chose the road; on its merge.",
			},
		]);
	});

	it("takes it back where a Done: line says so", async () => {
		await session().ends(OVER_DONE);

		expect(session().stands()).toEqual([]);
	});

	it("takes it back on a last line Needs you: nothing, as before", async () => {
		await session().ends(NOTHING);

		expect(session().stands()).toEqual([]);
		expect(session().logged(QUESTION_STOOD_ENTRY)).toEqual([]);
	});
}
