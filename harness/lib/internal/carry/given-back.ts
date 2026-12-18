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
 * It is done in two halves, since the word comes in a done file,
 * which lies where a fenced command of any session of the hypha
 * writes, and this machine's own done file lies there too.
 *
 * The arrival writes the word down ({@link noteArrival}). It is
 * ordered by the machine's node and runs outside every fence, so
 * what it reads then is what it was sent, as far as anything here
 * can tell. It keeps, in the machine's state (arrived-by.ts), the
 * trees the done file it came by says were `released` of the very
 * carry this machine's own done file is of, each named as that own
 * done file names it, with how that file and each tree's patch
 * stood. A word of another carry than the one that file is of is
 * kept by nobody: the tree released there was then never the copy
 * sent from here, as where its arrival there was refused and an
 * older tree stood at its place.
 *
 * The next carry from here lets them go ({@link givenBackHere},
 * {@link letGoGiven}). It reads the arrival's word and no done file
 * of another machine, and acts only while this machine's own done
 * file and those patches stand as the arrival found them, so
 * neither was written since. Each tree is let go by the settle that
 * would have let it go a day on, asked of that one tree
 * (settle-here.ts), and is carried no further. That settle holds
 * the tree against this machine's own done file, so it goes only
 * where it stands as that carry left it: on its branch, at its
 * commit, with the same uncommitted changes, and nothing else live
 * here standing in it. One that holds anything since is kept, and
 * carried on as it was before, so no work is left behind by this.
 * What the settle said of each is answered to the carry and written
 * in the record this machine keeps of its settles (settle-temp.ts).
 *
 * A tree is asked of only where the work tool's records, which no
 * fenced command writes, name the session on it, and never the
 * folder the session runs in or was started in, nor one around
 * either.
 *
 * Nothing here fails a carry: a tree that can't be asked of is
 * carried on, and a settle that throws leaves its own tree, and
 * those after it, among those carried.
 *
 * What it leaves: a command that writes a done file between its
 * landing and the arrival's reading of it, or before the share
 * takes it on the machine that wrote it, is still read as the
 * carry's word. The trees go before the carry knows it will go, so
 * one refused after still let them go. A file git ignores that was
 * written in such a tree since the session came back goes with it,
 * as with any settle. And the session's own pi, asked in a seat,
 * sees only the processes of its seat: one of another seat that
 * stands in the tree and holds it by no record is not seen.
 */

import { basename, dirname, join, sep } from "node:path";
import type { Exec } from "../../core/exec/index.ts";
import { namesHere } from "../machine/machine.ts";
import { treesHeldByNow } from "../work-records.ts";
import { carryOf } from "./arrival-holds.ts";
import {
	arrivedBy,
	arrivedDir,
	type GivenBack,
	type GivenTree,
	MOST_ARRIVED,
	noteArrived,
	standingOf,
	type Took,
} from "./arrived-by.ts";
import { doneFileOf, type Handover, readHandover } from "./handover.ts";
import { folderAt, folderNamed } from "./held-once.ts";
import {
	dropReleased,
	type NotedIn,
	releasedDir,
	releasedIn,
} from "./released.ts";
import type { SettleLine } from "./settle.ts";
import { handoverHere, type Standing, settledHere } from "./settle-here.ts";
import { recorded, shedsHere } from "./settle-temp.ts";

/** One arrival of a session, as it is written down for its next carry from here. */
export interface Arrival {
	/** The done file it came by, held to the session asked to arrive. */
	readonly handover: Handover;
	/** The handover folder that file lies in: `<scratches>/<hypha>/handover/<machine>`. */
	readonly from: string;
	readonly home: string;
	/** Each tree it took: the folder it stands in here, and its name in that done file. */
	readonly took: readonly Took[];
	/** This machine's own handover folder for the hypha, where a test names it. */
	readonly own?: string;
	/** Where the notes lie, where a test names them. */
	readonly dirs?: NotedIn;
}

/**
 * This machine's own handover folder for the hypha whose handover
 * `from` lies in, as its settle finds it (settle-here.ts), or
 * nothing where its name can't be told.
 */
function ownHandover(from: string, session: string): string | undefined {
	const scratch = dirname(dirname(from));
	const found = handoverHere(
		dirname(scratch),
		basename(scratch),
		session,
		namesHere(),
	);
	return "untold" in found ? undefined : found.from;
}

/**
 * The trees `arrival`'s done file says were released of the carry
 * this machine's own done file is of, as that file names them, or
 * nothing where there are none: it says none, this machine wrote no
 * done file of the session, or that file changed as it was read.
 */
function givenBackBy(arrival: Arrival): GivenBack | undefined {
	const { handover, from, home } = arrival;
	const { session } = handover;
	const released = releasedIn(handover);
	if (released.length === 0) return undefined;
	const own = arrival.own ?? ownHandover(from, session);
	if (own === undefined || own === from) return undefined;
	const file = doneFileOf(own, session);
	const done = standingOf(file);
	const left = done === undefined ? undefined : readHandover(file);
	if (left?.session !== session || left.quest !== handover.quest) {
		return undefined;
	}
	const carry = carryOf(left.at);
	if (carry === undefined || standingOf(file) !== done) return undefined;
	const taken = new Set(arrival.took.map((one) => folderAt(one.at)));
	const trees = new Map<string, GivenTree>();
	for (const one of released) {
		if (one.carry !== carry) continue;
		const tree = left.trees.find(({ path }) => path === one.path);
		// One the arrival took again stands here as it came, not as it was left.
		if (tree === undefined || taken.has(folderNamed(tree.path, home))) {
			continue;
		}
		if (tree.patch === undefined) {
			trees.set(tree.path, { path: tree.path });
			continue;
		}
		const patch = standingOf(join(own, tree.patch));
		if (patch !== undefined) trees.set(tree.path, { path: tree.path, patch });
	}
	return trees.size === 0 || done === undefined
		? undefined
		: { file, done, carry, trees: [...trees.values()] };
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
	};
	dropReleased(session, dirs.released);
	try {
		const carry = carryOf(handover.at);
		const givenBack = carry === undefined ? undefined : givenBackBy(arrival);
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
	/** The folders the work tool's records name the session on, where a test says them. */
	readonly held?: (session: string) => Promise<readonly string[]>;
	/** Settles one tree of the session's earlier carry from here, where a test does. */
	readonly settles?: (tree: string) => Promise<readonly SettleLine[]>;
}

/** A tree the session gave back that a carry may let go. */
export interface Given {
	/** The tree as the carry was given it. */
	readonly tree: string;
	/** Its path as this machine's own done file names it. */
	readonly path: string;
}

/**
 * Those of `asked.trees` the session's last arrival here was told
 * it gave back, where this machine's own done file and their
 * patches stand as that arrival found them. None where it was told
 * of none, and never one the session runs in or was started in.
 * Never throws.
 */
export function givenBackHere(asked: GivenBackAsked): Given[] {
	const { home, into, session, quest } = asked;
	if (session === quest) return [];
	try {
		const noted = arrivedBy(session, asked.arrived)?.givenBack;
		const file = doneFileOf(into, session);
		if (noted?.file !== file || standingOf(file) !== noted.done) return [];
		const own = readHandover(file);
		if (own?.session !== session || own.quest !== quest) return [];
		if (carryOf(own.at) !== noted.carry) return [];
		// Read again once it is read: one written meanwhile stands otherwise.
		if (standingOf(file) !== noted.done) return [];
		const at = (path: string) => folderNamed(path, home);
		const stands = (asked.stands ?? []).map(at);
		const given = new Map(asked.trees.map((tree) => [at(tree), tree]));
		return noted.trees.flatMap((one) => {
			const left = own.trees.find(({ path }) => path === one.path);
			if (left === undefined) return [];
			const patch =
				left.patch === undefined
					? undefined
					: standingOf(join(into, left.patch));
			if (patch !== one.patch) return [];
			const folder = at(one.path);
			const tree = given.get(folder);
			const around = stands.some(
				(stood) => stood === folder || stood.startsWith(folder + sep),
			);
			return tree === undefined || around ? [] : [{ tree, path: one.path }];
		});
	} catch {
		// As the header says: what can't be asked of is carried on.
		return [];
	}
}

/** Settles `tree` alone, of `asked.session`'s earlier carry from here, and answers its lines. */
async function settledAlone(
	asked: GivenBackAsked,
	tree: string,
	standing: Standing,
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
		givenBack: standing,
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
 * Lets go each of `given` that stands as this machine's carry left
 * it and that the work tool's records name the session on, and
 * writes what the settle said of each in the machine's record of
 * its settles. A tree let go before a settle throws stays let go.
 */
export async function letGoGiven(
	asked: GivenBackAsked,
	given: readonly Given[],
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
		for (const one of given) {
			if (!held.has(folderNamed(one.tree, home))) continue;
			const said = await (asked.settles?.(one.path) ??
				settledAlone(asked, one.path, standing));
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
	const scratch = dirname(dirname(asked.into));
	const { state } = shedsHere(dirname(scratch), basename(asked.into)).temp;
	for (const line of lines) {
		recorded(state, Date.now(), {
			hypha: asked.quest,
			session,
			by: "a carry of trees released elsewhere",
			...line,
		});
	}
	return { gone, lines };
}
