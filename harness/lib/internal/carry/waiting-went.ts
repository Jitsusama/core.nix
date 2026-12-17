/**
 * What a session's carry from this machine named of what it had
 * waiting on its person, read on the machine it left.
 *
 * The copy of an item stays here when its session is carried
 * (waiting-along.ts), and this machine's sweep takes it away
 * (../../../extensions/mesh-workflow/peer/waits-swept.ts). Where it
 * can't hear the item said from the machine it went to, as one cloud
 * room can't of another, it goes by the done file of the session's
 * newest carry from here, not come back from and with no word that
 * it failed (went.ts). A done file is whatever was written to it, a
 * fenced command's writing among it, so what it names is read as an
 * arrival reads it: a bounded count, each held to its shape.
 *
 * Only what the session's presence can say where it lands is
 * answered: the items of the hypha the done file is of, which its
 * session loads as it starts there, and the sixteen of them a
 * presence says. An item of another hypha is kept where it lands
 * and said by no presence, so its copy here is not this file's to
 * let go.
 */

import {
	MOST_TO_DOS_SAID,
	type SaidToDo,
	toDosSaid,
} from "../../mesh/presence-to-dos.ts";
import { readHandover } from "./handover.ts";
import { type StandingHandover, WAITING_ALONG } from "./waiting-along.ts";
import { type AwayAsked, carriedAway, carriesHere } from "./went.ts";

/** What a carry from this machine named of what its session had waiting. */
export interface WaitingWent {
	/** When its done file was written, in epoch milliseconds. */
	readonly at: number;
	/**
	 * Each item it names that a presence says where its session
	 * lands, as an arrival reads one.
	 */
	readonly toDos: readonly SaidToDo[];
}

/**
 * What the done file of `asked.session`'s newest carry from this
 * machine names of what it had waiting under the hypha it is of,
 * {@link MOST_TO_DOS_SAID} at most, where that carry is not come back
 * from ({@link carriedAway}); nothing for a session never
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
			const named = toDosSaid(done?.waiting, WAITING_ALONG).toDos ?? [];
			return named
				.filter((toDo) => toDo.quest === done?.quest)
				.slice(0, MOST_TO_DOS_SAID);
		});
	return { at: away.at, toDos };
}
