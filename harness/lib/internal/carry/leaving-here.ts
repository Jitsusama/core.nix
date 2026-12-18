/**
 * A session's carry off this machine, as what it leaves here unsaid
 * is read for it (stays-unsaid.ts): built here from what the carry
 * gathered, so the file that carries a session says only when that
 * reading begins.
 */

import { spawnExec } from "../../core/exec/index.ts";
import { thisMachine } from "../machine/machine.ts";
import { roomShared } from "../room/place.ts";
import type { Going } from "./room-takes.ts";
import { goesWith } from "./start-taken.ts";
import { scratchHere } from "./stays-scratch.ts";
import type { LeavingHere } from "./stays-unsaid.ts";

/**
 * The carry of a session that works in `session`'s folder and extends
 * `quest`, `going` to another machine with the trees `taken` for it:
 * those that go, the room this machine is, and its quest's scratch as
 * the machine it goes to lays one. Its facts under no quest are
 * counted by `loose`, or in this machine's store where none is given.
 */
export function leavingHere(
	taken: Parameters<typeof goesWith>[0],
	going: Going,
	quest: string,
	session: { getCwd(): string },
	loose: LeavingHere["loose"],
): LeavingHere {
	return {
		exec: spawnExec(),
		trees: goesWith(taken),
		start: taken.start,
		room: roomShared(),
		to: going.to,
		here: thisMachine(),
		folder: session.getCwd(),
		loose,
		scratch: scratchHere(quest, going.takes),
	};
}
