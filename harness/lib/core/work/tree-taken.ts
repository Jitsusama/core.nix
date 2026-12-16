/**
 * The folder a sweep makes again where a tree an aged park stood in
 * has gone, and the sweep's tending of such folders.
 *
 * A session parked more than a week keeps the tree its folder lies in
 * no longer (busy-among.ts), yet it may still be woken, and a pi can't
 * begin in a folder that is gone: where it starts unattended a start
 * ends before any extension loads unless the folder it was made in is
 * one it may enter. So once the tree has gone, with its work on a
 * branch, a remote or a ref as the sweep's entry says, the folder the
 * park stood in is made again, empty but for one file
 * (tree-taken-file.ts): what took the tree, where its work is and how
 * to cut it again, and the sessions it is for. A session that starts
 * there is told the file's words and its name is struck; the file goes
 * with the last name.
 *
 * A run makes the folder for a tree it took itself, and for a park
 * whose folder it finds gone among the work tool's own trees, which a
 * run that died after its take, a reclaim or a release leaves: that
 * one's words say only that nothing here recorded what took it.
 *
 * The folder is the sweep's own to take away, and is kept in a file of
 * rows beside the sweep's log so none lies there unread for ever: it
 * goes once no session waits parked in it and nothing stands in it.
 * What a hand put there stays, and its row with it.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	rmdirSync,
	statSync,
	unlinkSync,
} from "node:fs";
import {
	basename,
	dirname,
	isAbsolute,
	join,
	relative,
	resolve,
	sep,
} from "node:path";
import { writeWhole } from "../../internal/write-whole.ts";
import { resolvedPath } from "./in-use.ts";
import { readPlain } from "./plain-file.ts";
import type { SweptTree } from "./sweep.ts";
import { SWEEP_NUMBERS } from "./sweep-numbers.ts";
import { CUT_NAME } from "./sweep-orphan.ts";
import {
	isPlainFolder,
	readTakenNote,
	removed,
	TREE_TAKEN,
	writeTakenNote,
} from "./tree-taken-file.ts";

/** Where a tree stood, as its HEAD said while it stood. */
export interface StoodAt {
	/** The folder whose `.git` named that HEAD. */
	top: string;
	branch?: string;
	commit?: string;
}

/**
 * A session parked past its days, whose folder kept its tree no more:
 * the folder it stood in, with its links resolved while the tree still
 * stood, and where the tree stood then.
 */
export interface AgedPark {
	session: string;
	stoodIn: string;
	stood?: StoodAt;
}

/** A folder made again, the tree it lay in and the sessions it is for. */
export interface LeftFolder {
	folder: string;
	tree: string;
	sessions: string[];
}

/** What {@link leaveFolders} goes by. */
export interface Leaving {
	now: number;
	/** The file of rows the folders made are kept in. */
	rows: string;
	/**
	 * The folders the work tool's own trees are cut in. A park whose
	 * folder is found gone below one gets it made again though no entry
	 * of this run says what took its tree, and a tree below one is said
	 * to be cleared by the tool's own cut.
	 */
	within?: readonly string[];
	/** The sweep's log, named where nothing else says what took a tree. */
	log?: string;
}

/** The rows a machine keeps of the folders made again, by folder. */
type Rows = Record<string, { tree: string; at: string }>;

/** The most of the file of rows that is read. */
const ROWS_LIMIT = 1024 * 1024;

/** The longest branch's name a HEAD's is taken as. */
const BRANCH_CHARS_MOST = 200;

/**
 * Whether `name` may be a branch's as a HEAD gives it: no space and no
 * control character, which no ref holds and a session is told as read.
 */
function branchName(name: string): boolean {
	return (
		name.length <= BRANCH_CHARS_MOST &&
		[...name].every((one) => one > " " && one !== "\u007f")
	);
}

/** Whether `path` is `top` or lies below it. */
function within(path: string, top: string): boolean {
	return path === top || path.startsWith(top + sep);
}

/**
 * Where a tree stood, read from its files with no git run: the branch
 * or commit the HEAD of the checkout `folder` lies in names, and the
 * folder that checkout's `.git` is in, so whoever reads it can tell a
 * checkout of the tree's own from one that only encloses it. Nothing
 * where no checkout's HEAD reads so.
 */
export function stoodAt(folder: string): StoodAt | undefined {
	for (let at = resolve(folder); ; at = dirname(at)) {
		const dotGit = join(at, ".git");
		const named = /^gitdir: (.+)$/m.exec(readPlain(dotGit) ?? "")?.[1];
		const gitDir = named === undefined ? dotGit : resolve(at, named.trim());
		const head = readPlain(join(gitDir, "HEAD"))?.trim();
		if (head !== undefined) {
			const branch = /^ref: refs\/heads\/(.+)$/.exec(head)?.[1];
			if (branch !== undefined) {
				return branchName(branch) ? { top: at, branch } : undefined;
			}
			return /^[0-9a-f]{40,64}$/.test(head)
				? { top: at, commit: head }
				: undefined;
		}
		if (dirname(at) === at) return undefined;
	}
}

/** `text` in lines short of `most` characters, broken at its spaces. */
function inLines(text: string, most: number): string[] {
	const lines: string[] = [];
	let line = "";
	for (const word of text.split(" ")) {
		// A word no line holds, as a long path, is cut where the line ends.
		for (let rest = word; rest !== ""; rest = rest.slice(most - 1)) {
			const piece = rest.slice(0, most - 1);
			if (line !== "" && line.length + 1 + piece.length < most) {
				line = `${line} ${piece}`;
			} else {
				if (line !== "") lines.push(line);
				line = piece;
			}
		}
	}
	return line === "" ? lines : [...lines, line];
}

/** Where a taken tree's work is, by what the sweep's entry of it names. */
function whereWords(taken: SweptTree, stood: Omit<StoodAt, "top">): string[] {
	const branch = taken.branch ?? stood.branch;
	const commit = taken.commit ?? stood.commit;
	const on =
		branch !== undefined
			? taken.branchGone
				? `It stood on the branch ${branch}, which went too, since origin's trunk holds every commit of it.`
				: `It stood on the branch ${branch}, which stays in the checkout it was cut from.`
			: commit !== undefined
				? `It stood on no branch, at the commit ${commit}.`
				: "Its HEAD wasn't read before it went.";
	return [
		on,
		...(taken.remote === undefined
			? []
			: [`The remote holds its commit as ${taken.remote}.`]),
		...(taken.unpushed ? ["No remote holds its commit."] : []),
		...(taken.landed === undefined
			? []
			: [`The pull request #${taken.landed} merged at its head.`]),
		...(taken.aside === undefined
			? []
			: [
					`The work only it held is put aside whole under the ref ${taken.aside}.`,
					...(taken.asideIn === undefined
						? []
						: [`That ref is in the repository at ${taken.asideIn}.`]),
				]),
	];
}

/** How a taken tree is cut again, by what holds its work. */
function howWords(taken: SweptTree, stood: Omit<StoodAt, "top">): string {
	const branch = taken.branch ?? stood.branch;
	const commit = taken.commit ?? stood.commit;
	return taken.aside !== undefined
		? "To cut it again as it stood, run the git commands that ref's commit message gives."
		: branch !== undefined && !taken.branchGone
			? `To cut it again, ask the work tool for a tree at ${branch}.`
			: commit !== undefined
				? `To cut it again, ask the work tool for a snapshot at ${commit}.`
				: "To cut it again, ask the work tool for a tree at a new branch from origin's trunk.";
}

/**
 * Where the folder a session is told in lies: `below` the tree's top,
 * and in a tree of the work tool's `own` cutting, whose cut clears
 * what a sweep left.
 */
interface Lies {
	below: boolean;
	own: boolean;
}

/** What a cut at the tree's path does with the folder made again. */
function placeWords(lies: Lies): string {
	if (!lies.own) {
		return "Whatever cuts a tree there may refuse while this folder stands: cut it under another name, or remove this file and the empty folders above it first, from a session started elsewhere.";
	}
	return lies.below
		? "A cut there removes this folder, so the work tool refuses one while a session stands in it: ask from a session started elsewhere, or for a tree at a new branch."
		: "The work tool clears this folder before it cuts there; git by hand cuts into it once this file is gone.";
}

/** Why the folder stands, said last. */
const MADE_AGAIN = `This folder was made again so the session could start, holding only ${TREE_TAKEN}, which these words were read from; the sweep takes it away once nothing stands in it.`;

/** That a park's days ran out, said of every folder made again. */
function agedWords(): string {
	return `This session had been parked more than ${SWEEP_NUMBERS.parkedFolderDays} days, and a parked session's folder keeps its tree no longer than that.`;
}

/**
 * What a session woken where `taken` stood is told: what took the tree,
 * where its work is and how to cut it again, each line short of
 * `takenLineChars`.
 */
export function takenWords(
	taken: SweptTree,
	stood: Omit<StoodAt, "top">,
	at: number,
	lies: Lies,
): string[] {
	return [
		`The work tool's sweep took the tree this session stood in, on ${new Date(at).toISOString()}.`,
		`The tree was at ${taken.path}.`,
		agedWords(),
		`Why the tree could go: ${taken.why}.`,
		...whereWords(taken, stood),
		howWords(taken, stood),
		placeWords(lies),
		MADE_AGAIN,
	].flatMap((line) => inLines(line, SWEEP_NUMBERS.takenLineChars));
}

/**
 * What a session woken in a folder found gone is told, where no entry
 * of the run that found it says what took its tree: that much, where
 * to look and how to cut it again, each line short of `takenLineChars`.
 */
export function goneWords(
	tree: string,
	at: number,
	below: boolean,
	log?: string,
): string[] {
	return [
		`The tree this session stood in is gone: the work tool's sweep found its folder missing on ${new Date(at).toISOString()}.`,
		`The tree was at ${tree}.`,
		agedWords(),
		"Nothing here recorded what took it: a sweep that ended before it wrote its line, a reclaim or a release. The work tool takes a tree only once its work is on its branch, on a remote or under a ref.",
		...(log === undefined
			? []
			: [
					`The sweep's log names each tree a run took, with its branch, remote or ref: ${log}.`,
				]),
		"To cut it again, ask the work tool for a tree at the branch it stood on.",
		placeWords({ below, own: true }),
		MADE_AGAIN,
	].flatMap((line) => inLines(line, SWEEP_NUMBERS.takenLineChars));
}

/** A tree's path with the links above it resolved, the tree itself gone. */
function placeOf(tree: string): string {
	return join(resolvedPath(dirname(tree)), basename(tree));
}

/** The rows at `path`, or none where no file of them reads. */
function readRows(path: string): Rows {
	let read: unknown;
	try {
		read = JSON.parse(readPlain(path, ROWS_LIMIT) ?? "{}");
	} catch {
		// Half written or not rows: the folders it named stand untended
		// until a sweep makes one again, which names it afresh.
		return {};
	}
	if (typeof read !== "object" || read === null) return {};
	const rows: Rows = {};
	for (const [folder, row] of Object.entries(read)) {
		if (typeof row !== "object" || row === null) continue;
		const { tree, at } = row as Record<string, unknown>;
		// A row is gone by as written, so one of another shape, or whose
		// folder lies outside its tree, is no row.
		if (
			typeof tree === "string" &&
			typeof at === "string" &&
			isAbsolute(tree) &&
			within(folder, tree)
		) {
			rows[folder] = { tree, at };
		}
	}
	return rows;
}

/**
 * Change the rows at `path` as `change` says, read afresh just before
 * they are written, so two sweeps' changes both land but for one made
 * between the other's read and its write.
 */
function changeRows(path: string, change: (rows: Rows) => void): void {
	const rows = readRows(path);
	const before = JSON.stringify(rows);
	change(rows);
	if (JSON.stringify(rows) !== before) {
		writeWhole(path, `${JSON.stringify(rows, null, "\t")}\n`);
	}
}

/** The trees in whose place a folder made again stands, as `rows` keeps them. */
export function leftTrees(rows: string): string[] {
	return [...new Set(Object.values(readRows(rows)).map((row) => row.tree))];
}

/** A folder to make again: where, for whom and what its file says. */
interface Wanted extends LeftFolder {
	/** The folder as it must resolve once made, no link on the way. */
	resolved: string;
	words: string[];
}

/**
 * The folder to make again for `park`, whose own is gone: in the tree
 * of `taken` it stood in, or, where none of them held it, below one of
 * the `dirs` the work tool's own trees are cut in, under a name it
 * gives one. Nothing for a park that stood elsewhere: what lies there
 * is not known to be a tree's.
 */
function wantedFor(
	park: AgedPark,
	taken: readonly SweptTree[],
	dirs: readonly string[],
	how: Leaving,
): Omit<Wanted, "sessions"> | undefined {
	const took = taken.find((one) => within(park.stoodIn, placeOf(one.path)));
	if (took !== undefined) {
		const place = placeOf(took.path);
		// Spelled as the tree's record spells it, as the park's start is.
		const folder = join(took.path, relative(place, park.stoodIn));
		// A HEAD read from a checkout that only encloses the tree says
		// nothing of the tree.
		const stood =
			park.stood !== undefined && within(park.stood.top, place)
				? park.stood
				: {};
		return {
			folder,
			tree: took.path,
			resolved: park.stoodIn,
			words: takenWords(took, stood, how.now, {
				below: folder !== took.path,
				own: dirs.some((dir) => within(place, dir)),
			}),
		};
	}
	for (const dir of dirs) {
		const rest = relative(dir, park.stoodIn);
		if (rest === "" || rest.startsWith("..") || isAbsolute(rest)) continue;
		const name = rest.split(sep)[0] ?? rest;
		// Only a name the work tool gives a tree it cuts is a tree's.
		if (!CUT_NAME.test(name)) continue;
		const tree = join(dir, name);
		return {
			folder: park.stoodIn,
			tree,
			resolved: join(placeOf(tree), relative(tree, park.stoodIn)),
			words: goneWords(tree, how.now, park.stoodIn !== tree, how.log),
		};
	}
	return undefined;
}

/**
 * Whether the way from `tree` down to `folder` is clear to make: the
 * folder the tree lay in stands, and each level below it is a folder
 * or nothing, so no level made lands behind a link.
 */
function clearWay(tree: string, folder: string): boolean {
	const above = statSync(dirname(tree), { throwIfNoEntry: false });
	if (above?.isDirectory() !== true) return false;
	for (let at = folder; within(at, tree); at = dirname(at)) {
		const level = lstatSync(at, { throwIfNoEntry: false });
		if (level !== undefined && !level.isDirectory()) return false;
	}
	return true;
}

/**
 * Make again the folder of each of `parks` whose own is gone, holding
 * the one file, and keep a row of it in `how.rows`: one that stood in
 * a tree of `taken`, and one found gone below a folder of `how.within`
 * with nothing to say what took it. A folder that still stands is left
 * as it is, since nothing took it or a tree was cut there since. The
 * row is written before the folder, so a run that ends between them
 * leaves a row the next lets go, never a folder nothing tends. The
 * folders made, each with the sessions it is for, and those that
 * couldn't be, where a wake fails as before.
 */
export function leaveFolders(
	taken: readonly SweptTree[],
	parks: readonly AgedPark[],
	how: Leaving,
): { made: LeftFolder[]; unmade: string[] } {
	const dirs = [
		...new Set((how.within ?? []).flatMap((dir) => [dir, resolvedPath(dir)])),
	];
	const wanted = new Map<string, Wanted>();
	for (const park of parks) {
		if (isPlainFolder(park.stoodIn)) continue;
		const one = wantedFor(park, taken, dirs, how);
		if (one === undefined) continue;
		const known = wanted.get(one.folder);
		if (known === undefined) {
			wanted.set(one.folder, { ...one, sessions: [park.session] });
		} else known.sessions.push(park.session);
	}
	const unmade: string[] = [];
	const clear = [...wanted.values()].filter((one) => {
		// A tree cut there since is no place of ours.
		if (existsSync(join(one.tree, ".git"))) return false;
		if (clearWay(one.tree, one.folder)) return true;
		unmade.push(one.folder);
		return false;
	});
	if (clear.length === 0) return { made: [], unmade };
	const at = new Date(how.now).toISOString();
	changeRows(how.rows, (rows) => {
		for (const one of clear) rows[one.folder] = { tree: one.tree, at };
	});
	const made: LeftFolder[] = [];
	for (const { words, resolved, ...one } of clear) {
		const stands =
			removed(() => mkdirSync(one.folder, { recursive: true })) &&
			// Asked again once made: a link or a cut may have landed since.
			resolvedPath(one.folder) === resolved &&
			!existsSync(join(one.tree, ".git")) &&
			writeTakenNote(one.folder, {
				at,
				tree: one.tree,
				sessions: one.sessions,
				words,
			});
		if (stands) made.push(one);
		else unmade.push(one.folder);
	}
	return { made, unmade };
}

/** What {@link takeAwayLeft} asks of the machine. */
export interface LeftAsks {
	/** Whether `session` is parked still and can be started again. */
	waits(session: string): boolean;
	/** Whether a session parked still, of any age, stands in `tree`. */
	parkedIn(tree: string): boolean;
	/**
	 * Those of `trees` something stands in, a session woken there among
	 * them, or nothing where the machine can't say, which keeps each.
	 * Asked once, and only of trees no park waits in.
	 */
	stoodIn(trees: readonly string[]): Promise<ReadonlySet<string> | undefined>;
}

/**
 * Take away each folder made again that nothing waits on: one whose
 * file names no session that still `waits`, that no park stands in,
 * since one told and parked there again would find it gone, and that
 * nothing stands in. Its file goes, then each folder up to the tree's
 * top while it is empty. Where a hand's file stops that, the row stays
 * at the folder it stopped at, so the pass that finishes stopped
 * removals never takes what the hand put there. A row whose folder is
 * gone, or whose tree was cut again, is let go. How many still stand,
 * and the trees whose place went.
 */
export async function takeAwayLeft(
	rows: string,
	asks: LeftAsks,
): Promise<{ stand: number; went: string[] }> {
	const done: string[] = [];
	const free: { folder: string; tree: string; at: string }[] = [];
	let stand = 0;
	for (const [folder, row] of Object.entries(readRows(rows))) {
		if (!isPlainFolder(folder) || existsSync(join(row.tree, ".git"))) {
			done.push(folder);
			continue;
		}
		const waiting = readTakenNote(folder)?.sessions ?? [];
		if (waiting.some((one) => asks.waits(one)) || asks.parkedIn(row.tree)) {
			stand += 1;
		} else free.push({ folder, ...row });
	}
	const busy =
		free.length === 0
			? new Set<string>()
			: await asks.stoodIn([...new Set(free.map((one) => one.tree))]);
	const went: string[] = [];
	const moved: Rows = {};
	for (const { folder, tree, at: since } of free) {
		if (busy === undefined || busy.has(tree)) {
			stand += 1;
			continue;
		}
		removed(() => unlinkSync(join(folder, TREE_TAKEN)));
		const top = dirname(tree);
		let at = folder;
		const emptied = () => removed(() => rmdirSync(at));
		while (within(at, tree) && emptied()) at = dirname(at);
		done.push(folder);
		if (at === top) went.push(tree);
		else {
			moved[at] = { tree, at: since };
			stand += 1;
		}
	}
	if (done.length > 0) {
		changeRows(rows, (kept) => {
			for (const folder of done) delete kept[folder];
			Object.assign(kept, moved);
		});
	}
	return { stand, went };
}
