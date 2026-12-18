/**
 * What a session is told where one of its asks took an answer of the
 * person's that was kept before it could be handed on, and no line of
 * theirs came with it: a pick a panel or a gate took, or an answer to
 * a look.
 *
 * Their words reach a session under a frame that says when they were
 * given (`lib/mesh/steer-kept.ts`). A pick reaches the ask alone, and
 * the ask's own result says nothing of its age, so a session acted on
 * a yes given hours before as on one given that second. It is told in
 * a message of the harness's, handed over with no turn of its own: pi
 * appends it once the round's tool results are in, so the round that
 * reads what the answer let through reads its age beside it. It
 * follows the ask's result and is not that result, so what a gate
 * held has run by the time it is read.
 *
 * An ask whose take tells its session of the answer in a line of its
 * own, as a row held for the person's word does, says the age in
 * that line, which the session reads before it acts
 * (`lib/internal/session/given-by.ts`). Nothing is then said here a
 * second time for that take.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { toldAtTake } from "../../../lib/internal/session/given-by.ts";
import type { Steer } from "../../../lib/mesh/steer.ts";
import { keptTakenSaid } from "../../../lib/mesh/steer-kept.ts";
import { NOTED } from "../delivery.ts";

/** What telling a session takes of it. */
interface Told {
	/** The session's context, where it has one: its cells are read by it. */
	readonly ctx?: ExtensionContext | undefined;
	readonly pi: {
		sendMessage(
			message: { customType: string; content: string; display: boolean },
			options: { triggerTurn: false },
		): void;
	};
}

/**
 * Tell the session that `steer`'s answer, which an ask of its own
 * took where `taken`, was kept before it reached it at `reached`, in
 * ms, now where none is said. Nothing for an answer nothing took, one
 * handed on at once, one that names no second it was given, or one
 * whose take said its age in a line of its own.
 */
export function keptPickTold(
	m: Told,
	steer: Pick<Steer, "kept" | "want">,
	taken: boolean,
	reached?: number,
): void {
	const said = taken && !toldAtTake(steer, m.ctx);
	const content = said ? keptTakenSaid(steer, reached) : undefined;
	if (content === undefined) return;
	m.pi.sendMessage(
		{ customType: NOTED, content, display: true },
		{ triggerTurn: false },
	);
}
