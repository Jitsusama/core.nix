/**
 * A session's trees cut ahead of its carry, on the machine it would
 * land on, as its ahead file names them (trees-ahead.ts); and those
 * no longer named taken away.
 *
 * Each named tree is placed as an arrival would place it. One that
 * would be cut there as a worktree of a checkout the fence guards is
 * cut now: the commits it stands on fetched into that checkout,
 * which is the wait of 13 to 20 seconds a landing that lacked one
 * paid on 18 December 2026, then the tree cut at the first of them,
 * on no branch, with its files, and marked as holding nobody's work
 * (trees-ahead-mark.ts). The carry, when it comes, finds it there
 * and gives it only its own commits and changes.
 *
 * A tree cut ahead makes no branch: its session still commits where
 * it runs, and a branch made here would hold commits the carried one
 * may come to lack, which refuses a tree as it lands.
 *
 * It is cut under another name, in a folder of its own beside the
 * trees, and moved into its place only once it stands whole and
 * marked, so an arrival never meets one half made. Its place is the
 * one its named path led to when it was judged, a folder of the
 * trees' own, never the path as written: a link in a named path
 * could be turned elsewhere while the tree was cut. Where the
 * place is taken meanwhile, by the arrival itself, the cut is taken
 * out: git moves a tree into a folder that stands at its place, so
 * the place is looked at before the move and the tree looked for
 * after it. One ask at a time cuts a session's trees
 * (trees-ahead-held.ts). Its files are read once after they are written, which costs a
 * second a tree of 22,000 files here so that it costs the arrival
 * none: git trusts no file written in the moment its own record of
 * the tree was, and reads each again until that record is written
 * after them.
 *
 * Any other tree is left to its arrival, and said: one something
 * stands at, one bound for a room's shared trees or for a place of
 * its own, one no guarded checkout holds the origin of, one whose
 * branch a tree here has checked out, and each past the count or
 * the disk's line. That line is the disk owner's for a work disk,
 * 63 hundredths once the trees are counted (18 December): the bytes
 * are the ones the arrival would write, sooner, and they are spent
 * for nothing where the carry never comes. They are counted as the
 * sizes of the commit's files, against the disk as it was read when
 * the ask began: what a filter the machine keeps writes in a file's
 * place, and what another ask cuts meanwhile, are not in the count.
 *
 * The commit a tree is cut at is one the guarded checkout holds or
 * a remote of it gives, as an arrival's is: nothing asks a remote
 * whether it holds a commit the checkout has already, so a commit
 * a session's own tree wrote there is cut like any other. It is
 * cut on no branch, and its arrival holds it to its done file.
 *
 * So what was cut is written down in this machine's state, each
 * tree with its bytes, for whoever counts the disk; and each tree
 * written there that a later naming leaves out, or that no naming
 * names any more, is taken away while it still bears its mark and
 * holds no file git doesn't. One an arrival took up bears no mark,
 * and is the session's. A record that would name no tree is taken
 * away rather than written, so a record stands only while a tree
 * does, and one that stands here for the session under no record,
 * as after its session changed machine, is taken into this one.
 *
 * What an ask that was stopped or killed leaves is found again: a
 * staged tree is taken out with git's entry for it by whichever
 * ask comes next, the session's own or, once nothing has touched
 * it for three minutes, any other's, and a stage path git still
 * names is cut over.
 *
 * What it doesn't do: cut a tree in a room's shared trees, which is
 * made from the room's store another way (room-tree.ts); or keep a
 * sweep of the trees no session holds from taking one, after which
 * the arrival cuts it as it always did; or clear a machine of them
 * at an operator's word: each goes when a pass drops it or a day
 * after the last pass named it, at the next ask, and by hand with
 * `git worktree remove` in the checkout it was cut from.
 */

import {
	accessSync,
	constants,
	existsSync,
	mkdirSync,
	readdirSync,
} from "node:fs";
import { statfs } from "node:fs/promises";
import { availableParallelism } from "node:os";
import { basename, join } from "node:path";
import { callSignal, type Exec } from "../../core/exec/index.ts";
import { removeTree } from "../files/remove-tree.ts";
import { real, treeGit, within } from "../sandbox/tree-git.ts";
import { placedFor } from "./arrival-place.ts";
import { CATCHING_UP, takeCommits, turnAt } from "./catching-up.ts";
import { cutOf } from "./cut-beside.ts";
import { underHome } from "./handover.ts";
import { messageOf } from "./message.ts";
import { gitIn } from "./origin-view.ts";
import { manyHands } from "./settle-tree.ts";
import { inTurnByName, severalAtOnce } from "./several-at-once.ts";
import { TREES_AT_ONCE } from "./tree-turns.ts";
import { AHEAD_TREES_MOST, type AheadTree, asHanded } from "./trees-ahead.ts";
import { askHeld, leftStaged, STAGE, turnHeld } from "./trees-ahead-held.ts";
import {
	aheadTakenOut,
	goingAhead,
	markAhead,
	standsAhead,
} from "./trees-ahead-mark.ts";
import {
	type CutAhead,
	cutAheadRead,
	cutAheadWritten,
} from "./trees-ahead-record.ts";

/** The hundredths of the disk the trees lie on that trees cut ahead may take it to. */
const DISK_MOST = 63;

/** The most of what git said of a failure that a line says back. */
const WHY_MOST = 300;

/** What a tree an ask ran out of time before cutting is said left for. */
const OUT_OF_TIME =
	"The ask ran out of time before it was cut, so its arrival makes it.";

/** A disk as `df` reads it: the bytes used on it and those free to this account. */
interface Disk {
	readonly used: number;
	readonly free: number;
}

/** Where a session's trees are cut ahead, and whose they are. */
export interface CuttingAhead {
	readonly exec: Exec;
	readonly home: string;
	/** Where the work tool cuts trees. */
	readonly trees: string;
	/** On a room, the trees its sessions share, which none is cut ahead in. */
	readonly room?: { readonly trees: string } | undefined;
	/** The handover folder its ahead file lies in, of the machine it runs on. */
	readonly handover: string;
	/** The machine it runs on. */
	readonly from: string;
	readonly session: string;
	/** The file, in this machine's state, what was cut is written down in. */
	readonly record: string;
	/** This machine's clock, in milliseconds. */
	readonly now: number;
	/** How many more trees this machine keeps cut ahead; any number, left out. */
	readonly more?: number;
	/** How many cores this machine has; its own, unless a test says. */
	readonly cores?: number;
	/** How long another ask of the session is waited for, in milliseconds; a minute, left out. */
	readonly waits?: number;
	/** The disk a folder lies on; as the system reads it, unless a test says. */
	readonly disk?: (folder: string) => Promise<Disk>;
}

/** What came of one tree named ahead, or of one no longer named. */
export type AheadLine =
	| ({ readonly did: "cut" } & CutAhead)
	/** It stood here cut ahead already. */
	| { readonly did: "stands"; readonly path: string }
	/** It is left to its arrival. */
	| { readonly did: "left"; readonly path: string; readonly why: string }
	/** It was cut ahead, is named no more, and was taken away. */
	| { readonly did: "taken"; readonly path: string }
	/** It is named no more and stays all the same. */
	| { readonly did: "kept"; readonly path: string; readonly why: string };

/** The disk `folder` lies on, as `df` reads it for this account. */
async function diskAt(folder: string): Promise<Disk> {
	const { bsize, blocks, bfree, bavail } = await statfs(folder);
	return { used: (blocks - bfree) * bsize, free: bavail * bsize };
}

/**
 * Why this run can't write in `folder`, made first where it is
 * missing; nothing where it can. A run in a fence can't write
 * where trees are cut, so it cuts none and takes none away.
 */
export function unwritable(folder: string): string | undefined {
	try {
		mkdirSync(folder, { recursive: true });
		accessSync(folder, constants.W_OK);
		return undefined;
	} catch (error) {
		return messageOf(error);
	}
}

/** What `said` of a failed git says, or the code it answered with. */
const whyOf = (said: { readonly code: number; readonly stderr: string }) =>
	said.stderr.trim().slice(0, WHY_MOST) || `git exited ${said.code}`;

/**
 * The bytes of the files the commit `commit` holds, as the checkout
 * whose git folder is `checkout` reads them; nothing where git
 * couldn't say.
 */
async function bytesOf(
	exec: Exec,
	checkout: string,
	commit: string,
): Promise<number | undefined> {
	const listed = await exec("git", [
		`--git-dir=${checkout}`,
		"ls-tree",
		"-r",
		"-l",
		commit,
	]);
	if (listed.code !== 0) return undefined;
	let bytes = 0;
	for (const line of listed.stdout.split("\n")) {
		// "<mode> <kind> <name> <size>\t<path>", the size a dash for no file.
		const size = line.split("\t")[0]?.split(/ +/)[3];
		if (size !== undefined && /^\d+$/.test(size)) bytes += Number(size);
	}
	return bytes;
}

/** A tree to cut ahead: its place, its checkout and the commit it is cut at. */
interface Planned {
	readonly tree: AheadTree;
	readonly path: string;
	readonly checkout: string;
	readonly commit: string;
}

/** Where the named `tree` would arrive at `at`, as an arrival judges its place. */
const placedAt = (tree: AheadTree, at: CuttingAhead) =>
	placedFor(
		underHome(tree.path, at.home),
		at.home,
		at.trees,
		at.room?.trees,
		at.handover,
	);

/**
 * The place the named `tree` goes by at `at`: where its path led
 * when judged, so one place named two ways is one, or the path as
 * written where it is bound for none.
 */
function placeOf(tree: AheadTree, at: CuttingAhead): string {
	const placed = placedAt(tree, at);
	return "refused" in placed ? underHome(tree.path, at.home) : placed.at;
}

/**
 * Where the named `tree` would be cut ahead for `at`, or its line
 * where it stands so already or is left to its arrival.
 */
async function planned(
	tree: AheadTree,
	at: CuttingAhead,
): Promise<Planned | AheadLine> {
	const placed = placedAt(tree, at);
	const path = placeOf(tree, at);
	const left = (why: string): AheadLine => ({ did: "left", path, why });
	if ("refused" in placed) return left(placed.refused);
	// Where it led as it was judged, which no link above it changes.
	if (placed.lies !== "broker" || !within(path, at.trees)) {
		return left(
			"It is bound for no place the work tool cuts trees in, so its arrival makes it.",
		);
	}
	if (existsSync(path)) {
		return standsAhead(path, at.home) === undefined
			? left("Something stands there already, which its arrival reads.")
			: { did: "stands", path };
	}
	const handed = asHanded(tree);
	const of = await cutOf(at.exec, handed, path, at.home);
	if (of === undefined) {
		return left(
			"No checkout the fence guards holds its origin here, so its arrival clones it.",
		);
	}
	if (of.holder !== undefined) {
		return left(
			`Its branch ${tree.branch} is checked out at ${of.holder}, which a tree cut here would share.`,
		);
	}
	const guarded = unwritable(of.checkout);
	if (guarded !== undefined) {
		return left(
			`This run may not write the checkout it is cut from (${guarded}), so its arrival makes it.`,
		);
	}
	return { tree, path, checkout: of.checkout, commit: handed.head };
}

/**
 * Takes out what git holds of the tree staged at `stage`, and the
 * folder. An ask whose time ran out starts no git, so what git
 * would have removed is removed here: the folder, and git's entry
 * for it where the tree names one of `checkout`'s own, since git
 * refuses to cut again at a path an entry still names. An entry is
 * the folder's own only where it names the folder back
 * (sandbox/tree-git.ts), so a `.git` file planted in a staged folder
 * to name another tree's entry takes nothing of that tree's away.
 */
async function unstaged(
	exec: Exec,
	checkout: string,
	stage: string,
	home: string,
): Promise<void> {
	const own = treeGit(stage, home);
	const entry =
		own !== undefined && real(own.common) === real(checkout)
			? own.gitDir
			: undefined;
	await exec("git", [
		`--git-dir=${checkout}`,
		"worktree",
		"remove",
		"--force",
		"--force",
		stage,
	]);
	try {
		removeTree(stage);
		if (entry !== undefined) removeTree(entry);
	} catch {
		// Left under the staging folder, which the next cut empties first.
	}
}

/** Empties the folder `staging` of each tree a cut that was stopped left staged there. */
async function emptied(
	at: Pick<CuttingAhead, "exec" | "home">,
	staging: string,
): Promise<void> {
	let names: string[] = [];
	try {
		names = readdirSync(staging);
	} catch {
		// Never made, which is how most cuts find it.
	}
	for (const name of names) {
		const stage = join(staging, name);
		const common = treeGit(stage, at.home)?.common;
		if (common !== undefined) await unstaged(at.exec, common, stage, at.home);
		else removeTree(stage);
	}
}

/**
 * Empties the folder `at`'s session's trees are staged in of what a
 * cut that was stopped left there: each tree taken out of the
 * checkout it names, and the folder made anew. What an ask of
 * another session that was killed left staged goes too, a few an
 * ask, each held as its own ask would hold it.
 */
async function stagingEmptied(at: CuttingAhead): Promise<string> {
	for (const session of leftStaged(at.trees, at.session, at.now)) {
		const free = await askHeld(at.trees, session, 0);
		if (free === undefined) continue;
		try {
			const theirs = join(at.trees, STAGE, session);
			await emptied(at, theirs);
			stagingGone(theirs);
		} finally {
			free();
		}
	}
	const staging = join(at.trees, STAGE, at.session);
	await emptied(at, staging);
	mkdirSync(staging, { recursive: true });
	return staging;
}

/** What a cut shares between the trees it cuts together. */
interface Cutting {
	readonly at: CuttingAhead;
	readonly staging: string;
	/** How many trees are given their files at once. */
	readonly sharing: number;
	/** The seconds left to reach origin in, all told. */
	readonly left: () => number;
	/** The turn work in one checkout takes. */
	readonly inTurn: ReturnType<typeof inTurnByName>;
	/** The bytes of a commit's files, asked once a commit. */
	readonly sized: (plan: Planned) => Promise<number | undefined>;
	/** Counts `bytes` against the disk's line; false where they pass it. */
	readonly fits: (bytes: number) => boolean;
}

/**
 * Cuts the tree `plan` names: its commits fetched, the tree cut and
 * given its files under the staging folder, marked, and moved into
 * its place. Answers its line.
 */
async function cutOne(plan: Planned, cutting: Cutting): Promise<AheadLine> {
	const { at, staging } = cutting;
	const { exec } = at;
	const { tree, path, checkout, commit } = plan;
	const left = (why: string): AheadLine => ({ did: "left", path, why });
	// Said as it is, rather than as the gits that are no longer started fail.
	if (callSignal()?.aborted) return left(OUT_OF_TIME);
	const inCheckout = turnAt(cutting.inTurn, checkout);
	const handed = asHanded(tree);
	// The checkout's own git: its origin is the person's, as an arrival's cut has it.
	const lacks = await takeCommits(
		gitIn(exec, checkout),
		handed,
		at.handover,
		cutting.left,
		inCheckout,
	);
	if (lacks !== undefined) return left(lacks);
	const bytes = await cutting.sized(plan);
	if (bytes === undefined) {
		return left("git couldn't say how large its files are, so it isn't cut.");
	}
	if (!cutting.fits(bytes)) {
		return left(
			`Its files, ${bytes} bytes, would take the disk its trees lie on past ${DISK_MOST} hundredths, so it isn't cut ahead.`,
		);
	}
	const stage = join(staging, basename(path));
	// One at a time in a checkout, as an arrival cuts. Forced twice, so an
	// entry a cut that was killed left for this path, locked or not, with
	// no folder, is cut over: git forces nothing where a folder stands.
	const cut = await inCheckout(() =>
		exec("git", [
			`--git-dir=${checkout}`,
			"worktree",
			"add",
			"-q",
			"--force",
			"--force",
			"--no-checkout",
			"--detach",
			stage,
			commit,
		]),
	);
	const without = async (why: string): Promise<AheadLine> => {
		await unstaged(exec, checkout, stage, at.home);
		return left(callSignal()?.aborted ? OUT_OF_TIME : why);
	};
	// A git stopped part way may have made the tree all the same.
	if (cut.code !== 0) return without(`git couldn't cut it: ${whyOf(cut)}`);
	const git = gitIn(exec, stage);
	const hands = await manyHands(git, at.cores, cutting.sharing);
	const filled = await git.run(...hands, "checkout", "-q", "--detach", commit);
	if (filled.code !== 0) {
		return without(`git couldn't write its files: ${whyOf(filled)}`);
	}
	// Read once now, so git's record of the tree is written after its files.
	const read = await git.run("status", "--porcelain", "--untracked-files=all");
	if (read.code !== 0 || read.stdout.trim() !== "") {
		return without(
			`It didn't stand as cut once its files were written: ${read.code === 0 ? "it holds changes" : whyOf(read)}`,
		);
	}
	const gitDir = treeGit(stage, at.home)?.gitDir;
	if (gitDir === undefined) {
		return without(
			"git keeps no folder of its own for it, so it bears no mark.",
		);
	}
	const made = new Date(at.now).toISOString();
	try {
		markAhead(gitDir, {
			session: at.session,
			from: at.from,
			cut: commit,
			at: made,
		});
	} catch (error) {
		return without(`It couldn't be marked: ${messageOf(error)}`);
	}
	const taken =
		"Something took its place as it was cut, which its arrival reads.";
	// git moves a tree into a folder that stands where it is sent.
	if (existsSync(path)) return without(taken);
	const moved = await exec("git", [
		`--git-dir=${checkout}`,
		"worktree",
		"move",
		stage,
		path,
	]);
	if (moved.code !== 0) {
		return without(`It couldn't be put in its place: ${whyOf(moved)}`);
	}
	const stands = treeGit(path, at.home)?.gitDir;
	if (stands === undefined || real(stands) !== real(gitDir)) {
		// The place was made between the look and the move, so the tree
		// went inside it under its own name: it is taken out from there.
		const inside = join(path, basename(stage));
		const nested = treeGit(inside, at.home)?.gitDir;
		if (nested !== undefined && real(nested) === real(gitDir)) {
			await unstaged(exec, checkout, inside, at.home);
		}
		return left(taken);
	}
	return { did: "cut", path, cut: commit, bytes, at: made };
}

/**
 * Takes away each tree the record of `at` says was cut ahead that
 * `named` no longer names, while it bears its session's mark and
 * holds no file git doesn't. Answers a line for each it took or
 * couldn't, and those that still stand cut ahead.
 */
async function unnamedTaken(
	at: Pick<CuttingAhead, "exec" | "home" | "session" | "record">,
	named: ReadonlySet<string>,
): Promise<{
	readonly lines: readonly AheadLine[];
	readonly stand: readonly CutAhead[];
}> {
	const lines: AheadLine[] = [];
	const stand: CutAhead[] = [];
	for (const one of cutAheadRead(at.record)) {
		const marked = standsAhead(one.path, at.home);
		// One a taking away stopped part way left is taken out, named or not.
		const stands = marked ?? goingAhead(one.path, at.home);
		// Gone, or an arrival's, or another session's: no longer this record's.
		if (stands === undefined || stands.session !== at.session) continue;
		if (marked !== undefined && named.has(one.path)) {
			stand.push(one);
			continue;
		}
		const out = await aheadTakenOut(at.exec, stands, one.path);
		if (out === "another's") continue;
		if (out === "gone") {
			lines.push({ did: "taken", path: one.path });
		} else {
			stand.push(one);
			lines.push({ did: "kept", path: one.path, why: out.stays });
		}
	}
	return { lines, stand };
}

/**
 * Cuts ahead, for the session `at` names, each of the trees `named`
 * that an arrival would cut from a checkout, and takes away those
 * cut for it before that are named no more. Answers a line for each
 * tree, those taken away first, and writes down what stands. Asked
 * with no tree named, it takes away every one it cut. It holds the
 * session meanwhile, and one of the machine's turns to cut, and
 * where another ask still holds either once it has waited, it cuts
 * and takes away nothing.
 */
export async function treesCutAhead(
	named: readonly AheadTree[],
	at: CuttingAhead,
): Promise<readonly AheadLine[]> {
	const trees = named.slice(0, AHEAD_TREES_MOST);
	const paths = new Set(trees.map((tree) => placeOf(tree, at)));
	const all = (why: string): AheadLine[] =>
		[...paths].map((path) => ({ did: "left", path, why }));
	const shut = unwritable(at.trees);
	if (shut !== undefined) {
		// In a fence, as a run on a cloud machine is: nothing is cut or taken
		// away. What the machine's launcher cut for the session before this
		// run stands, and is said so, read from the disk alone.
		return [...paths].map((path) =>
			standsAhead(path, at.home)?.session === at.session
				? { did: "stands", path }
				: {
						did: "left",
						path,
						why: `This run may not write where trees are cut (${shut}), so its arrival makes it.`,
					},
		);
	}
	const began = Date.now();
	const free = await askHeld(at.trees, at.session, at.waits);
	if (free === undefined) {
		return all(
			"Another ask for its session was still cutting its trees, so this one cut none: the next cuts it, or its arrival makes it.",
		);
	}
	const turn = await turnHeld(at.trees, began, at.waits);
	if (turn === undefined) {
		free();
		return all(
			"As many asks as this machine lets cut at once were still cutting, so this one cut none: the next cuts it, or its arrival makes it.",
		);
	}
	try {
		const lines = await cutHeld(trees, paths, at);
		for (const tree of named.slice(AHEAD_TREES_MOST)) {
			lines.push({
				did: "left",
				path: placeOf(tree, at),
				why: `It is past the ${AHEAD_TREES_MOST} trees of a session that are cut ahead, so its arrival makes it.`,
			});
		}
		return lines;
	} finally {
		turn();
		free();
	}
}

/** As {@link treesCutAhead}, of the `trees` whose places are `paths`, for a session this ask holds. */
async function cutHeld(
	trees: readonly AheadTree[],
	paths: ReadonlySet<string>,
	at: CuttingAhead,
): Promise<AheadLine[]> {
	const before = await unnamedTaken(at, paths);
	const lines: AheadLine[] = [...before.lines];
	const stand: CutAhead[] = [...before.stand];
	const keep = (more: readonly CutAhead[] = []) =>
		cutAheadWritten(at.record, at.session, [...stand, ...more]);
	const staging = await stagingEmptied(at);
	if (trees.length === 0) {
		stagingGone(staging);
		keep();
		return lines;
	}
	const plans: Planned[] = [];
	await severalAtOnce(
		trees.map((tree) => ({ together: true, work: () => planned(tree, at) })),
		TREES_AT_ONCE,
		(plan) => {
			if (!("did" in plan)) {
				if (!plans.some((one) => one.path === plan.path)) {
					plans.push(plan);
					return;
				}
				lines.push({
					did: "left",
					path: plan.path,
					why: "Its place is named twice, so it is cut there once.",
				});
				return;
			}
			lines.push(plan);
			if (plan.did !== "stands") return;
			if (stand.some((one) => one.path === plan.path)) return;
			// Cut for it under another record, as before its session changed
			// machine: taken into this one, so it is counted, and goes when
			// this session's passes name it no more.
			const mark = standsAhead(plan.path, at.home);
			if (mark?.session !== at.session) return;
			stand.push({ path: plan.path, cut: mark.cut, bytes: 0, at: mark.at });
		},
	);
	for (const { path } of plans.splice(Math.max(0, at.more ?? plans.length))) {
		lines.push({
			did: "left",
			path,
			why: "This machine keeps no more trees cut ahead than stand on it now, so its arrival makes it.",
		});
	}
	// Written down before any is cut, so none ever stands that no record
	// names: one named here that never came to stand is passed over.
	const made = new Date(at.now).toISOString();
	keep(
		plans.map(({ path, commit }) => ({
			path,
			cut: commit,
			bytes: 0,
			at: made,
		})),
	);
	const cores = at.cores ?? availableParallelism();
	const most = Math.max(1, Math.min(TREES_AT_ONCE, Math.floor(cores / 2)));
	const disk = await (at.disk ?? diskAt)(at.trees);
	let counted = 0;
	const sizes = new Map<string, Promise<number | undefined>>();
	const ends = at.now + CATCHING_UP * 1000;
	const cutting: Cutting = {
		at,
		staging,
		sharing: Math.min(most, plans.length),
		left: () => Math.ceil((ends - Date.now()) / 1000),
		inTurn: inTurnByName(),
		sized: ({ checkout, commit }) => {
			const key = `${checkout}\n${commit}`;
			const size = sizes.get(key) ?? bytesOf(at.exec, checkout, commit);
			sizes.set(key, size);
			return size;
		},
		fits: (bytes) => {
			const { used, free } = disk;
			if ((used + counted + bytes) * 100 > DISK_MOST * (used + free)) {
				return false;
			}
			counted += bytes;
			return true;
		},
	};
	await severalAtOnce(
		plans.map((plan) => ({
			together: true,
			work: () => cutOne(plan, cutting),
		})),
		most,
		(line) => {
			lines.push(line);
			if (line.did !== "cut") return;
			const { did: _, ...cut } = line;
			stand.push(cut);
		},
	);
	// Again, with only those that stand, each with its bytes.
	keep();
	stagingGone(staging);
	return lines;
}

/**
 * Takes away the folder `staging`, which a session's trees were
 * cut in; the folder every session's lie in goes with the hold,
 * once it is empty (trees-ahead-held.ts).
 */
function stagingGone(staging: string): void {
	try {
		removeTree(staging);
	} catch {
		// Left for the next ask, which empties it first.
	}
}
