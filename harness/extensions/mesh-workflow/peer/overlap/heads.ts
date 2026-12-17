/**
 * A session told where its unmerged head clashes with other cells', by
 * its own harness, as a standing note (lib/mesh/heads.ts).
 *
 * The asking runs beside the session, never in its way: it is begun
 * before a run and as one ends, off the prompt's path, and what it
 * found is said at the next prompt. It is begun again only once the
 * session's head has moved or a quarter of an hour has passed, since
 * each asking of a branch with unmerged commits is a call to the
 * remote, and a fleet's worth of sessions share one.
 *
 * The first time a session is told of a cell, that is a line of its
 * quest's record, as for a shared quest (overlaps.ts), so a measure
 * reads that the harness found the clash before a merge did.
 *
 * Other cells' branches are read three ways and joined: from the trees
 * each presence names, from the open changes each hypha's record
 * holds (lib/mesh/heads-recorded.ts), which reaches a cell whose
 * hypha this machine keeps, and from the open changes the
 * repository's host lists (lib/mesh/heads-proposed.ts), which reaches
 * every cell that proposed one and names none. The host is asked only
 * for a tree whose head holds unmerged commits, by the same command
 * road as the tree's git. The session's own trees are those it asked for and those
 * its hypha's record names on this machine.
 *
 * A clash with a branch the host alone named has no cell to tell of,
 * so the session's node is asked which hypha's record holds that
 * change (lib/mesh/heads-holders.ts), once a change, and the cells on
 * it are named where one does.
 *
 * A fenced session writes its tree's git settings and the record that
 * names the tree, and git runs what those settings name. So where the
 * session has a fence, the git of its trees runs inside it, as an
 * arrival's does (lib/internal/carry/fenced-git.ts): it reaches what
 * the session's own commands reach and no more. Where the fence can't
 * be laid nothing is asked out here, and the note says nothing.
 *
 * The same asking says which files many cells' heads change that this
 * session's changes most (lib/mesh/crowded.ts), kept the same way.
 */

import { join } from "node:path";
import { type Exec, spawnExec } from "../../../../lib/core/exec/index.ts";
import { remoteTrunk } from "../../../../lib/core/work/tree-git.ts";
import { arrivalFence } from "../../../../lib/internal/carry/arrival-fence.ts";
import {
	type FenceAt,
	fencedExec,
} from "../../../../lib/internal/carry/fenced-git.ts";
import { keptTreesHeldBy } from "../../../../lib/internal/work-records.ts";
import { askChemosense } from "../../../../lib/mesh/chemosense.ts";
import {
	ABOUT_CROWDED,
	type CrowdedPath,
	crowdedCells,
	crowdedFound,
	crowdedSaid,
} from "../../../../lib/mesh/crowded.ts";
import {
	ABOUT_HEADS,
	clashingCells,
	type HeadCell,
	type HeadClash,
	type HeadsFound,
	headsFound,
	headsSaid,
	joinedHeads,
	type KeptClashes,
	MOST_CLASHES_SAID,
	type OtherHead,
	otherHeads,
} from "../../../../lib/mesh/heads.ts";
import {
	changeHolders,
	type HolderAsk,
} from "../../../../lib/mesh/heads-holders.ts";
import { proposedHeads } from "../../../../lib/mesh/heads-proposed.ts";
import {
	recordedBranches,
	recordedHeads,
	recordedTrees,
} from "../../../../lib/mesh/heads-recorded.ts";
import { askHypha, askHyphaOfNode } from "../../../../lib/mesh/hyphae.ts";
import { nodeSocket } from "../../../../lib/mesh/node.ts";
import {
	keepOverlap,
	MOST_WITH,
	overlapsOf,
} from "../../../../lib/mesh/overlap.ts";
import type { Presence } from "../../../../lib/mesh/presence.ts";
import { heldTreeAt } from "../../../../lib/mesh/scope.ts";
import { workerSocket } from "../../../../lib/mesh/worker-socket.ts";
import type { StandingContextWording } from "../../../../lib/prompt/standing.ts";

/** How the note reads in the prompt and as a change. */
export const HEADS_STAND: StandingContextWording = {
	customType: "mesh-heads",
	inPrompt: (text) => `\n\n[Heads] ${text}`,
	changed: (text) =>
		`[Heads] Now: ${text ?? "git joins this session's unmerged work with main and with every other cell's head it could read."} This supersedes what was said of heads earlier.`,
};

/** How long an asking stands while the session's heads haven't moved. */
export const HEADS_ASKED_EVERY_MS = 15 * 60 * 1000;

/** How long one git command of an asking may take. */
const GIT_WITHIN_MS = 60 * 1000;

/** How long the session's node has for one answer about who holds a change. */
const NODE_WITHIN_MS = 10 * 1000;

/** The most trees of one session an asking weighs. */
const MOST_TREES = 4;

/**
 * The most changes one asking asks the node the cells of. A machine's
 * link takes thirty such asks a minute for every session on it, a
 * recall's and a need's among them, so an asking takes two.
 */
const MOST_CHANGES_ASKED = 2;

/** A change of a repository whose cells are asked for. */
interface ChangeAsked {
	readonly repo: string;
	readonly branch: string;
	readonly change: number;
}

/**
 * The session's own node, asked at the worker socket where the
 * machine names one and else at the socket its realm's node serves.
 */
const atNode: HolderAsk = {
	sense: (words, most) =>
		askChemosense(workerSocket() ?? nodeSocket(), words, most, NODE_WITHIN_MS),
	read: (hypha, document) => {
		const worker = workerSocket();
		return worker === undefined
			? askHyphaOfNode(nodeSocket(), hypha, document, NODE_WITHIN_MS)
			: askHypha(worker, hypha, document, NODE_WITHIN_MS);
	},
};

/** What a session's reading of its heads gives the wiring. */
export interface Heads {
	/** Begin an asking where one is due; never waits on it. */
	look(): void;
	/** The asking under way, if any, for a test to wait on. */
	looking(): Promise<void> | undefined;
	/** What the session is told now, or nothing. */
	said(): string | null;
}

/** What of a peer's state an asking reads. */
export interface HeadsOf {
	readonly peer:
		| {
				readonly session: string;
				readonly quest?: string;
				readonly signature: string;
		  }
		| undefined;
	readonly paths: { readonly quests?: string; readonly trees?: string };
	readonly presences: { listed(): Promise<Presence[]> };
}

/** What an asking is made with, which a test stands in for. */
export interface HeadsAsked {
	/** The git of a session with no fence; a test's own, which asks for no fence either. */
	readonly exec?: Exec;
	/** The runs inside a session's fence, or nothing where it has none. */
	readonly fenceOf?: (session: string) => FenceAt | undefined;
	/** The checkouts a session holds, or nothing while they aren't read yet. */
	readonly trees?: (session: string) => readonly string[] | undefined;
	/**
	 * The branches a repository's open changes were proposed from, beside
	 * `own`, asked of its host through a tree's command road.
	 */
	readonly proposed?: (
		exec: Exec,
		repo: string,
		own: ReadonlySet<string>,
	) => Promise<readonly OtherHead[]>;
	/**
	 * The cells on the hypha whose record holds a change its host alone
	 * named, among `everyone`: none where no record this session's node
	 * reaches holds it, and nothing where no node answered.
	 */
	readonly holders?: (
		self: { readonly session: string; readonly hypha?: string },
		asked: ChangeAsked,
		everyone: readonly Presence[],
	) => Promise<readonly HeadCell[] | undefined>;
	readonly now?: () => number;
}

/**
 * Whether the head checked out at `path` holds commits its remote
 * trunk doesn't, by what the checkout last heard: the one case in
 * which another cell's head can clash with it.
 */
async function unmerged(git: Exec, path: string): Promise<boolean> {
	const trunk = await remoteTrunk(git, path);
	if (trunk === undefined) return false;
	const ahead = await git("git", [
		"-C",
		path,
		"rev-list",
		"--count",
		`${trunk}..HEAD`,
	]);
	return ahead.code === 0 && ahead.stdout.trim() !== "0";
}

/** This session's reading of where its heads stand. */
export function createHeads(m: HeadsOf, asked: HeadsAsked = {}): Heads {
	const plain = asked.exec ?? spawnExec({ timeoutMs: GIT_WITHIN_MS });
	const fenceOf =
		asked.fenceOf ??
		(asked.exec === undefined
			? (session: string) => arrivalFence(session, undefined)?.at
			: () => undefined);
	// One git a folder, kept: a fence is laid at its first command.
	const gits = new Map<string, Exec>();
	const gitAt = (session: string, folder: string): Exec => {
		const known = gits.get(folder);
		if (known !== undefined) return known;
		const fence = fenceOf(session);
		const git =
			fence === undefined
				? plain
				: fencedExec(fence, folder, GIT_WITHIN_MS / 1000);
		gits.set(folder, git);
		return git;
	};
	const trees =
		asked.trees ??
		// No folder of records named, as in a test's machine: no trees,
		// never the machine's own records.
		((session: string) =>
			m.paths.trees === undefined
				? undefined
				: keptTreesHeldBy(session, m.paths.trees));
	const proposed =
		asked.proposed ??
		// A test's own git asks no host, as it asks for no fence.
		(asked.exec === undefined ? proposedHeads : async () => []);
	const now = asked.now ?? Date.now;
	const holders =
		asked.holders ??
		// A test's own git asks no node either.
		(asked.exec === undefined
			? (
					self: { readonly session: string; readonly hypha?: string },
					one: ChangeAsked,
					everyone: readonly Presence[],
				) => changeHolders(atNode, self, one.repo, one, everyone, now())
			: async () => undefined);
	// The cells found to hold a change, none among them, kept for the
	// session's life: a change a node answered of is asked of no more.
	const holding = new Map<string, readonly HeadCell[]>();
	const kept: KeptClashes = new Map();
	let said: string | null = null;
	let under: Promise<void> | undefined;
	let last: { readonly at: number; readonly heads: string } | undefined;

	/** Keep, once a cell, that this session was told of it `about` that. */
	const record = (about: string, cells: readonly string[]) => {
		const peer = m.peer;
		const quest = peer?.quest;
		if (peer === undefined || quest === undefined || !m.paths.quests) return;
		const questDir = join(m.paths.quests, quest);
		const told = new Set(
			overlapsOf(questDir)
				.filter((line) => line.session === peer.session && line.about === about)
				.flatMap((line) => line.with),
		);
		const untold = [...new Set(cells)].filter((address) => !told.has(address));
		if (untold.length === 0) return;
		keepOverlap(questDir, {
			kind: "told",
			at: new Date(now()).toISOString(),
			quest,
			cell: peer.signature,
			session: peer.session,
			about,
			with: untold.slice(0, MOST_WITH),
		});
	};

	const ask = async () => {
		const peer = m.peer;
		if (peer === undefined) return;
		const hyphae = m.paths.quests;
		const cut =
			hyphae === undefined || peer.quest === undefined
				? []
				: recordedTrees(hyphae, peer.quest);
		const folders = [...new Set([...(trees(peer.session) ?? []), ...cut])];
		const held = folders.flatMap((path) => {
			const tree = heldTreeAt(path);
			return tree?.branch === undefined
				? []
				: [{ path, repo: tree.repo, branch: tree.branch }];
		});
		if (held.length === 0) {
			said = null;
			return;
		}
		// Where each tree's head is, asked of the checkout alone: the
		// remote is asked only once one has moved or the last asking aged.
		const ids: string[] = [];
		for (const tree of held) {
			const at = await gitAt(peer.session, tree.path)("git", [
				"-C",
				tree.path,
				"rev-parse",
				"HEAD",
			]);
			ids.push(`${tree.path}@${at.stdout.trim()}`);
		}
		const heads = ids.join(" ");
		if (
			last !== undefined &&
			last.heads === heads &&
			now() - last.at < HEADS_ASKED_EVERY_MS
		) {
			return;
		}
		const everyone = await m.presences.listed();
		const own = new Set(held.map((one) => one.branch));
		const self = { session: peer.session, hypha: peer.quest };
		const found: HeadsFound[] = [];
		const crowded: { branch: string; paths: CrowdedPath[] }[] = [];
		let unasked = false;
		// This hypha's branches in a repository: those of its own open
		// changes are its own too, since a stack's other branches are no
		// other cell's.
		const mineIn = (repo: string) =>
			hyphae === undefined || peer.quest === undefined
				? own
				: new Set([
						...own,
						...recordedBranches(hyphae, peer.quest, repo, now()),
					]);
		// Other cells' branches in a repository as this machine hears of
		// them, by its records and by its presences, and as its host lists
		// them, each read once an asking.
		const heard = new Map<string, [OtherHead[], OtherHead[]]>();
		const listed = new Map<string, Promise<readonly OtherHead[]>>();
		const othersIn = async (
			git: Exec,
			tree: { path: string; repo: string },
		) => {
			const { repo } = tree;
			const mine = mineIn(repo);
			const [recorded, present] = heard.get(repo) ?? [
				hyphae === undefined
					? []
					: recordedHeads(self, hyphae, repo, mine, everyone, now()),
				otherHeads(self, repo, mine, everyone),
			];
			heard.set(repo, [recorded, present]);
			if (!(await unmerged(git, tree.path))) {
				return joinedHeads(recorded, present);
			}
			const host =
				listed.get(repo) ??
				// A host that can't be asked names no branch: what this
				// machine hears of is still weighed.
				proposed(git, repo, mine).catch(() => []);
			listed.set(repo, host);
			// A branch a change was proposed from is pushed, where one a
			// tree is on may never have been, and an asking weighs a bound
			// of branches: the records' and the host's go before the trees'.
			// On one machine the trees named 100 branches, 22 of them pushed.
			return joinedHeads(recorded, await host, present);
		};
		// A clash its host alone named, with the cells a record names for
		// its change; as it was where none does, no node answers or this
		// asking has asked its share.
		let changesAsked = 0;
		const named = async (repo: string, clash: HeadClash) => {
			const { branch, change } = clash;
			if (clash.cells.length > 0 || change === undefined) return clash;
			const key = `${repo}#${change}`;
			let cells = holding.get(key);
			if (cells === undefined) {
				if (changesAsked >= MOST_CHANGES_ASKED) return clash;
				changesAsked += 1;
				cells = await holders(self, { repo, branch, change }, everyone).catch(
					() => undefined,
				);
				// A node that didn't answer is asked again at a later asking.
				if (cells === undefined) return clash;
				holding.set(key, cells);
			}
			return cells.length === 0 ? clash : { ...clash, cells };
		};
		for (const tree of held.slice(0, MOST_TREES)) {
			const git = gitAt(peer.session, tree.path);
			const weighed = await headsFound(
				git,
				tree.path,
				tree.branch,
				await othersIn(git, tree),
				kept,
			);
			if (weighed === undefined) {
				unasked = true;
				continue;
			}
			// Only the clashes a note names are asked of: the rest are
			// counted there and no cell of theirs is said.
			const clashes: HeadClash[] = [];
			for (const [index, clash] of weighed.clashes.entries()) {
				clashes.push(
					index < MOST_CLASHES_SAID ? await named(tree.repo, clash) : clash,
				);
			}
			const one = { ...weighed, clashes };
			found.push(one);
			crowded.push({
				branch: one.branch,
				paths: await crowdedFound(git, tree.path, one),
			});
		}
		last = { at: now(), heads };
		// A tree whose remote gave no answer is no word that it joins:
		// what was said stands until an asking reads every tree.
		if (unasked) return;
		const notes = [
			...found.flatMap((one) => headsSaid(one) ?? []),
			...crowded.flatMap((one) => crowdedSaid(one.branch, one.paths) ?? []),
		];
		said = notes.length > 0 ? notes.join(" ") : null;
		record(ABOUT_HEADS, found.flatMap(clashingCells));
		record(
			ABOUT_CROWDED,
			crowded.flatMap((one) => crowdedCells(one.paths)),
		);
	};

	return {
		look() {
			if (under !== undefined) return;
			under = ask()
				.catch(() => {
					// Git or the record out of reach now: what was said stands,
					// and a later asking reads again.
				})
				.finally(() => {
					under = undefined;
				});
		},
		looking: () => under,
		said: () => said,
	};
}
