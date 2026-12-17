/**
 * What a session's carry from this machine named of what it had
 * waiting on its person, read on the machine it left.
 *
 * The copy of an item stays here when its session is carried
 * (waiting-along.ts), and this machine's sweep takes it away
 * (../../../extensions/mesh-workflow/peer/waits-swept.ts). Where it
 * can't hear the item said from the machine it went to, as one cloud
 * room can't of another, it goes by this machine's own record: the
 * done file of the session's newest carry from here, not come back
 * from and with no word that it failed (went.ts), names it. A done
 * file is whatever was written to it, so what it names is read as an
 * arrival reads it: a bounded count, each held to its shape.
 */

import { type SaidToDo, toDosSaid } from "../../mesh/presence-to-dos.ts";
import { readHandover } from "./handover.ts";
import { type StandingHandover, WAITING_ALONG } from "./waiting-along.ts";
import { type AwayAsked, carriedAway, carriesHere } from "./went.ts";

/** What a carry from this machine named of what its session had waiting. */
export interface WaitingWent {
	/** When its done file was written, in epoch milliseconds. */
	readonly at: number;
	/** Each item it names, as an arrival reads one. */
	readonly toDos: readonly SaidToDo[];
}

/**
 * What the done file of `asked.session`'s newest carry from this
 * machine names of what it had waiting, where that carry is not come
 * back from ({@link carriedAway}); nothing for a session never
 * carried from here, one that came back, or one whose carry its node
 * says failed. A carry that names none answers none.
 */
export function waitingWent(asked: AwayAsked): WaitingWent | undefined {
	const carries = carriesHere(asked);
	const away = carriedAway(asked, carries);
	if (away === undefined) return undefined;
	const toDos = carries
		.filter(
			(carry) =>
				carry.at === away.at &&
				carry.failed === undefined &&
				carry.aside === undefined,
		)
		.flatMap((carry) => {
			const done: StandingHandover | undefined = readHandover(carry.file);
			return toDosSaid(done?.waiting, WAITING_ALONG).toDos ?? [];
		});
	return { at: away.at, toDos };
}
