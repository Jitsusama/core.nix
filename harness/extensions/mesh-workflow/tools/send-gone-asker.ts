/**
 * An answer to an asker that lived on a linked machine and has gone:
 * what a send does with it, and what its sender is told became of the
 * cell.
 *
 * Such an asker leaves no presence, only the node's record of its
 * going. Until 18 December 2026 the answer was refused in one
 * sentence, «it was told from MACHINE, which no longer tells of it, so
 * what is written to it is read by nobody», counted five times in four
 * sessions in a day, one of them minutes after the cell had sealed its
 * hypha and ended. The sender couldn't tell an end from a machine gone
 * quiet or a session carried elsewhere, and its words were gone. So
 * the records are read for which it was (lib/mesh/known-cell.ts), and
 * the send goes by that:
 *
 * - the session shows a presence under another of its addresses: the
 *   answer goes there;
 * - no record says the cell ended, whether its machine went out of
 *   reach, it is in a carry or nothing says which: the answer is
 *   written and kept, since a node holds a line an hour for an address
 *   no session answers to and sends it on where one comes to
 *   (mycelium's PROTOCOL.md, a link), as a plain send to such a cell
 *   is (unheard.ts);
 * - its session said its end, or its hypha is sealed: the answer is
 *   refused with what the records say and a way to take, and the cell
 *   is told to the session as left out, so that an fyi or a finding
 *   takes that way by itself (unheard.ts).
 */

import { isAddress } from "../../../lib/mesh/address.ts";
import { goneSince } from "../../../lib/mesh/gone-elsewhere.ts";
import { homeOf } from "../../../lib/mesh/group.ts";
import {
	becameOf,
	keptSaid,
	knownCellSaid,
} from "../../../lib/mesh/known-cell.ts";
import type { Census } from "../../../lib/mesh/liveness.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import type { Presence } from "../../../lib/mesh/presence.ts";
import type { Local } from "./local.ts";
import { unheardOf } from "./reach.ts";
import { knownLately } from "./send-known-lately.ts";
import { knownCell } from "./unheard.ts";

/**
 * What a send does with an answer to an asker gone from a linked
 * machine: leaves its address `to` out, saying why in `refused`, or
 * writes to `as`, the address itself where the line is kept for it,
 * saying why in `note`.
 */
export type AskerWent =
	| { readonly to: string; readonly refused: string }
	| { readonly to: string; readonly as: string; readonly note: string };

/**
 * The live session that is the gone one under another address: the
 * same session, or one going by an address the gone one listed. None
 * where the node's record keeps no last presence of it.
 */
function elsewhere(
	at: Local,
	last: { readonly session: string; readonly addresses: readonly string[] },
	present: readonly Presence[],
): Presence | undefined {
	const went = new Set(last.addresses);
	return present.find(
		(one) =>
			one.session !== at.peer.session &&
			(one.session === last.session ||
				one.addresses.some((address) => went.has(address))),
	);
}

/**
 * What became of the asker, when the send names its address and it
 * went by a session on a linked machine that has gone: no presence
 * here holds it, live or ended, and the node let it go after the asker
 * spoke and has kept it gone for two minutes. Nothing for any other
 * asker, which is answered as before. An asker that spoke since is
 * another session on the address, its presence not yet here, so it is
 * answered as before, as one whose time can't be read is. So is one
 * the node was told went a moment ago: a presence that blinks is told
 * gone each time, and a plain send to it is written in that very gap
 * (our own council on the send, 7 December). And so is one that spoke
 * in this realm since the node let it go: an answer goes wherever a
 * plain send to the same address goes.
 */
export async function askerWent(
	at: Local,
	asker: Message,
	unbarred: readonly string[],
	standing: Census,
): Promise<AskerWent | undefined> {
	const to = homeOf(asker.from);
	if (!unbarred.includes(to)) return undefined;
	if (unheardOf([to], standing).length === 0) return undefined;
	const gone = at.goneElsewhere?.(asker.from);
	if (!gone || !goneSince(gone, asker.at)) return undefined;
	if (knownLately(at, [to], Date.now()).length > 0) return undefined;
	const address = to.slice(1);
	const other = gone.last && elsewhere(at, gone.last, standing.present);
	const as = other?.addresses.find(isAddress);
	if (other !== undefined && as !== undefined) {
		const on = other.machine === undefined ? "" : ` on ${other.machine}`;
		return {
			to,
			as: homeOf(as),
			note: `${gone.machine} tells of ${address} no more, and its session shows a presence as ${as}${on}: this goes to ${as}.`,
		};
	}
	const known = await knownCell(at, address, standing.present);
	if (known === undefined) {
		return {
			to,
			refused: `${gone.machine}, the machine ${address} was last on, tells of no session by that address here, and no record says why. Send what matters to a live peer.`,
		};
	}
	const now = new Date();
	if (becameOf(known, now) !== "ended") {
		return { to, as: to, note: keptSaid(known, now) };
	}
	at.leftOut?.([known]);
	return { to, refused: knownCellSaid(known, now) };
}

/**
 * The homes a send may write to once `written` says where an answer
 * to a gone asker goes: its address there in the asker's place, each
 * home once.
 */
export function writtenAs(
	allowed: readonly string[],
	written: { readonly to: string; readonly as: string } | undefined,
): string[] {
	if (written === undefined) return [...allowed];
	const { to, as } = written;
	return [...new Set(allowed.map((group) => (group === to ? as : group)))];
}
