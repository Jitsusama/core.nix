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
 * It rests on three words, none of them a file in the hypha's
 * handover as it stands at the leaving, since a command in the
 * strict fence of any session of the hypha writes there, for as
 * long as the session is away and after.
 *
 * The carry that took the trees wrote down, in the machine's state,
 * each tree as it named it and the sum of its patch (left-by.ts).
 *
 * The arrival writes down what it was told ({@link noteArrival}).
 * It is ordered by the machine's node, so what it reads then is
 * what it was sent, as far as anything here can tell. It keeps, in
 * the machine's state (arrived-by.ts), the trees the done file it
 * came by says were `released` of the very carry this machine wrote
 * down as the session's last from here, each as that carry named
 * it. A word of another carry is kept by nobody: the tree released
 * there was then never the copy sent from here, as where its
 * arrival there was refused and an older tree stood at its place.
 *
 * The next carry from here lets them go ({@link givenBackHere},
 * {@link letGoGiven}). It reads those two words and nothing in the
 * handover. Each tree is let go by the settle that would have let
 * it go a day on, asked of that one tree (settle-here.ts) and
 * handed the carry's own word of it, and is carried no further. The
 * tree goes only where it stands as that carry left it: on its
 * branch, at its commit, with uncommitted changes of the same sum,
 * and nothing else live here standing in it. One that holds
 * anything since is kept, and carried on as it was before, so no
 * work is left behind by this. What the settle said of each is
 * answered to the carry, for the session to be told
 * (stayed-said.ts), and written in the record this machine keeps of
 * its settles (settle-temp.ts), where a carry that asked of none
 * says why too.
 *
 * A tree is asked of only where the work tool's records name the
 * session on it, and never the folder the session runs in or was
 * started in, nor one around either or around a tree the carry
 * still takes.
 *
 * Nothing here fails a carry: a tree that can't be asked of is
 * carried on, and a settle that throws leaves its own tree, and
 * those after it, among those carried.
 *
 * No command in the strict fence writes the machine's state. One in
 * the agent fence of a cloud room does, and is held by nothing
 * here: it has its session's own reach, the trees and the work
 * tool's records among it.
 *
 * What it leaves: a command that writes `released` into a done file
 * between its landing and the arrival's reading of it, or before
 * the share takes it on the machine that wrote it, is still read as
 * the session's word, and has a tree that stands as it was carried
 * let go. The trees go before the carry knows it will go, so one
 * refused after still let them go. A file git ignores that was
 * written in such a tree since the session came back goes with it,
 * as with any settle. A carry by a harness from before this wrote
 * nothing down, so its trees are carried on as before. And the
 * session's own pi, asked in a seat, sees only the processes of its
 * seat: one of another seat that stands in the tree and holds it by
 * no record is not seen.
 */

import { basename, dirname, sep } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { treesHeldByNow } from "../work-records.ts";
import { carryOf } from "./arrival-holds.ts";
import {
	arrivedBy,
	arrivedDir,
	type GivenBack,
	MOST_ARRIVED,
	noteArrived,
	type Took,
} from "./arrived-by.ts";
import type { Handover } from "./handover.ts";
import { folderAt, folderNamed } from "./held-once.ts";
import { type LeftBy, leftBy, leftDir } from "./left-by.ts";
import {
	dropReleased,
	type NotedIn,
	releasedDir,
	releasedIn,
} from "./released.ts";
import type { SettleLine } from "./settle.ts";
import { type Standing, settledHere } from "./settle-here.ts";
import { recorded, shedsHere } from "./settle-temp.ts";

/** Where the words a carry lets trees go by lie in the machine's state. */
export interface WordsIn extends NotedIn {
	/** Where each carry from here is written down (left-by.ts). */
	readonly left: string;
}

/** One arrival of a session, as it is written down for its next carry from here. */
export interface Arrival {
	/** The done file it came by, held to the session asked to arrive. */
	readonly handover: Handover;
	readonly home: string;
	/** Each tree it took: the folder it stands in here, and its name in that done file. */
	readonly took: readonly Took[];
	/** Where the words lie, where a test names them. */
	readonly dirs?: WordsIn;
}

/**
 * The trees `arrival`'s done file says were released of the carry
 * this machine wrote down as the session's last from here, as that
 * carry named them, or nothing where there are none: it says none,
 * or this machine wrote down no such carry of the session.
 */
function givenBackBy(arrival: Arrival, left: string): GivenBack | undefined {
	const { handover, home } = arrival;
	const released = releasedIn(handover);
	if (released.length === 0) return undefined;
	const own = leftBy(handover.session, left);
	if (own === undefined || own.quest !== handover.quest) return undefined;
	const taken = new Set(arrival.took.map((one) => folderAt(one.at)));
	const trees = new Set<string>();
	for (const one of released) {
		if (one.carry !== own.carry) continue;
		const tree = own.trees.find(({ tree }) => tree.path === one.path)?.tree;
		// One the arrival took again stands here as it came, not as it was left.
		if (tree === undefined || taken.has(folderNamed(tree.path, home))) {
			continue;
		}
		trees.add(tree.path);
	}
	return trees.size === 0 ? undefined : { carry: own.carry, trees: [...trees] };
}

/**
 * Writes down what `arrival` took and was told its session gave
 * back, for the work tool and the session's next carry from here,
 * and takes away the releases noted of the session, which its last
 * done file from here said. An arrival by a done file that says no
 * time, as an older harness's, takes away what the one before it
 * wrote. Never throws: an arrival that writes nothing down is one
 * nothing is released or let go by.
 */
export function noteArrival(arrival: Arrival): void {
	const { handover } = arrival;
	const { session } = handover;
	// The hypha's own done file is of trees no session held or released.
	if (session === handover.quest) return;
	const dirs = arrival.dirs ?? {
		released: releasedDir(),
		arrived: arrivedDir(),
		left: leftDir(),
	};
	dropReleased(session, dirs.released);
	try {
		const carry = carryOf(handover.at);
		const givenBack =
			carry === undefined ? undefined : givenBackBy(arrival, dirs.left);
		const took = arrival.took
			.slice(0, MOST_ARRIVED)
			.map(({ at, named }) => ({ at: folderAt(at), named }));
		noteArrived(
			session,
			carry === undefined
				? undefined
				: { carry, took, ...(givenBack === undefined ? {} : { givenBack }) },
			dirs.arrived,
		);
	} catch {
		// As the header says: nothing is then released or let go by it.
	}
}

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
	/** The folder the arrivals' notes lie in, where a test names it. */
	readonly arrived?: string;
	/** The folder the carries from here are written down in, where a test names it. */
	readonly left?: string;
	/** The folders the work tool's records name the session on, where a test says them. */
	readonly held?: (session: string) => Promise<readonly string[]>;
	/** Settles one tree of the session's earlier carry from here, where a test does. */
	readonly settles?: (tree: string) => Promise<readonly SettleLine[]>;
}

/** A tree the session gave back that a carry may let go. */
export interface Given {
	/** The tree as the carry was given it. */
	readonly tree: string;
	/** Its path as the carry that left it here named it. */
	readonly path: string;
}

/** The trees a carry may let go, and the word of the carry that left them. */
export interface GivenHere {
	readonly trees: readonly Given[];
	readonly noted: LeftBy;
}

/** Writes one line of a carry's asking in this machine's record of its settles. */
function written(asked: GivenBackAsked, line: SettleLine): void {
	const scratch = dirname(dirname(asked.into));
	const { state } = shedsHere(dirname(scratch), basename(asked.into)).temp;
	recorded(state, Date.now(), {
		hypha: asked.quest,
		session: asked.session,
		by: "a carry of trees released elsewhere",
		...line,
	});
}

/**
 * This machine's own word of the carry `given` was told of, for
 * `quest`, or why it holds none.
 */
function carryOfGiven(
	given: GivenBack,
	noted: LeftBy | undefined,
	quest: string,
): LeftBy | string {
	if (noted === undefined) {
		return "This machine holds no word of its own of the carry those trees went by, so none is let go and each is carried on.";
	}
	return noted.carry === given.carry && noted.quest === quest
		? noted
		: "This machine's own word is of another carry than the one those trees were released of, so none is let go and each is carried on.";
}

/**
 * Those of `asked.trees` the session's last arrival here was told
 * it gave back, with this machine's own word of the carry that left
 * them, or nothing where there are none: it was told of none, the
 * word is of another carry, or each is one the session runs in, was
 * started in, or holds another of the carry's trees inside. Why is
 * written in the record of settles where it was told of some. Never
 * throws.
 */
export function givenBackHere(asked: GivenBackAsked): GivenHere | undefined {
	const { home, session, quest } = asked;
	if (session === quest) return undefined;
	try {
		const given = arrivedBy(session, asked.arrived)?.givenBack;
		if (given === undefined || given.trees.length === 0) return undefined;
		const noted = carryOfGiven(given, leftBy(session, asked.left), quest);
		if (typeof noted === "string") {
			written(asked, { kind: "failed", why: noted });
			return undefined;
		}
		const at = (path: string) => folderNamed(path, home);
		const back = new Set(given.trees.map(at));
		const carried = new Map(asked.trees.map((tree) => [at(tree), tree]));
		// Where the session stands, and each tree the carry still takes:
		// one of those inside a tree let go would go with its folder.
		const stands = [
			...(asked.stands ?? []).map(at),
			...[...carried.keys()].filter((folder) => !back.has(folder)),
		];
		const trees = given.trees.flatMap((path) => {
			if (!noted.trees.some(({ tree }) => tree.path === path)) return [];
			const folder = at(path);
			const tree = carried.get(folder);
			const around = stands.some(
				(stood) => stood === folder || stood.startsWith(folder + sep),
			);
			return tree === undefined || around ? [] : [{ tree, path }];
		});
		return trees.length === 0 ? undefined : { trees, noted };
	} catch {
		// As the header says: what can't be asked of is carried on.
		return undefined;
	}
}

/** Settles `tree` alone, of `asked.session`'s earlier carry from here, and answers its lines. */
async function settledAlone(
	asked: GivenBackAsked,
	tree: string,
	noted: LeftBy,
	standing: Standing,
): Promise<readonly SettleLine[]> {
	const said: SettleLine[] = [];
	// `into` is <scratches>/<hypha>/handover/<this machine>: the settle
	// names the hypha and this machine by it, under the name the carry
	// writes by, whatever else this machine reads for its own.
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
		givenBack: { noted, standing },
	});
	return said;
}

/** What letting the trees a session gave back go came to. */
export interface LetGo {
	/** The trees, as the carry was given them, that are carried no further. */
	readonly gone: ReadonlySet<string>;
	/** What the settle said of each tree asked of, in order. */
	readonly lines: readonly SettleLine[];
}

/**
 * Lets go each of `given`'s trees that stands as this machine's
 * carry left it and that the work tool's records name the session
 * on, and writes what was said of each in the machine's record of
 * its settles. A tree let go before a settle throws stays let go.
 */
export async function letGoGiven(
	asked: GivenBackAsked,
	given: GivenHere,
): Promise<LetGo> {
	const { home, session } = asked;
	const gone = new Set<string>();
	const lines: SettleLine[] = [];
	// Who stands where is read once for them all, as one settle reads it.
	const standing: Standing = {};
	try {
		const held = new Set(
			(await (asked.held ?? treesHeldByNow)(session)).map((path) =>
				folderNamed(path, home),
			),
		);
		for (const one of given.trees) {
			if (!held.has(folderNamed(one.tree, home))) {
				lines.push({
					kind: "tree",
					path: one.path,
					did: "kept",
					why: "The work tool's records here don't name the session on it, so it is carried on.",
				});
				continue;
			}
			const said = await (asked.settles?.(one.path) ??
				settledAlone(asked, one.path, given.noted, standing));
			lines.push(...said);
			const went = said.some(
				(line) =>
					line.kind === "tree" &&
					line.path === one.path &&
					(line.did === "let go" || line.did === "gone"),
			);
			if (went) gone.add(one.tree);
		}
	} catch {
		// As the header says: its tree and those after it are carried on.
	}
	for (const line of lines) written(asked, line);
	return { gone, lines };
}
