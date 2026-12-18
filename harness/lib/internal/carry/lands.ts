/**
 * What this machine would refuse of a session's trees, asked before
 * the session quits where it runs.
 *
 * A carry has a session quit, then puts its trees in place on the
 * machine it goes to ([`arrive-tree.ts`](arrive-tree.ts)). A tree
 * refused there is refused once nothing runs the session: two were
 * so on 18 December, and ran nowhere for five and thirteen minutes.
 * Each was refused by what stood on the machine before the carry
 * began, which a look could have said.
 *
 * This is that look. It is handed what a done file would say of each
 * tree (its place, its origin, its branch and the commit it stands
 * at, whether it holds uncommitted changes and whether it is a
 * checkout of the session's own) and answers a sentence for each the
 * arrival would refuse by what stands here now. It judges by what
 * the arrival itself judges by ([`stands-there.ts`](stands-there.ts),
 * [`settle-tree.ts`](settle-tree.ts), [`room-tree.ts`](room-tree.ts),
 * [`earlier-tree.ts`](earlier-tree.ts)), so the two can't come to
 * differ by a rule written twice. It reads git and the work tool's
 * records, writes nothing, git's own index included, and asks no
 * origin anything.
 *
 * Another machine names the trees it reads and says whether their
 * session runs in a fence, and it runs as this machine's own account
 * in no fence. So a tree that doesn't stand guarded is read with its
 * repository's own settings put aside, whatever fence was named, and
 * not at all where they can't be ([`stands-there.ts`](stands-there.ts)).
 * And on a machine that keeps more than one realm, whose trees and
 * checkouts are the machine's and kept once for all of them, it reads
 * a tree only where the work tool's records name the session asked
 * for on it, and says of any other place only what the path alone
 * tells: a session of one realm learns nothing of another's trees.
 *
 * It can't say what only the carry settles, so an arrival may still
 * refuse a tree this said nothing of: a commit this machine doesn't
 * hold, what its origin gives, a tree whose changes can only be told
 * from the carried ones with the carried ones in hand, a branch that
 * moves between the ask and the arrival, and time or disk that runs
 * out. Where it can't tell, it says nothing.
 */

import { existsSync } from "node:fs";
import type { Exec } from "../../core/exec/index.ts";
import type { FenceKind } from "../../mesh/presence.ts";
import { isMachineName } from "../machine/machine.ts";
import { within } from "../sandbox/tree-git.ts";
import { arrivalMemory, followed } from "./arrival-holds.ts";
import { placedFor } from "./arrival-place.ts";
import type { TreesArriving } from "./arrive-tree.ts";
import { notOwnEarlier, type Working } from "./earlier-tree.ts";
import {
	flagIn,
	type HandedTree,
	helperIn,
	isHandedTree,
	underHome,
} from "./handover.ts";
import { gitIn, type ViewGit } from "./origin-view.ts";
import { type Room, standingAt } from "./room-tree.ts";
import { aheadHere, stoodAgainst } from "./settle-tree.ts";
import {
	changedThere,
	looksThere,
	noCloneFor,
	notTreeOf,
	sharedAt,
} from "./stands-there.ts";

/** One tree asked of: what a done file would say of it, and no file beside it. */
export interface AskedTree {
	/** Where it is, within home: `~/src/...`. */
	readonly path: string;
	readonly origin: string;
	readonly branch: string;
	/** The commit its branch stands at. */
	readonly head: string;
	/** Set where it holds changes no commit has. */
	readonly uncommitted?: true;
	/** Set where it is a checkout of the session's own. */
	readonly own?: true;
}

/** What a machine is asked: the trees a session would be carried to it with. */
export interface LandsAsked {
	/** The machine the session would leave. */
	readonly from: string;
	/** The fence its commands run under; left out for none. */
	readonly fence?: FenceKind;
	readonly trees: readonly AskedTree[];
}

/** The most an ask may hold, in bytes: some thousand trees, and no more to read than that. */
export const ASKED_MOST = 256 * 1024;

/** How an ask is put, said where one is put wrongly. */
const ASKED_HOW =
	'Hand it one JSON object on standard input: {"from": "<the machine the session would leave>", "fence": "fence" or "strict" (left out for none), "trees": [{"path", "origin", "branch", "head", "uncommitted": true (left out where clean), "own": true (left out where not)}]}.';

/**
 * What `text` asks, or why it asks nothing: it is too long, no JSON
 * object, names no machine, a fence that is none, or a tree a done
 * file couldn't name.
 */
export function landsAskedOf(text: string): LandsAsked | { why: string } {
	const no = (why: string) => ({ why: `${why} ${ASKED_HOW}` });
	if (Buffer.byteLength(text) > ASKED_MOST) {
		return no(`What it was handed is over ${ASKED_MOST} bytes.`);
	}
	let asked: unknown;
	try {
		asked = JSON.parse(text);
	} catch {
		return no("What it was handed is no JSON.");
	}
	if (typeof asked !== "object" || asked === null || Array.isArray(asked)) {
		return no("What it was handed is no JSON object.");
	}
	const { from, fence, trees } = asked as Record<string, unknown>;
	if (!isMachineName(from)) {
		return no("What it was handed names no machine the session would leave.");
	}
	if (fence !== undefined && fence !== "fence" && fence !== "strict") {
		return no("What it was handed names a fence that is neither.");
	}
	if (!Array.isArray(trees)) return no("What it was handed lists no trees.");
	const named: AskedTree[] = [];
	for (const one of trees as Record<string, unknown>[]) {
		const { uncommitted, ...tree } = one ?? {};
		const asTree = { ...tree, needs: [] };
		const plain =
			isHandedTree(asTree) &&
			asTree.bundle === undefined &&
			asTree.patch === undefined &&
			(uncommitted === undefined || uncommitted === true);
		if (!plain) {
			return no(
				`What it was handed lists a tree, the ${named.length + 1}. of them, that no done file could name.`,
			);
		}
		const { path, origin, branch, head } = asTree;
		named.push({
			path,
			origin,
			branch,
			head,
			...(uncommitted === true ? { uncommitted } : {}),
			...(asTree.own === true ? { own: true } : {}),
		});
	}
	return { from, ...(fence === undefined ? {} : { fence }), trees: named };
}

/** The machine asked, as its arrival would be handed it. */
export interface Landing extends Pick<TreesArriving, "session" | "fenceFor"> {
	readonly exec: Exec;
	readonly home: string;
	/** The work broker's trees here. */
	readonly trees: string;
	/** The work tool's records here. */
	readonly records: string;
	/** This machine's name, which each refusal opens with. */
	readonly machine: string;
	/**
	 * The folder a carry of the hypha from the machine asked of is
	 * handed over in here, which says the hypha a room's folder is
	 * marked for.
	 */
	readonly handover: string;
	/** On a room, the trees its sessions share and what an arrival makes them with. */
	readonly room?: Room;
	/** Whether a pi here runs the session by now. */
	readonly runsHere: () => boolean;
	/** Whether this machine keeps another realm's records beside this one's. */
	readonly manyRealms?: boolean;
	/** What works in a folder here; left out, the machine is asked. */
	readonly working?: Working;
	readonly now: () => Date;
}

/** Why a tree would be refused, and how each is said: what stands in the way, then a way past it. */
const SAID = {
	names:
		"names what git would read as an option or a program: rename its branch, or point its origin at an address git reaches itself.",
	place:
		"is no place a machine puts a carried tree: move the work to a tree the work tool cut, then carry.",
	held: "has its branch checked out in a checkout that shares it: carry to another machine.",
	among:
		"lies among the checkouts a fence guards, where none is made for a fenced session: carry to a machine that has it.",
	strict:
		"would be a clone, which a strict fence runs no git in: carry to a room, or to a machine with a guarded checkout of its origin.",
	unread:
		"couldn't be read inside the session's fence: carry to another machine.",
	other:
		"holds something that is no git tree of its own: carry to another machine.",
	origin: "holds a tree of another origin: carry to another machine.",
	changes:
		"holds a tree with changes no commit has, which an arrival never writes over: carry to another machine.",
	ahead:
		"holds its branch with commits the one to carry lacks: take them in first, or carry to another machine.",
	notOwn:
		"holds a tree that isn't this session's own to put aside: carry to another machine.",
	apart:
		"holds something that isn't the tree to carry, which a room's arrival never writes into: carry to another machine.",
} as const;

/** Why a tree would be refused. */
type Cause = keyof typeof SAID;

/** A refusal is one line of under this many bytes, as the node that passes it on holds it to. */
const REFUSAL_UNDER = 240;

/** What a place cut short opens with. */
const CUT = "…";

/**
 * The refusal of the tree placed at `place` on `machine` for
 * `cause`: the machine, the tree's place, what stands in its way and
 * a way past it. A place too long for the line is cut from its
 * start, so the tree's own name and the way past stay whole.
 */
export function refusalOf(
	machine: string,
	place: string,
	cause: Cause,
): string {
	const said = (at: string) => `${machine}: ${at} ${SAID[cause]}`;
	const over = Buffer.byteLength(said(place)) - (REFUSAL_UNDER - 1);
	if (over <= 0) return said(place);
	// Cut by characters until its bytes fit, never through one.
	const letters = [...place];
	let from = 1;
	while (
		from < letters.length &&
		Buffer.byteLength(said(CUT + letters.slice(from).join(""))) >= REFUSAL_UNDER
	) {
		from += 1;
	}
	return said(CUT + letters.slice(from).join(""));
}

/**
 * Each refusal this machine's arrival would make of `asked`'s trees
 * by what stands here now, in the order asked; none where it would
 * refuse none, or can't tell.
 */
export async function landsRefusals(
	landing: Landing,
	asked: LandsAsked,
): Promise<string[]> {
	const refusals: string[] = [];
	for (const tree of asked.trees) {
		const cause = await causeOf(landing, asked.fence, tree);
		if (cause !== undefined) {
			refusals.push(refusalOf(landing.machine, tree.path, cause));
		}
	}
	return refusals;
}

/** Whether the work tool's records here name the session asked for on the tree at `path`; not where they can't be read. */
function namesSession(landing: Landing, path: string): boolean {
	const lies = followed(path);
	try {
		return arrivalMemory(landing.records, landing.session)
			.recall()
			.some(
				(one) =>
					(one.path === path || followed(one.path) === lies) &&
					Array.isArray(one.sessions) &&
					one.sessions.includes(landing.session),
			);
	} catch {
		// Unread, so nothing says the tree is the session's.
		return false;
	}
}

/** Why `landing`'s arrival would refuse `asked`, by what stands there now; nothing where it wouldn't or that can't be told. */
async function causeOf(
	landing: Landing,
	named: FenceKind | undefined,
	asked: AskedTree,
): Promise<Cause | undefined> {
	const { exec, home, trees, room } = landing;
	const { uncommitted, ...said } = asked;
	const tree: HandedTree = { ...said, needs: [] };
	if (flagIn(tree) !== undefined || helperIn(tree) !== undefined) {
		return "names";
	}
	const path = underHome(tree.path, home);
	const placed = placedFor(path, home, trees, room?.trees, landing.handover);
	if ("refused" in placed) return "place";
	// A tree that stands there changed, at the commit of one that is
	// carried changed, stands as carried only where its changes are the
	// carried ones, which no ask holds: it is taken as carried, so
	// nothing is refused on a guess.
	const asCarried = async (git: ViewGit): Promise<boolean> => {
		const stood = await stoodAgainst(git, tree);
		if (stood === "elsewhere") return false;
		return uncommitted === true ? stood === "changed" : stood === "clean";
	};
	// The carried head is here only where this machine holds it already.
	const ahead = async (git: ViewGit): Promise<Cause | undefined> =>
		(await git.ok("cat-file", "-e", `${tree.head}^{commit}`)) &&
		(await aheadHere(git, tree)) !== undefined
			? "ahead"
			: undefined;
	const stands = existsSync(
		room !== undefined && placed.lies === "room" ? placed.at : path,
	);
	const fence = landing.fenceFor?.(landing.session, named);
	if (landing.manyRealms === true && !(stands && namesSession(landing, path))) {
		// Only what the path alone tells: whether a clone may be made there.
		return stands || room !== undefined
			? undefined
			: noCloneFor(
					fence !== undefined,
					fence?.strict,
					placed.lies === "checkouts",
				);
	}
	if (room !== undefined && placed.lies === "room") {
		if (!stands) return undefined;
		const first = await standingAt(
			exec,
			tree,
			placed.at,
			room,
			asCarried,
			(seen, builtOn) =>
				notOwnEarlier(
					{
						records: landing.records,
						session: landing.session,
						// No carry is made yet, so none it could be has arrived.
						carry: landing.now().toISOString(),
						memory: arrivalMemory(landing.records, landing.session),
					},
					path,
					placed.at,
					landing.runsHere,
					landing.working,
					seen,
					builtOn,
				),
		);
		if (first?.stays === undefined) return undefined;
		return first.behind ? "notOwn" : "apart";
	}
	if (!stands) {
		if (within(path, trees)) {
			const { checkout, holder } = await sharedAt(exec, tree, path, home);
			if (holder !== undefined && tree.own !== true) return "held";
			if (checkout !== undefined && holder === undefined) {
				return ahead(gitIn(exec, checkout));
			}
		}
		return noCloneFor(
			fence !== undefined,
			fence?.strict,
			placed.lies === "checkouts",
		);
	}
	const git = looksThere(exec, path, home);
	// Its own settings can't be put aside, so nothing of it is read.
	if (git === undefined) return undefined;
	const another = await notTreeOf(git, path, tree.origin);
	if (another !== undefined) return another.is;
	if (await asCarried(git)) return undefined;
	if (await changedThere(git)) return "changes";
	return ahead(git);
}
