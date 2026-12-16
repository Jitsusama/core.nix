/**
 * The folder a sweep makes again where it took a tree an aged park
 * stood in, and the sweep's tending of such folders.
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
 * The folder is the sweep's own to take away, and is kept in a file of
 * rows beside the sweep's log so none lies there unread for ever: it
 * goes once no session it was for still waits parked, or each has read
 * it, and nothing stands in it. A cut at the tree's path clears it
 * first, since git cuts only into an empty folder.
 */

import { existsSync, mkdirSync, rmdirSync, unlinkSync } from "node:fs";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
import { writeWhole } from "../../internal/write-whole.ts";
import { resolvedPath } from "./in-use.ts";
import { readPlain } from "./plain-file.ts";
import type { SweptTree } from "./sweep.ts";
import { SWEEP_NUMBERS } from "./sweep-numbers.ts";
import {
	isPlainFolder,
	readTakenNote,
	removed,
	TREE_TAKEN,
	writeTakenNote,
} from "./tree-taken-file.ts";

/** Where a tree stood, as its HEAD said while it stood. */
export interface StoodAt {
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

/** The rows a machine keeps of the folders made again, by folder. */
type Rows = Record<string, { tree: string; at: string }>;

/** The most of the file of rows that is read. */
const ROWS_LIMIT = 1024 * 1024;

/**
 * Where a tree stood, read from its files with no git run: the branch
 * or commit the HEAD of the checkout `folder` lies in names, or nothing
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
			if (branch !== undefined) return { branch };
			return /^[0-9a-f]{40,64}$/.test(head) ? { commit: head } : undefined;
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
function whereWords(taken: SweptTree, stood: StoodAt): string[] {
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
function howWords(taken: SweptTree, stood: StoodAt, below: boolean): string[] {
	const branch = taken.branch ?? stood.branch;
	const commit = taken.commit ?? stood.commit;
	const how =
		taken.aside !== undefined
			? "To cut it again as it stood, run the git commands that ref's commit message gives."
			: branch !== undefined && !taken.branchGone
				? `To cut it again, ask the work tool for a tree at ${branch}, or quest tree-add where a quest lists it.`
				: commit !== undefined
					? `To cut it again, ask the work tool for a snapshot at ${commit}.`
					: "To cut it again, ask the work tool for a tree at a new branch from origin's trunk.";
	return [
		how,
		below
			? "The work tool clears this place before it cuts there; git by hand cuts only once the empty folders left at the tree's path are removed."
			: "The work tool clears this folder before it cuts there; git by hand cuts into it once this file is gone.",
	];
}

/**
 * What a session woken where `taken` stood is told: what took the tree,
 * where its work is and how to cut it again, each line short of
 * `takenLineChars`. `below` says its folder lay below the tree's top.
 */
export function takenWords(
	taken: SweptTree,
	stood: StoodAt,
	at: number,
	below: boolean,
): string[] {
	const days = SWEEP_NUMBERS.parkedFolderDays;
	return [
		`The work tool's sweep took the tree this session stood in, on ${new Date(at).toISOString()}.`,
		`The tree was at ${taken.path}.`,
		`This session had been parked more than ${days} days, and a parked session's folder keeps its tree no longer than that.`,
		`Why the tree could go: ${taken.why}.`,
		...whereWords(taken, stood),
		...howWords(taken, stood, below),
		`This folder was made again so the session could start, holding only ${TREE_TAKEN}, which these words were read from; the sweep takes it away once nothing stands in it.`,
	].flatMap((line) => inLines(line, SWEEP_NUMBERS.takenLineChars));
}

/** A tree's path with the links above it resolved, the tree itself gone. */
function placeOf(tree: string): string {
	return join(resolvedPath(dirname(tree)), basename(tree));
}

/** The rows at `path`, or none where no file of them reads. */
function readRows(path: string): Rows {
	try {
		const rows: unknown = JSON.parse(readPlain(path, ROWS_LIMIT) ?? "{}");
		return typeof rows === "object" && rows !== null ? (rows as Rows) : {};
	} catch {
		// Half written or not rows: the folders it named stand untended
		// until a sweep makes one again, which names it afresh.
		return {};
	}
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

/**
 * Make again the folder each of `parks` stood in that lay in a tree of
 * `taken`, holding the one file, and keep a row of it in `how.rows`.
 * Made only where the tree's place is free of a tree cut since, and
 * only where the folder made is the one the park stood in: a level
 * swapped for a link since the take would send the file elsewhere. The
 * folders made, each with the sessions it is for; one that couldn't be
 * made or written is left out, and a wake there fails as before.
 */
export function leaveFolders(
	taken: readonly SweptTree[],
	parks: readonly AgedPark[],
	how: { now: number; rows: string },
): LeftFolder[] {
	const left = new Map<
		string,
		LeftFolder & { stoodIn: string; words: string[] }
	>();
	for (const park of parks) {
		const tree = taken.find((one) => {
			const place = placeOf(one.path);
			return park.stoodIn === place || park.stoodIn.startsWith(place + sep);
		});
		if (tree === undefined) continue;
		// Spelled as the tree's record spells it, as the park's start is.
		const folder = join(tree.path, relative(placeOf(tree.path), park.stoodIn));
		const known = left.get(folder);
		if (known !== undefined) {
			known.sessions.push(park.session);
			continue;
		}
		left.set(folder, {
			folder,
			tree: tree.path,
			sessions: [park.session],
			stoodIn: park.stoodIn,
			words: takenWords(tree, park.stood ?? {}, how.now, folder !== tree.path),
		});
	}
	const made: LeftFolder[] = [];
	const at = new Date(how.now).toISOString();
	for (const { words, stoodIn, ...one } of left.values()) {
		if (existsSync(join(one.tree, ".git"))) continue;
		try {
			mkdirSync(one.folder, { recursive: true });
		} catch {
			// Its place is taken by something that is no folder.
			continue;
		}
		if (resolvedPath(one.folder) !== stoodIn) continue;
		const waiting = readTakenNote(one.folder)?.sessions ?? [];
		const sessions = [...new Set([...waiting, ...one.sessions])];
		if (!writeTakenNote(one.folder, { at, tree: one.tree, sessions, words })) {
			continue;
		}
		made.push(one);
	}
	if (made.length > 0) {
		changeRows(how.rows, (rows) => {
			for (const one of made) rows[one.folder] = { tree: one.tree, at };
		});
	}
	return made;
}

/**
 * Take away each folder made again that no session waits on: one whose
 * file names no session `asks.waits` still says is parked and able to
 * start, or whose file every session has read, and that `asks.stoodIn`
 * says nothing stands in, a session it woke among them. Its file goes,
 * then each folder up to the tree's top while it is empty, so what a
 * hand put there stays. A row whose folder is gone, or whose tree was
 * cut again, is let go. How many still stand, and the trees whose
 * place went.
 */
export function takeAwayLeft(
	rows: string,
	asks: {
		waits(session: string): boolean;
		stoodIn(tree: string): boolean;
	},
): { stand: number; went: string[] } {
	const done: string[] = [];
	const went: string[] = [];
	let stand = 0;
	for (const [folder, row] of Object.entries(readRows(rows))) {
		if (!isPlainFolder(folder) || existsSync(join(row.tree, ".git"))) {
			done.push(folder);
			continue;
		}
		const waiting = readTakenNote(folder)?.sessions ?? [];
		if (waiting.some((one) => asks.waits(one)) || asks.stoodIn(row.tree)) {
			stand += 1;
			continue;
		}
		done.push(folder);
		removed(() => unlinkSync(join(folder, TREE_TAKEN)));
		const top = dirname(row.tree);
		let at = folder;
		const emptied = () => removed(() => rmdirSync(at));
		while (at.startsWith(top + sep) && emptied()) at = dirname(at);
		if (at === top) went.push(row.tree);
	}
	if (done.length > 0) {
		changeRows(rows, (kept) => {
			for (const folder of done) delete kept[folder];
		});
	}
	return { stand, went };
}
