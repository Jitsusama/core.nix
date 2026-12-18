/**
 * Which sessions this process was asked to end for good, and how: by
 * the end of their hypha or by their own mesh_end.
 *
 * pi's shutdown says a quit and nothing of why. A park quits, a
 * reload of the host quits every conversation it holds, and a person
 * closes a window they mean to open again: none of those ends a
 * session's work. What a session leaves on its machine, as the folder
 * a spawn made for it (`../room/lane-goes.ts`), goes only with an end
 * for good, so whatever asks such an end notes it here first and the
 * shutdown that follows reads it. A close that failed takes its note
 * back, since the session then runs on.
 *
 * The note is kept in the session's own slot, which every module
 * instance of the package reads alike: the mesh's tools and the hypha
 * workflow are loaded apart. It dies with the process, which is all
 * it is for. A plain pi has one slot for whichever session it runs,
 * so the note names its session, and one swapped in reads none.
 */

import { sessionSlot } from "../../core/session/slot.ts";

/** The slot a session's note is kept in. */
const SLOT = "agentic-harness.session.ended-for-good";

/** A note that a session ends for good, or an empty one. */
interface Note {
	session?: string;
	how?: string;
}

/** The note kept for `session`. */
const noteOf = (session: string): Note =>
	sessionSlot<Note>(SLOT, session, () => ({}));

/**
 * Notes that `session` ends for good, `how` saying by what, and
 * answers what takes the note back where its close failed. A note a
 * later end wrote over is not taken back by the earlier one.
 */
export function endsForGood(session: string, how: string): () => void {
	const note = noteOf(session);
	note.session = session;
	note.how = how;
	return () => {
		if (note.session !== session || note.how !== how) return;
		delete note.session;
		delete note.how;
	};
}

/** How `session` was asked to end for good, or nothing where it wasn't. */
export function endedForGood(session: string): string | undefined {
	const note = noteOf(session);
	return note.session === session ? note.how : undefined;
}
