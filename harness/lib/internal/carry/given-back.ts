/**
 * Letting go, as a session is carried on from this machine, of the
 * copies here of trees it released on the machine it came back from.
 *
 * A session that returns to a machine it left inside the day finds
 * the copies its earlier carry left, still its own by the work
 * tool's records, since that machine's node settles a carry only a
 * day on (settle.ts). Trees it released meanwhile on the other
 * machine stood here all the same, and its next carry from here took
 * each along again: released there, back there (released.ts says
 * the case).
 *
 * So a carry from here asks first which of the trees it is given
 * the session gave back: those the done file it last arrived by
 * says it `released`. Each is let go here by the settle that would
 * have let it go a day on, asked of that one tree (settle-here.ts),
 * and is carried no further. That settle holds the tree against this
 * machine's own earlier done file of the session, so it goes only
 * where it stands as that carry left it: on its branch, at its
 * commit, with the same uncommitted changes, and nothing else live
 * here standing in it. One that holds anything since is kept, and
 * carried on as it was before, so no work is left behind by this.
 *
 * A done file lies where a fenced command of the hypha writes, the
 * one that says `released` and this machine's own alike. So a tree
 * is asked of only where the work tool's records, which no such
 * command writes, name the session on it; where this machine's own
 * done file names it; where the done file the session arrived by
 * names no such tree among those it brought; and where that done
 * file says it was written after this machine's own, so a word from
 * before the session last left here is never acted on. Each says
 * when by its own `at`, its writer's clock, and not by the file's
 * time, which a share that lays an old file again would move. What
 * a forged word can then do is have a tree of the session's own let
 * go where it stands exactly as a done file here says, which the
 * command that forged it could have emptied itself.
 *
 * Nothing here fails a carry: a tree that can't be asked of, or a
 * settle that throws, leaves the tree among those carried.
 */

import { lstatSync, readdirSync } from "node:fs";
import { basename, dirname, join, sep } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { isMachineName } from "../machine/machine.ts";
import { treesHeldByNow } from "../work-records.ts";
import { carryOf } from "./arrival-holds.ts";
import { doneFileOf, type Handover, readHandover } from "./handover.ts";
import { folderNamed } from "./held-once.ts";
import { releasedIn } from "./released.ts";
import type { SettleLine } from "./settle.ts";
import { settledHere } from "./settle-here.ts";

/** One carry's trees, asked which the session gave back. */
export interface GivenBackAsked {
	readonly exec: Exec;
	readonly home: string;
	/** This machine's handover folder for the hypha, as the carry writes into. */
	readonly into: string;
	readonly quest: string;
	readonly session: string;
	/** The trees the carry is given, by their folders here. */
	readonly trees: readonly string[];
	/**
	 * Folders no tree at or around is let go: the one the session
	 * runs in and the checkout it was started in, which the carry
	 * names apart from its trees.
	 */
	readonly stands?: readonly string[];
	/** The folders the work tool's records name the session on, where a test says them. */
	readonly held?: (session: string) => Promise<readonly string[]>;
	/** Settles one tree of the session's earlier carry from here, where a test does. */
	readonly settles?: (tree: string) => Promise<readonly SettleLine[]>;
}

/**
 * The most machines' folders of one handover that are looked in for
 * the done file a session arrived by. A hypha's sessions cross a
 * handful of machines; a fenced command can make any number.
 */
const MOST_MACHINES = 256;

/**
 * The largest done file read here, in bytes: one names a session's
 * trees in a few kilobytes, and the share takes files to 64 MiB,
 * which read whole would hold the thread a carry runs on.
 */
const LARGEST_DONE = 1024 * 1024;

/**
 * The done file of `session` under `quest` in `dir`, with when it
 * says it was written; nothing where it says no time, as an older
 * harness's says none.
 */
function doneIn(
	dir: string,
	session: string,
	quest: string,
): { readonly done: Handover; readonly at: number } | undefined {
	const file = doneFileOf(dir, session);
	try {
		const stats = lstatSync(file);
		if (!stats.isFile() || stats.size > LARGEST_DONE) return undefined;
	} catch {
		// None there, or not to be looked at: no done file to read.
		return undefined;
	}
	const done = readHandover(file);
	if (done?.session !== session || done.quest !== quest) return undefined;
	const at = Date.parse(carryOf(done.at) ?? "");
	return Number.isNaN(at) ? undefined : { done, at };
}

/**
 * The done file `session` last arrived here by: the newest another
 * machine wrote of it into the handover `into` lies in, where that
 * is newer than this machine's own `left`. Nothing where it arrived
 * by none since it last left.
 */
function arrivedBy(
	into: string,
	session: string,
	quest: string,
	left: number,
): Handover | undefined {
	let machines: string[];
	try {
		machines = readdirSync(dirname(into));
	} catch {
		// No handover to list: it arrived by nothing read here.
		return undefined;
	}
	const here = basename(into);
	let newest: { readonly done: Handover; readonly at: number } | undefined;
	for (const machine of machines.sort().slice(0, MOST_MACHINES)) {
		if (machine === here || !isMachineName(machine)) continue;
		const one = doneIn(join(dirname(into), machine), session, quest);
		if (one !== undefined && one.at > (newest?.at ?? left)) newest = one;
	}
	return newest?.done;
}

/** Settles `tree` alone, of `asked.session`'s earlier carry from here, and answers its lines. */
async function settledAlone(
	asked: GivenBackAsked,
	tree: string,
): Promise<readonly SettleLine[]> {
	const said: SettleLine[] = [];
	// `into` is <scratches>/<hypha>/handover/<this machine>, and the
	// settle reads the done file there: under the name the carry writes
	// by, whatever else this machine reads for its own.
	const scratch = dirname(dirname(asked.into));
	const here = basename(asked.into);
	await settledHere({
		exec: asked.exec,
		home: asked.home,
		workspaces: dirname(scratch),
		hypha: basename(scratch),
		session: asked.session,
		names: { record: here, hostname: here, recordAt: "", keptAt: "" },
		tree,
		say: (line) => said.push(line),
		// No process is passed over: one that works inside the tree keeps
		// it, the carrying one too, and a kept tree is carried on.
		self: 0,
		givenBack: true,
	});
	return said;
}

/**
 * `asked.trees` without those the session gave back on the machine
 * it came from that were let go here, in their order. Every tree
 * where the session arrived by no done file that says any, or this
 * machine wrote none of it.
 */
export async function withoutGivenBack(
	asked: GivenBackAsked,
): Promise<string[]> {
	const { home, into, session, quest } = asked;
	const trees = [...asked.trees];
	// The hypha's own done file is of trees no session held or released.
	if (session === quest) return trees;
	try {
		const own = doneIn(into, session, quest);
		if (own === undefined) return trees;
		const came = arrivedBy(into, session, quest, own.at);
		if (came === undefined) return trees;
		const at = (path: string) => folderNamed(path, home);
		const brought = new Set(came.trees.map(({ path }) => at(path)));
		// Each tree this machine's own carry left, as its done file names it.
		const left = new Map(own.done.trees.map(({ path }) => [at(path), path]));
		const released = new Set(
			releasedIn(came)
				.map(at)
				.filter((one) => left.has(one) && !brought.has(one)),
		);
		const stands = (asked.stands ?? []).map(at);
		const given = trees.filter((tree) => {
			const folder = at(tree);
			return (
				released.has(folder) &&
				!stands.some((one) => one === folder || one.startsWith(folder + sep))
			);
		});
		if (given.length === 0) return trees;
		const held = new Set(
			(await (asked.held ?? treesHeldByNow)(session)).map(at),
		);
		const gone = new Set<string>();
		for (const tree of given) {
			const folder = at(tree);
			if (!held.has(folder)) continue;
			const said = await (asked.settles?.(folder) ??
				settledAlone(asked, folder));
			const place = left.get(folder);
			const went = said.some(
				(line) =>
					line.kind === "tree" &&
					line.path === place &&
					(line.did === "let go" || line.did === "gone"),
			);
			if (went) gone.add(tree);
		}
		return trees.filter((tree) => !gone.has(tree));
	} catch {
		// As the header says: what can't be asked of is carried on.
		return trees;
	}
}
