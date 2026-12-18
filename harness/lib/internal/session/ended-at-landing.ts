/**
 * What ended with a session, told where it lands resting on an ask
 * to its person.
 *
 * The job workflow tells a session that returns what its cut left
 * dead, as a job's result, which begins a run. The away workflow
 * lays a session that rests on an ask its arrival line in place of
 * a run (extensions/away-workflow/lands-resting.ts). Each knew
 * nothing of the other, so a session carried while it rested was
 * laid its arrival line and then began a run all the same, on the
 * notice of its cut.
 *
 * Two asks on the bus join them, since neither extension reads the
 * other, and whichever word comes first carries the words:
 *
 * - The job workflow asks, before it says a cut that names a job or
 *   an approval, whether the session's landing lays the words
 *   ({@link landingLays}). A yes is the words laid, so they are not
 *   said as a result. Nobody there to answer reads as no, and the
 *   notice goes as it did.
 * - The landing asks, as an arrival line comes, what the job workflow
 *   still holds unsaid ({@link takeEndedUnsaid}): the words then go
 *   in the one message the line is laid in, and the notice is let go.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";
import type { CutOff } from "./cut-off-record.ts";

/** Asked by the job workflow before it says what ended with a session. */
const LANDING_LAYS = "session:landing-lays-ended:v1";

/** Asked by a landing, of the job workflow, as an arrival line comes. */
const ENDED_UNSAID = "session:ended-unsaid:v1";

/**
 * Whether `cut` names something that ended with its session: a job
 * that died with it, or an approval a call of its stood waiting on.
 * A cut that names neither is a run alone, said as it always was.
 */
export function namesWhatEnded(cut: CutOff): boolean {
	return cut.jobs.length > 0 || (cut.waited?.length ?? 0) > 0;
}

/**
 * Whether the landing of `session` on `bus` laid `ended`, what ended
 * with it, to be read with its next turn: answered before `emit`
 * returns, so nobody there reads as no.
 */
export function landingLays(
	bus: Pick<EventBus, "emit">,
	session: string,
	ended: string,
): boolean {
	const ask = { session, ended, laid: false };
	bus.emit(LANDING_LAYS, ask);
	return ask.laid === true;
}

/**
 * Answer the job workflow's ask with whether `lay` laid the words
 * for the session asked of. Returns a disposer.
 */
export function answerLandingLays(
	bus: Pick<EventBus, "on">,
	lay: (session: string, ended: string) => boolean,
): () => void {
	return bus.on(LANDING_LAYS, (data) => {
		if (
			!isRecord(data) ||
			typeof data.session !== "string" ||
			typeof data.ended !== "string"
		) {
			return;
		}
		if (data.laid !== true && lay(data.session, data.ended)) data.laid = true;
	});
}

/**
 * What the job workflow on `bus` held unsaid of what ended with
 * `session`, which it now lets go: nothing where it holds none, or
 * nobody is there to answer.
 */
export function takeEndedUnsaid(
	bus: Pick<EventBus, "emit">,
	session: string,
): string | undefined {
	const ask: { session: string; ended?: unknown } = { session };
	bus.emit(ENDED_UNSAID, ask);
	return typeof ask.ended === "string" ? ask.ended : undefined;
}

/**
 * Answer a landing's ask with what `take` gives up for the session
 * asked of. Returns a disposer.
 */
export function answerEndedUnsaid(
	bus: Pick<EventBus, "on">,
	take: (session: string) => string | undefined,
): () => void {
	return bus.on(ENDED_UNSAID, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		if (data.ended === undefined) data.ended = take(data.session);
	});
}
