/**
 * The tree a session left where its hypha cut it, on the session's
 * way back to that machine.
 *
 * A hypha's tree cut in a checkout's hidden folder of trees leaves
 * a cloud room named at a place of its own (along-placed.ts), and
 * stands on where it was cut, on its branch, until a settle lets it
 * go (stood-at.ts). A session carried straight back comes with that
 * branch, named at the place, before any settle: nothing stands at
 * the place, so its tree is cut there from the checkout, and the
 * tree left has the branch out. The arrival refused it for that, so
 * a session sent away and back within a minute landed nowhere.
 *
 * So the way back settles that one tree first, as a settle of the
 * session's leaving would (settle.ts): by this machine's own done
 * file of the leaving, it is let go where it is on its branch at the
 * commit carried, with the changes that went, nothing working in it
 * and no other session of its hypha seated here, and the place is
 * then cut as any is. A tree that holds more stays, and the arrival
 * refuses as it did, saying what the tree holds. Nothing is moved
 * from under anyone: what goes is what the carry took, and the tree
 * at the place is what the session was told to work in when it left.
 *
 * Which tree that is rests on more than a done file's word, which a
 * fenced command can write. It is the tree git says has the branch
 * out, in the checkout the place is cut from. This machine's done
 * file of the session's leaving, in its hypha's own folder, must
 * name it as where the tree at that place stood, on that branch. The
 * folder must be the one its hypha's own tree is cut in, under the
 * hypha's id (along-placed.ts's `cutFor`), and the place the one
 * name that tree is carried under (handed-name.ts). So no done file
 * sends another hypha's tree, or a tree under another folder, the
 * same way.
 *
 * Only on a cloud room, the one kind of machine a tree leaves so,
 * where a carry's git runs with a tree's own settings put aside
 * (room-git.ts) and no person works in a checkout.
 *
 * A machine asked before a carry is made (lands.ts) asks the same
 * judgement and lets nothing go. Its judgement reads the tree's
 * changes as a settle does, into an index of its own, on a git the
 * ask holds to its time.
 *
 * What it doesn't do: let a tree go for a done file written before
 * one said where a tree stood, one its hypha added under another
 * name than its id, or one of a session that wound its
 * branch back while away, whose tree is cut and then refused for the
 * branch as any is (left-here.ts). The hypha's own record still
 * lists the tree where it stood, as after any settle.
 */

import { basename, dirname } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { workingIn } from "../../core/internal/quest/workspace.ts";
import { alongPlace, cutFor } from "./along-placed.ts";
import {
	type ArrivalMemory,
	followed,
	type Holding,
	memoryOf,
} from "./arrival-holds.ts";
import type { Working } from "./earlier-tree.ts";
import {
	doneFileOf,
	type HandedTree,
	readHandover,
	underHome,
} from "./handover.ts";
import type { RoomTrees } from "./room-git.ts";
import { holderIn, type SettleLine, settleTo, wouldGo } from "./settle.ts";
import { hyphaOf } from "./settle-room-tree.ts";
import { shedsHere } from "./settle-temp.ts";
import { stoodOf } from "./stood-at.ts";

/** What a machine is handed that says whether another session of a hypha may run on it. */
export interface SeatedHere {
	/**
	 * Why a session of `hypha` other than `but` may run on this machine
	 * still, or nothing, asked before a tree its hypha's sessions share
	 * is let go; what the machine's own records say unless a test says
	 * otherwise.
	 */
	readonly seated?: (hypha: string, but: string) => string | undefined;
}

/** A machine a session comes back to, as far as the tree it left there is judged. */
interface ComesBack extends SeatedHere {
	readonly exec: Exec;
	readonly home: string;
	readonly session: string;
	/** The work tool's records here. */
	readonly memory: ArrivalMemory;
	/** The folder this machine writes its own carries of the session's hypha in. */
	readonly leftFrom?: string | undefined;
	/** The cloud room this machine is, if one. */
	readonly room?: RoomTrees | undefined;
	/** Whether a pi here runs the session by now; left out, one counts as running. */
	readonly runsHere?: (() => boolean) | undefined;
	/** What works in a folder here; left out, the machine is asked. */
	readonly working?: Working | undefined;
}

/** What became of the tree left, or would: it goes, or it stays, with the sentence that says so. */
type LeftGoes = { readonly goes: true } | { readonly stays: string };

/** Lets the tree left at `holder` go for the tree arriving at `place`, where it may. */
export type LetsLeftGo = (
	exec: Exec,
	tree: Pick<HandedTree, "branch">,
	place: string,
	holder: string,
) => Promise<LeftGoes | undefined>;

/**
 * The sentence an arrival adds for a tree left that stays. A settle
 * gives no reason only for a folder that is gone, and the tree is a
 * worktree git named a moment before.
 */
function stays(why: string | undefined): LeftGoes {
	const left = "It is the tree this session's carry left there";
	return {
		stays:
			why === undefined
				? `${left}, which is gone from there by now, though git still names it as holding the branch.`
				: `${left}, which stays: ${why}`,
	};
}

/**
 * The settle of the one tree this machine's leaving of the session
 * named at `place`, where that tree is the one at `holder`, on
 * `branch`, as the note above says; nothing where it isn't, or this
 * machine is no cloud room or knows no leaving.
 */
function settleOf(
	back: ComesBack,
	branch: string,
	place: string,
	holder: string,
) {
	const { exec, home, session, leftFrom, room, memory } = back;
	if (leftFrom === undefined || room === undefined) return undefined;
	const hypha = hyphaOf(leftFrom);
	const done = readHandover(doneFileOf(leftFrom, session));
	if (done?.session !== session || done.quest !== hypha) return undefined;
	const stands = followed(holder);
	const named = done.trees.some((tree) => {
		const stood = stoodOf(tree);
		if (stood === undefined || tree.branch !== branch) return false;
		const folder = underHome(stood, home);
		return (
			underHome(tree.path, home) === place &&
			followed(folder) === stands &&
			cutFor(stands, hypha) &&
			alongPlace(folder, hypha, dirname(place)) === place
		);
	});
	if (!named) return undefined;
	const holderOf = async (folder: string): Promise<string | undefined> => {
		const held = await holderIn(folder, {
			brokerHolds: async (one) => (await memory.otherHolders(one)).length,
			// What works there is asked below, as an arrival asks it, so
			// no process is read here for this one to be told from.
			cwds: async () => [],
			self: 0,
		});
		if (held !== undefined) return held;
		const [one] = (back.working ?? workingIn)(folder);
		if (one === undefined) return undefined;
		const who = typeof one === "number" ? `Process ${one}` : `Session ${one}`;
		return `${who} works inside it, so letting it go would pull its folder out from under it.`;
	};
	// Its scratches lie beside the hypha's, under the machine's own name.
	const seated =
		back.seated ??
		((of: string, but: string) =>
			shedsHere(dirname(dirname(dirname(leftFrom))), basename(leftFrom)).seated(
				of,
				but,
			));
	return {
		exec,
		from: leftFrom,
		session,
		home,
		room,
		tree: place,
		// Left unsaid, one counts as running, as wherever an arrival asks.
		runsHere: (back.runsHere ?? (() => true))(),
		holderOf,
		seated,
	};
}

/**
 * Whether the tree at `holder`, which has `branch` out, would be let
 * go for a tree arriving at `place` on that branch; nothing where it
 * is no tree the session left there so. It lets nothing go.
 */
export async function leftWouldGo(
	back: ComesBack,
	branch: string,
	place: string,
	holder: string,
): Promise<LeftGoes | undefined> {
	const settling = settleOf(back, branch, place, holder);
	if (settling === undefined) return undefined;
	const judged = await wouldGo(settling);
	return judged.goes ? { goes: true } : stays(judged.why);
}

/**
 * Lets the tree at `holder` go for a tree arriving at `place` on
 * `branch`, as {@link leftWouldGo} judges it, by a settle of that
 * one tree, which judges it anew; answers what became of it.
 */
async function leftLetGo(
	back: ComesBack,
	branch: string,
	place: string,
	holder: string,
): Promise<LeftGoes | undefined> {
	const settling = settleOf(back, branch, place, holder);
	if (settling === undefined) return undefined;
	const said: SettleLine[] = [];
	await settleTo({
		...settling,
		say: (line) => said.push(line),
		forget: (folder) => back.memory.forget(folder),
	});
	if (said.some((line) => line.kind === "tree" && line.did === "let go")) {
		return { goes: true };
	}
	const [why] = said.flatMap((line) =>
		(line.kind === "tree" || line.kind === "failed") && line.why !== undefined
			? [line.why]
			: [],
	);
	return stays(why);
}

/**
 * What lets a tree left go for the arrival `arriving` is handed for,
 * whose records `holding` names; nothing where the arrival writes no
 * tree down, so every such tree stays.
 */
export function letsLeftGo(
	arriving: Pick<
		ComesBack,
		"leftFrom" | "room" | "runsHere" | "working" | "seated"
	>,
	holding: Holding | undefined,
): LetsLeftGo | undefined {
	if (holding === undefined) return undefined;
	const { home, session } = holding;
	const memory = memoryOf(holding);
	return (exec, tree, place, holder) =>
		leftLetGo(
			{ ...arriving, exec, home, session, memory },
			tree.branch,
			place,
			holder,
		);
}
