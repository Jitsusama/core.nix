/**
 * Heads that clash: a session told, by its own harness, which other
 * cells' unmerged work git can't join with its own as the two stand.
 *
 * Joel, 30 November: «have you been working on how we can have our
 * changes land easier? prevent conflicts, have cells not clobber each
 * other and stuff?» On 16 December two landings in 31 minutes each
 * voided twenty gates begun before them, and every clash of two heads
 * that week was found the same way: by the second to land, at its
 * rebase or its gate, after a run of every core had been spent on a
 * head that could not merge. A session was told of another only while
 * both edited one file within ten minutes on one board (lease.ts); of
 * work committed an hour before, on another machine, nothing spoke.
 *
 * What is already shared is enough to say it. A session's presence
 * names the trees it asked for, by repository and branch, to the
 * sessions a node tells of them (on a machine another made, those
 * beside it alone), and each hypha's record holds the open changes
 * its sessions proposed wherever the hypha is shared
 * (heads-recorded.ts); the repository's host lists the branch every
 * open change was proposed from, whichever machine its cell runs on
 * (heads-proposed.ts); the remote holds each pushed branch's
 * head. So a session with unmerged commits asks the remote for the
 * heads of the branches other cells hold in its repository, and asks
 * git whether its own head joins with each. A clash is told only for a
 * path both branches changed since they left the trunk and git can't
 * join: two heads that touch one file on different lines are said
 * nothing of, since nothing is theirs to settle. The same asking says
 * where the trunk itself has moved under the session's head.
 *
 * A path either head can't join with the trunk is left out of their
 * clash: it is that head's to mend against main whoever else changed
 * it, and its own cell is told so. The first session a harness told
 * (17 December) was named two cells whose heads stood 383 and 4,009
 * commits behind main, on one page neither could join main on; every
 * head that touched that page would have been named the same two.
 *
 * Nothing is stopped and nobody rules: the note names the cells, their
 * branches and the paths, and the rule they apply themselves. Only a
 * pushed head is seen, and a session with nothing unmerged asks the
 * remote nothing.
 */

import type { Exec } from "../core/exec/index.ts";
import { remoteTrunk } from "../core/work/tree-git.ts";
import { answeringTo } from "./address.ts";
import { isName } from "./one-line.ts";
import type { Presence } from "./presence.ts";

/** What a line of a quest's record says a telling of clashing heads was about. */
export const ABOUT_HEADS = "heads";

/** The most other branches one asking weighs, so a busy repository costs a bound. */
export const MOST_HEADS = 120;

/** The most clashing cells a note names, and paths of each; the rest are counted. */
export const MOST_CLASHES_SAID = 6;

/** The most paths a note names of one clash. */
export const MOST_PATHS_SAID = 4;

/** A cell holding a tree on a branch. */
export interface HeadCell {
	readonly address: string;
	/** The machine it runs on, when that is another one. */
	readonly machine?: string;
}

/** A branch other sessions hold trees on, in one repository. */
export interface OtherHead {
	readonly branch: string;
	/** The cells known on it; none where only its host named the branch. */
	readonly cells: readonly HeadCell[];
	/** The open change proposed from it, by its host's number, where read. */
	readonly change?: number;
}

/** Another branch whose head git can't join with this session's. */
export interface HeadClash extends OtherHead {
	/** The paths both changed that git can't join. */
	readonly paths: readonly string[];
}

/** Another branch that changes paths this session's does, joined or not. */
export interface SharedHead extends OtherHead {
	/** Its head, as a commit's id. */
	readonly head: string;
	/** The paths both changed since each left the trunk. */
	readonly paths: readonly string[];
}

/** What one asking found for a session's branch. */
export interface HeadsFound {
	readonly branch: string;
	/** The session's head, as a commit's id. */
	readonly head: string;
	/** The remote trunk's commit, where the remote was asked for it. */
	readonly trunk?: string;
	/** Paths of its own where the trunk has moved and git can't join. */
	readonly behind: readonly string[];
	readonly clashes: readonly HeadClash[];
	/** Every other branch that changes a path this one does. */
	readonly shared: readonly SharedHead[];
}

/** A branch as git and a note may name it: no space, no control, no option. */
export function isBranch(name: string): boolean {
	return (
		/^[A-Za-z0-9][A-Za-z0-9._/-]{0,199}$/.test(name) && !name.includes("..")
	);
}

/**
 * The branches other sessions hold trees on in `repo`, beside the
 * session's `own`, each with the cells on it by the address each signs
 * with. A session that ended for good is left out; one at rest is not,
 * since its head still lands.
 */
export function otherHeads(
	self: { readonly session: string },
	repo: string,
	own: ReadonlySet<string>,
	everyone: readonly Presence[],
): OtherHead[] {
	const cells = new Map<string, Map<string, HeadCell>>();
	for (const one of everyone) {
		if (one.session === self.session || one.ended !== undefined) continue;
		const address = answeringTo(one, everyone)[0];
		if (address === undefined) continue;
		for (const tree of one.trees ?? []) {
			const branch = tree.branch;
			if (tree.repo !== repo || branch === undefined) continue;
			if (own.has(branch) || !isBranch(branch)) continue;
			const on = cells.get(branch) ?? new Map<string, HeadCell>();
			on.set(address, {
				address,
				...(one.machine !== undefined && isName(one.machine)
					? { machine: one.machine }
					: {}),
			});
			cells.set(branch, on);
		}
	}
	return [...cells]
		.sort(([one], [other]) => one.localeCompare(other))
		.slice(0, MOST_HEADS)
		.map(([branch, on]) => ({
			branch,
			cells: [...on.values()].sort((one, other) =>
				one.address.localeCompare(other.address),
			),
		}));
}

/**
 * The branches of several readings as one, by name: each branch once,
 * with the cells every reading named on it. Past `MOST_HEADS` the
 * branches an earlier reading named are kept over a later one's, so
 * the reading that names only pushed branches goes first.
 */
export function joinedHeads(
	...readings: readonly (readonly OtherHead[])[]
): OtherHead[] {
	const cells = new Map<string, Map<string, HeadCell>>();
	const changes = new Map<string, number>();
	for (const one of readings.flat()) {
		const on = cells.get(one.branch) ?? new Map<string, HeadCell>();
		for (const cell of one.cells) {
			// The reading that names a cell's machine is kept over one that doesn't.
			if (!on.has(cell.address) || cell.machine !== undefined) {
				on.set(cell.address, cell);
			}
		}
		cells.set(one.branch, on);
		if (one.change !== undefined) changes.set(one.branch, one.change);
	}
	return [...cells]
		.slice(0, MOST_HEADS)
		.sort(([one], [other]) => one.localeCompare(other))
		.map(([branch, on]) => {
			const change = changes.get(branch);
			return {
				branch,
				cells: [...on.values()].sort((one, other) =>
					one.address.localeCompare(other.address),
				),
				...(change !== undefined ? { change } : {}),
			};
		});
}

const HEADS = "refs/heads/";
const ORIGIN = "refs/remotes/origin/";

/** The lines git said, less the empty ones. */
const linesOf = (text: string) =>
	text.split("\n").filter((line) => line !== "");

/**
 * What a pair of heads was found to clash on, kept by the two commits'
 * ids with a colon between, so an asking weighs again only a head that
 * moved; with a plus between, the paths the two both changed; and,
 * with the trunk's id after an at sign, those of the pair's paths the
 * other head can't join with that trunk.
 */
export type KeptClashes = Map<string, readonly string[]>;

/**
 * Where the head checked out at `checkout` stands against the trunk
 * and against `others`: nothing found where it holds no unmerged
 * commit, and no answer at all where the checkout has no remote trunk
 * or the remote can't be asked, which is no word that it joins.
 *
 * The remote is asked once for the heads, and once more for the
 * commits of those this checkout doesn't hold; every other asking is
 * of the checkout's own store.
 */
export async function headsFound(
	exec: Exec,
	checkout: string,
	branch: string,
	others: readonly OtherHead[],
	kept: KeptClashes = new Map(),
): Promise<HeadsFound | undefined> {
	const git = (...args: string[]) => exec("git", ["-C", checkout, ...args]);
	const trunkRef = await remoteTrunk(exec, checkout);
	if (trunkRef === undefined) return undefined;
	const mine = (await git("rev-parse", "--verify", "HEAD")).stdout.trim();
	if (!/^[0-9a-f]{40,64}$/.test(mine)) return undefined;
	// Nothing unmerged by what this checkout last heard of the trunk:
	// the remote is asked nothing.
	const joins: HeadsFound = {
		branch,
		head: mine,
		behind: [],
		clashes: [],
		shared: [],
	};
	const ahead = await git("rev-list", "--count", `${trunkRef}..${mine}`);
	if (ahead.code !== 0) return undefined;
	if (ahead.stdout.trim() === "0") return joins;

	const trunkName = trunkRef.slice(ORIGIN.length);
	const asked = await git(
		"ls-remote",
		"origin",
		`${HEADS}${trunkName}`,
		...others.map((one) => `${HEADS}${one.branch}`),
	);
	if (asked.code !== 0) return undefined;
	const heads = new Map(
		linesOf(asked.stdout).flatMap((line): [string, string][] => {
			const [id, ref] = line.split("\t");
			return id && ref?.startsWith(HEADS)
				? [[ref.slice(HEADS.length), id]]
				: [];
		}),
	);
	const trunk = heads.get(trunkName);
	if (trunk === undefined) return undefined;

	const wanted = [...new Set(heads.values())];
	const held = new Set(
		linesOf(
			(await git("rev-list", "--no-walk", "--ignore-missing", ...wanted))
				.stdout,
		),
	);
	const missing = [...heads].filter(([, id]) => !held.has(id));
	if (missing.length > 0) {
		const fetched = await git(
			"fetch",
			"--quiet",
			"--no-tags",
			"--no-write-fetch-head",
			"origin",
			...missing.map(([name]) => `${HEADS}${name}`),
		);
		if (fetched.code !== 0 && !held.has(trunk)) return undefined;
	}

	// What a branch changed since it left the trunk; none for one the
	// trunk holds or whose commits never came.
	const changedBy = async (head: string) => {
		const said = await git("diff", "--name-only", `${trunk}...${head}`);
		return said.code === 0 ? new Set(linesOf(said.stdout)) : new Set<string>();
	};
	// The paths git can't join of two commits, among `among`.
	const unjoined = async (
		one: string,
		other: string,
		among: ReadonlySet<string>,
	) => {
		const said = await git(
			"merge-tree",
			"--write-tree",
			"--name-only",
			"--no-messages",
			one,
			other,
		);
		if (said.code !== 1) return [];
		// The tree's id first, then the paths in conflict.
		return [...new Set(linesOf(said.stdout).slice(1))]
			.filter((path) => among.has(path))
			.sort();
	};

	const own = await changedBy(mine);
	if (own.size === 0) return joins;
	const behind = await unjoined(mine, trunk, own);
	const clashes: HeadClash[] = [];
	const shared: SharedHead[] = [];
	for (const other of others) {
		const head = heads.get(other.branch);
		if (head === undefined || head === mine) continue;
		const alike = `${mine}+${head}`;
		let both = kept.get(alike);
		if (both === undefined) {
			const theirs = await changedBy(head);
			both = [...own].filter((path) => theirs.has(path)).sort();
			kept.set(alike, both);
		}
		if (both.length === 0) continue;
		shared.push({ ...other, head, paths: both });
		const pair = `${mine}:${head}`;
		let paths = kept.get(pair);
		if (paths === undefined) {
			paths = await unjoined(mine, head, new Set(both));
			kept.set(pair, paths);
		}
		if (paths.length === 0) continue;
		// Where the other head can't join the trunk itself, weighed once
		// for the pair while the trunk stands.
		const stale = `${pair}@${trunk}`;
		let stuck = kept.get(stale);
		if (stuck === undefined) {
			stuck = await unjoined(trunk, head, new Set(paths));
			kept.set(stale, stuck);
		}
		const mains = new Set([...behind, ...stuck]);
		const between = paths.filter((path) => !mains.has(path));
		if (between.length > 0) clashes.push({ ...other, paths: between });
	}
	return { ...joins, trunk, behind, clashes, shared };
}

/**
 * The rule two cells whose heads clash settle by, as each is told it.
 * Joel, 26 November: «They always need to coordinate and collaborate,
 * but we can't slow down work», so the default costs neither a wait.
 */
export const HEADS_RULE =
	"The rule, which the cells apply and no hub or gate rules on: the head that lands first stands, and the other takes main in and mends those lines, so neither waits on the other and work goes on. Where one change undoes the other's, or both build the same thing, say so to that cell by mesh_send before more is built on it, agree which lands first or how the lines are shared, and say what was agreed with mesh_settle (with, about), which tool_search loads. What you can't settle between you goes to the network as a need (mesh_send to: need), never to a steward, an orchestrator or a gate for a ruling.";

/** Paths as a note names them: the first few, and how many more. */
function pathsSaid(paths: readonly string[]): string {
	const said = paths.slice(0, MOST_PATHS_SAID).join(", ");
	const more = paths.length - MOST_PATHS_SAID;
	return more > 0 ? `${said} and ${more} more` : said;
}

/**
 * How a session finds a cell its machine can't name, as it is told
 * where a clash names one by its change alone. It asks of what the
 * machines already keep and starts no cell's turn. The branch's name
 * is the surest words: a hypha's record names the branch of its tree,
 * where a change's number was said by none of 232 records read on one
 * machine (17 December).
 */
export const UNNAMED_CELL =
	"A cell named here by its change alone is one this machine hears nothing of: mesh_recall about that branch's name, or the change's title as review_see reads it, names the hyphae whose records say it and the cells on each. The one whose record names the branch holds it, and the rule is applied with that cell by its address.";

/** The cells on a branch, as a note names them: by its change where none is known. */
function cellsSaid(cells: readonly HeadCell[], change?: number): string {
	if (cells.length === 0) {
		return change === undefined
			? "a cell this machine hears nothing of"
			: `the cell that proposed #${change}`;
	}
	return cells
		.map((one) =>
			one.machine === undefined
				? one.address
				: `${one.address} (on ${one.machine})`,
		)
		.join(", ");
}

/**
 * What a session is told of where its head stands, or nothing where
 * git joins it with the trunk and with every other head asked of. Only
 * branch names, addresses, machine names, paths and counts fill it.
 */
export function headsSaid(found: HeadsFound): string | null {
	const { clashes, behind } = found;
	if (clashes.length === 0 && behind.length === 0) return null;
	const parts: string[] = [];
	if (clashes.length > 0) {
		const named = clashes
			.slice(0, MOST_CLASHES_SAID)
			.map(
				(one) =>
					`${cellsSaid(one.cells, one.change)}, on ${one.branch}: ${pathsSaid(one.paths)}`,
			)
			.join("; ");
		const more = clashes.length - MOST_CLASHES_SAID;
		const unnamed = clashes
			.slice(0, MOST_CLASHES_SAID)
			.some((one) => one.cells.length === 0);
		parts.push(
			`Git can't join this session's unmerged work on ${found.branch} with other cells' as the heads stand, found by this session's own harness from what each pushed: ${named}${more > 0 ? `; and ${more} more branches` : ""}.`,
			HEADS_RULE,
			...(unnamed ? [UNNAMED_CELL] : []),
		);
	}
	if (behind.length > 0) {
		parts.push(
			`Main has moved under ${found.branch} where git can't join the two: ${pathsSaid(behind)}. A gate judges them joined, so take main in (work rebase) before the next gate run.`,
		);
	}
	return parts.join(" ");
}

/** The addresses of every cell a finding's clashes name, each once. */
export function clashingCells(found: HeadsFound): string[] {
	return [
		...new Set(
			found.clashes.flatMap((one) => one.cells.map((cell) => cell.address)),
		),
	].sort();
}
