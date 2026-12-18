/**
 * `pi-carry settle` on this machine: one session's carry settled
 * (settle.ts) by this machine's own records, of who runs here, what
 * the work broker holds and which room it is, and the code the
 * program ends with.
 *
 * A tree named with `--tree` is asked by a session on another
 * machine, through the two nodes, in that session's own words. One
 * the carry's done file names no tree at is an ask made wrongly: it
 * ends 64 with nothing judged, as a build from before `--tree` ends,
 * and the node tells the session the ask was refused as put, with
 * this build's line of why. A tree that is kept ends 1 with its
 * line; one that only stays, as a checkout of its own does, ends 0
 * with none let go, as it does in a settle of the whole carry.
 */

import type { Exec } from "../../core/exec/index.ts";
import { createTreeMemory } from "../../core/work/memory.ts";
import { thisMachine } from "../machine/machine.ts";
import { sessionRegistryDir } from "../quest/sessions/loaded.ts";
import { roomShared } from "../room/place.ts";
import { treeRecordDir } from "../work-records.ts";
import { handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { runsAgain } from "./quest-here.ts";
import {
	holderIn,
	type ProcessCwd,
	processCwds,
	type SettleLine,
	type Settling,
	settleTo,
} from "./settle.ts";
import { shedsHere } from "./settle-temp.ts";

/** One ask to settle a session's carry on this machine. */
export interface SettleAsked {
	readonly exec: Exec;
	readonly home: string;
	/** The folder this machine's scratches lie in. */
	readonly workspaces: string;
	readonly hypha: string;
	readonly session: string;
	/** The one tree asked of, where the ask names one. */
	readonly tree?: string | undefined;
	readonly say: (line: SettleLine) => void;
	/** What takes the folder the session began in, where this machine has one. */
	readonly lane?: Settling["lane"];
	/** The process that settles, which stands in no tree it judges. */
	readonly self: number;
}

/**
 * Settles the carry asked of and answers the code to end with: 0
 * settled, 1 where a tree is kept or there is no carry to settle, 64
 * where the tree named is none the carry left. The done file is read
 * once, by the settle, so what is refused and what is judged are one
 * reading of it.
 */
export async function settledHere(asked: SettleAsked): Promise<number> {
	const { exec, home, workspaces, session, tree, say } = asked;
	const from = handoverOf(workspaces, asked.hypha, thisMachine());
	let cwds: Promise<ProcessCwd[]> | undefined;
	const ended = await settleTo({
		exec,
		from,
		session,
		home,
		tree,
		runsHere: runsAgain(sessionRegistryDir(), session),
		holderOf: (folder) =>
			holderIn(folder, {
				brokerHolds: async (held) =>
					(await createTreeMemory(treeRecordDir()).otherHolders(held)).length,
				// Read once a settle, since lsof on a Mac takes about a second.
				cwds: () => {
					cwds ??= processCwds(exec);
					return cwds;
				},
				self: asked.self,
			}),
		forget: (folder) => createTreeMemory(treeRecordDir()).forget(folder),
		say,
		room: roomShared(),
		lane: asked.lane,
		...shedsHere(workspaces),
	});
	if (ended === "unnamed") return ASKED_WRONGLY;
	return ended === "settled" ? 0 : 1;
}
