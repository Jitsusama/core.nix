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
 *
 * The done file lies under the name the machine's node goes by, which
 * a hostname needn't be: a machine made for the mycelium is named
 * `nixos` by its kernel until a unit of its boot names it, and its
 * node settles in that first minute. So the folder is found by the
 * names the machine reads for itself (machine.ts's `namesHere`), and
 * a hostname alone, under which no done file lies while one lies
 * under another name, lets nothing go.
 *
 * A settle is refused whole while a pi here runs the session again,
 * its place here being in use. One asker is past that: a carry of the
 * session from this machine, of a tree the session released where it
 * came back from (given-back.ts). The session runs here then, as it
 * must to be carried on, and every other hold on the tree stands. A
 * checkout of its own stays for such an asker, which lets go
 * worktrees alone, and the process the session ran in before is no
 * holder of its tree, as the work tool counts none (holders.ts).
 * Such an asker holds the carry by this machine's own word of it
 * (left-by.ts), so no done file and no patch is read for it.
 */

import { readdirSync, statSync } from "node:fs";
import { join } from "node:path";

import type { Exec } from "../../core/exec/index.ts";
import { createTreeMemory, type TreeMemory } from "../../core/work/memory.ts";
import {
	isMachineName,
	type NamesHere,
	namesHere,
} from "../machine/machine.ts";
import { sessionRegistryDir } from "../quest/sessions/loaded.ts";
import { roomShared } from "../room/place.ts";
import { treeRecordDir } from "../work-records.ts";
import { arrivedSince } from "./arrived-by.ts";
import { doneFileOf, HANDOVER, handoverOf } from "./handover.ts";
import { ASKED_WRONGLY } from "./help.ts";
import { type LeftBy, leftBy } from "./left-by.ts";
import { runsAgain } from "./quest-here.ts";
import type { RoomTrees } from "./room-git.ts";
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
	/** The names this machine reads for itself, where they aren't read here. */
	readonly names?: NamesHere;
	/**
	 * Set by a carry of the session from this machine that asks of a
	 * tree it released on the machine it came back from
	 * (given-back.ts): the session runs here again, and that tree is
	 * no place of its own, so its running here keeps nothing.
	 */
	readonly givenBack?: CarriedOn;
	/** The room this machine is, where a test names one. */
	readonly room?: RoomTrees | undefined;
}

/** What a carry of a session from this machine asks a tree's settle with. */
export interface CarriedOn {
	/** What that carry took, by this machine's own word of it (left-by.ts). */
	readonly noted: LeftBy;
	/** Read into once, and kept for the carry's next ask. */
	readonly standing: Standing;
}

/**
 * Who stands where on this machine and what the work tool's records
 * hold, once each is read, for the asks that share it. One memory
 * of the records serves them all: a fresh one for each tree, twice
 * over, opened every record on the machine each time, on the one
 * thread the session's pi runs its turns on.
 */
export interface Standing {
	cwds?: Promise<ProcessCwd[]>;
	memory?: TreeMemory;
}

/** Why a checkout of its own stays where a carry of its session asks. */
const CARRIED_ON =
	"Its session runs on this machine as it is carried on, so a checkout of its own stays for the carry to take.";

/** Whether a file lies at `path`. */
function liesAt(path: string): boolean {
	try {
		return statSync(path).isFile();
	} catch {
		// Not there, or not to be looked at: no done file to settle by.
		return false;
	}
}

/** The most other names a refusal says a done file lies under. */
const NAMES_SAID = 3;

/** The machines other than `but` whose folder in `handover` holds `session`'s done file. */
function doneUnder(handover: string, session: string, but: string): string[] {
	let names: string[];
	try {
		names = readdirSync(handover);
	} catch {
		// No handover here: no done file under any name.
		return [];
	}
	return names
		.filter((name) => name !== but && isMachineName(name))
		.filter((name) => liesAt(doneFileOf(join(handover, name), session)))
		.sort();
}

/**
 * This machine's handover folder for `hypha`, where `session`'s done
 * file is read, and the name it lies under: the name its node
 * recorded here; else whichever of the name the machine keeps for its
 * node and its hostname holds the done file, both being its own. Or
 * why none is told: only a hostname was read, no done file lies under
 * it, and one lies under another name, which is this machine's or
 * another's that carried the session here.
 */
export function handoverHere(
	workspaces: string,
	hypha: string,
	session: string,
	names: NamesHere,
): { from: string; here: string } | { untold: string } {
	const { record, kept, hostname } = names;
	const holds = (name: string) =>
		liesAt(doneFileOf(handoverOf(workspaces, hypha, name), session));
	const own = record === undefined ? [kept ?? hostname, hostname] : [record];
	const here = own.find(holds) ?? record ?? kept ?? hostname;
	const from = handoverOf(workspaces, hypha, here);
	if (record !== undefined || kept !== undefined || holds(here)) {
		return { from, here };
	}
	const others = doneUnder(join(workspaces, hypha, HANDOVER), session, here);
	if (others.length === 0) return { from, here };
	const said = others.slice(0, NAMES_SAID).join(", ");
	const under =
		others.length === 1
			? `one under ${said} does, which is this machine's only if its node goes by that name`
			: `${others.length} under other names do (${said}), one of which is this machine's only if its node goes by that name`;
	return {
		untold: `This machine reads its name as ${hostname}, from its hostname alone: no record of the name its node goes by is at ${names.recordAt} or ${names.keptAt}. No done file under that name names session ${session}, and ${under}, so nothing is let go. Ask the let-go again; where it answers the same, tell whoever keeps this machine's node that its name is recorded nowhere this account reads.`,
	};
}

/**
 * Settles the carry asked of and answers the code to end with: 0
 * settled, 1 where a tree is kept or there is no carry to settle, 64
 * where the tree named is none the carry left. The done file is read
 * once, by the settle, so what is refused and what is judged are one
 * reading of it; finding its folder only looks whether it is there.
 */
export async function settledHere(asked: SettleAsked): Promise<number> {
	const { exec, home, workspaces, session, tree, say } = asked;
	const found = handoverHere(
		workspaces,
		asked.hypha,
		session,
		asked.names ?? namesHere(),
	);
	if ("untold" in found) {
		say({ kind: "failed", why: found.untold });
		return 1;
	}
	const { from, here } = found;
	const { givenBack } = asked;
	const standing: Standing = givenBack?.standing ?? {};
	// With the session it asks for, where its own pi asks: the process
	// it ran in before is then no holder of its trees.
	const memory = () => {
		standing.memory ??= createTreeMemory(
			treeRecordDir(),
			givenBack === undefined ? {} : { own: () => session },
		);
		return standing.memory;
	};
	const sheds = shedsHere(workspaces, here);
	// By this machine's own word of its last carry of the session where
	// it wrote one, since a done file's time is a fenced command's to write.
	const cameBack = (doneAt: number): boolean => {
		const own = Date.parse(leftBy(session)?.carry ?? "");
		return arrivedSince(session, Number.isNaN(own) ? doneAt : own);
	};
	const ended = await settleTo({
		exec,
		from,
		session,
		home,
		tree,
		runsHere:
			givenBack === undefined && runsAgain(sessionRegistryDir(), session),
		holderOf: (folder) =>
			holderIn(folder, {
				brokerHolds: async (held) => (await memory().otherHolders(held)).length,
				// Read once a settle, since lsof on a Mac takes about a second.
				cwds: () => {
					standing.cwds ??= processCwds(exec);
					return standing.cwds;
				},
				self: asked.self,
			}),
		forget: (folder) => memory().forget(folder),
		say,
		room: asked.room ?? roomShared(),
		lane: asked.lane,
		...sheds,
		// A checkout of its own, or its hypha's tree on a room, stays for
		// a carry of the session to take, whoever else is seated here.
		seated: givenBack === undefined ? sheds.seated : () => CARRIED_ON,
		noted: givenBack?.noted,
		// A carry of the session asks as it leaves: it is here, and says so.
		cameBack: givenBack === undefined ? cameBack : undefined,
	});
	if (ended === "unnamed") return ASKED_WRONGLY;
	return ended === "settled" ? 0 : 1;
}
