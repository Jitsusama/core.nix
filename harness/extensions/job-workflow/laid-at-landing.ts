/**
 * A cut-off notice laid by its session's landing, in place of said.
 *
 * The notice is said as a job's result, which begins a run. A session
 * that rests on an ask to its person has nothing to carry on with: on
 * 18 December 2026 one carried so answered three times in eleven
 * seconds. Its arrival line has begun no run since
 * (extensions/away-workflow/lands-resting.ts), yet the notice of its
 * cut still began one, and the message laid for it named none of what
 * ended.
 *
 * So a notice that names a job or an approval is offered to the
 * session's landing first (lib/internal/session/ended-at-landing.ts).
 * Where the landing lays it, it is read with the session's next turn
 * and never said here: no job is named twice. While the notice waits
 * for its node's word (nodes-word.ts), an arrival line that comes
 * first takes its words into the one message that line is laid in.
 * A session that rests on no ask, and a cut that names neither, are
 * told as they always were.
 *
 * Known wrong: a notice already handed to the outbox, as one kept
 * back for a reload, is said from there whatever lands after it.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import type { CutOff } from "../../lib/internal/session/cut-off-record.ts";
import {
	answerEndedUnsaid,
	landingLays,
	namesWhatEnded,
} from "../../lib/internal/session/ended-at-landing.ts";
import { restingText } from "./cut-off.ts";
import { type HeldNotice, sayWithNodesWord } from "./nodes-word.ts";

/**
 * Says the notice of `cut` through `say`, as {@link sayWithNodesWord}
 * does, unless the landing of `session` lays its words, its times
 * said by `time`: then `say` is never called.
 */
export function sayUnlessLaid(
	bus: Pick<EventBus, "emit" | "on">,
	session: string | undefined,
	cut: CutOff,
	time: (at: number) => string,
	say: (nodesWord: string | undefined) => void,
	env: NodeJS.ProcessEnv = process.env,
): HeldNotice {
	if (session === undefined || !namesWhatEnded(cut))
		return sayWithNodesWord(bus, session, say, env);
	const ended = restingText(cut, time);
	let notice: HeldNotice | undefined;
	const offTake = answerEndedUnsaid(bus, (asked) => {
		if (asked !== session) return undefined;
		offTake();
		// Its node's word, if one comes, is then the steerer's to say.
		notice?.stop();
		return ended;
	});
	notice = sayWithNodesWord(
		bus,
		session,
		(nodesWord) => {
			offTake();
			const words =
				nodesWord === undefined ? ended : `${nodesWord}\n\n${ended}`;
			if (!landingLays(bus, session, words)) say(nodesWord);
		},
		env,
	);
	const held = notice;
	return {
		sayNow: held.sayNow,
		stop: () => {
			offTake();
			held.stop();
		},
	};
}
