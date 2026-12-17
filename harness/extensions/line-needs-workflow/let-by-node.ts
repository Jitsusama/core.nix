/**
 * Whether the session a carried line reaches may keep it, where the
 * line was typed on the session's own machine: only where that
 * machine's node says the message it came in may leave
 * (lib/mesh/may-leave.ts).
 *
 * A line typed on another machine crossed a link to come, which sends
 * nothing its node didn't mark to leave, so it is kept unasked. One
 * typed here crossed nothing, and a hypha's record travels to every
 * machine the hypha is read on: kept unasked, a line the node marked
 * as staying would leave in the record of the cell beside its sender.
 *
 * A room, a worker machine lent to one realm, asks nothing: its node
 * judges no message it holds, and its worker socket serves no such
 * record. It is told from a machine a person sits at as the carrying
 * is (`settings.ts`): by a config that lists no realm, on a room. Any
 * other machine asks, and a config that can't be read asks too.
 *
 * The node judges a message as it reads it from the store, which can
 * be a moment after the mesh hands the same message to its session,
 * so a node that says nothing yet is asked again a few times. One
 * that never says leaves the line kept by nothing, to be asked of
 * again when the session next reads the message. Nothing here throws.
 */

import type { MayLeave } from "../../lib/mesh/may-leave.ts";
import type { SettledLineNeeds } from "./settings.ts";

/** How many times a node that says nothing of a message is asked. */
export const MARK_ASKS = 5;

/** How long a node that said nothing is left before it is asked again. */
export const MARK_ASKED_EVERY_MS = 2_000;

/**
 * Whether a line typed on this machine is kept with no node asked: on
 * a room whose config lists no realm, and nowhere else.
 */
export function keptUnasked(settled: SettledLineNeeds, room: boolean): boolean {
	return room && "settings" in settled && settled.settings.realms === undefined;
}

/** The machine's node, as it is asked of a message, and the wait between asks. */
export interface LeavePorts {
	ask(message: string): Promise<MayLeave>;
	wait(ms: number): Promise<void>;
}

/** Whether a carried line may be kept, or why not. */
export type Let =
	| { readonly kept: true }
	| {
			readonly kept: false;
			readonly why: string;
			/** Whether a later reading of the message may ask again. */
			readonly again: boolean;
	  };

/**
 * Whether the line that came in `message`, the mesh's id of it, may be
 * kept, by what this machine's node says of that message. A line that
 * came in no message the mesh names, as the words a session was
 * started with, can be asked of nowhere and is kept by nothing.
 */
export async function letByNode(
	message: string | undefined,
	ports: LeavePorts,
): Promise<Let> {
	if (message === undefined) {
		return {
			kept: false,
			again: false,
			why: "the mesh named no message it came in, so no node could be asked whether it may leave",
		};
	}
	for (let asks = 1; ; asks += 1) {
		const said = await ports.ask(message);
		if (said === "leaves") return { kept: true };
		if (said === "stays") {
			return {
				kept: false,
				again: false,
				why: "this machine's node marked its message as staying here",
			};
		}
		if (asks >= MARK_ASKS) break;
		await ports.wait(MARK_ASKED_EVERY_MS);
	}
	return {
		kept: false,
		again: true,
		why: "this machine's node said nothing of whether its message may leave",
	};
}
