/**
 * A session's list of what it keeps of the folders a carry leaves as
 * made again: the file `KEEP` right in its hypha's scratch.
 *
 * A carry leaves build output and a folder a cache's tag marks, and
 * for a machine that doesn't lay it the hypha's temporary folder
 * (scratch-goes.ts), and the machine they lie on is then turned
 * down. Some of what such a folder holds is made only at a cost: a
 * release binary a measurement ran against, a run's output a
 * command wrote under `tmp`. So a session names those paths in
 * `KEEP`, one to a line, each from the scratch's top, and a path it
 * names goes: a folder with all it holds, or one file. In a
 * temporary folder that goes, what it names is walked first and is
 * the last of that folder to stay.
 *
 * The list takes a path out of «made again» and out of nothing else.
 * A hidden name where it stays (scratch-goes.ts), a name for a
 * secret, a link, a checkout and the harness's own names stay
 * whatever it says, on the way to a path as at it, and each such
 * path is named as staying and needed.
 *
 * It is a stranger's list on both machines: a fenced command can
 * write one, and the machine a scratch lands on reads it from the
 * archive, which is the leaving session's word. So it is read only
 * as a plain file right in the scratch, through no link, once before
 * the walk, and the bytes read then are the ones packed, so the list
 * a walk kept by is the list its archive opens with. It is held to
 * {@link BYTES_MOST} and {@link LINES_MOST}, and a line to
 * {@link LINE_MOST}. Where it lands the list counts only as the
 * archive's first entry, which is where a carry packs it, so the
 * paths it names are judged by it before any is laid.
 *
 * A list is a session's one word of what it needs of a folder that
 * is otherwise lost, so what of it keeps nothing is said, and counts
 * as needed: a list longer than one is read stays itself, named, and
 * each line that is no path under the scratch is named. A path it
 * names in a folder left, where nothing stands, is said and not
 * needed: a list outlives what it names. One list serves every
 * session of a hypha, so a session adds its lines and rewrites none.
 *
 * Its other list, `LEAVE`, is the same file by another name and
 * says the opposite: a path it names stays where it is, with all it
 * holds, said with its bytes and as not needed ({@link leftAs}),
 * whatever `KEEP` names of it. It is how a session says that a
 * large thing it made is made again, which no name or tag tells: a
 * clone of a repository above all, so it outranks the rules that
 * count a checkout, a hidden name or a secret's name as needed. A
 * tree the carry was given and left is said needed whatever it
 * names. It is read as `KEEP` is and held to the same bounds; a
 * line of it that is no path leaves nothing, the lines beside it
 * still do, and a list past those bounds leaves nothing, so all
 * goes; neither is said. The machine a scratch lands on reads none
 * as it lays: what a list left is not in the archive. The list
 * itself goes, so the session's next carry leaves the same paths.
 *
 * It is trusted as far as the session's own commands are: a fenced
 * command can write one, and so mark work as not needed that is
 * then lost with its machine, as it can remove that work itself.
 *
 * Each list is read only where the walk met a plain file of its
 * very name, so on a disk that folds case a file spelled another
 * way is no list.
 */

import type { Dirent } from "node:fs";
import { lstat } from "node:fs/promises";
import { join } from "node:path";
import { type AlsoGoes, type Stayed, WHY, whyNotLaid } from "./scratch-goes.ts";
import { bytesUnder, openingOf, type Weighing } from "./scratch-tagged.ts";

/** The list's name, right in a scratch. */
export const KEEP_NAME = "KEEP";

/** The name of the list of what a session leaves, right in a scratch. */
export const LEAVE_NAME = "LEAVE";

/** The most bytes a list is read to; a longer one keeps nothing. */
const BYTES_MOST = 64 * 1024;

/** How much of a list is read: a byte past its bound, so a longer one is known. */
export const KEEP_READ = BYTES_MOST + 1;

/** The most lines a list holds; a longer one keeps nothing. */
const LINES_MOST = 256;

/**
 * The most of one line that is read as a path, past any path an
 * archive can name (scratch-tar.ts): a longer line is no path.
 */
const LINE_MOST = 1024;

/** Why a list longer than one is read stays, and keeps nothing. */
const LONG = "a list past 64 KiB or 256 lines, which keeps nothing";

/** Why a line that is no path is named. */
const NO_PATH = "a line of its list that is no path under the scratch";

/** Why a path a list names in a folder left is said where nothing stands. */
export const NOT_THERE = "its list names it, and nothing is there";

/** The paths a session keeps, each from the scratch's top. */
export interface Keep {
	/** Whether `path` is one it names, or lies under one. */
	holds(path: string): boolean;
	/**
	 * The paths it names under the folder `path`, the scratch itself
	 * for none: each once, and none that lies under another.
	 */
	under(path: string): readonly string[];
	/** Whether `path` is one its session's other list leaves, or lies under one. */
	leaves(path: string): boolean;
	/** Each line of it that is no path, as one that stays and is needed. */
	readonly amiss: readonly Stayed[];
	/** Why the list itself stays, where it is longer than one is read. */
	readonly long?: string;
	/**
	 * The list as it was read in a scratch, and its time in seconds:
	 * what a carry packs of it. None where it keeps nothing.
	 */
	readonly read?: { readonly held: Buffer; readonly modified: number };
}

/** A list that keeps nothing. */
export const KEEPS_NONE: Keep = {
	holds: () => false,
	under: () => [],
	leaves: () => false,
	amiss: [],
};

/**
 * `line` as a path from the scratch's top, or nothing where it is
 * none: one from the root, one that climbs, one with an empty name
 * in it, one longer than a line is read. A folder may be named with
 * a slash last, and a path from `./`, as a listing writes one.
 */
function pathIn(line: string): string | undefined {
	const path = line.replace(/^(\.\/)+/, "").replace(/\/$/, "");
	if (path.length > LINE_MOST || path.includes("\0")) return undefined;
	const named = (part: string) => part !== "" && part !== "." && part !== "..";
	return path.split("/").every(named) ? path : undefined;
}

/**
 * The list `held` holds, read as a stranger's: nothing kept where it
 * is longer than a list is read, and each line that is no path under
 * the scratch named as amiss. A path is asked for by the folders
 * above it, none longer than a line, so a line of many names costs
 * no more than its length.
 */
export function keepOf(held: Buffer): Keep {
	if (held.length > BYTES_MOST) return { ...KEEPS_NONE, long: LONG };
	const lines = held
		.toString("utf8")
		.split("\n")
		.map((line) => line.trim());
	if (lines.at(-1) === "") lines.pop();
	if (lines.length > LINES_MOST) return { ...KEEPS_NONE, long: LONG };
	const all = new Set<string>();
	const notPaths = new Set<string>();
	for (const line of lines) {
		const path = pathIn(line);
		if (path !== undefined) all.add(path);
		else if (line !== "") notPaths.add(line);
	}
	const above = (path: string) => {
		let at = path.indexOf("/");
		for (; at !== -1 && at <= LINE_MOST; at = path.indexOf("/", at + 1)) {
			if (all.has(path.slice(0, at))) return true;
		}
		return false;
	};
	const named = [...all].filter((path) => !above(path)).sort();
	return {
		holds: (path) => all.has(path) || above(path),
		under: (path) =>
			path === "" ? named : named.filter((one) => one.startsWith(`${path}/`)),
		leaves: KEEPS_NONE.leaves,
		amiss: [...notPaths].map((path) => ({ path, why: NO_PATH, needed: true })),
	};
}

/** What a walk asks of an entry: its name, and what it is on the disk. */
export type Entry = Pick<
	Dirent,
	"name" | "isDirectory" | "isFile" | "isSymbolicLink"
>;

/** What stands at `at`, looked at through no link, or nothing. */
const stoodAt = (at: string) => lstat(at).catch(() => undefined);

/**
 * What stands at `line`, a path a list names under the folder
 * `under` of `scratch`, which a carry leaves as made again: the
 * entry, for the walk to take up; or that it stays, and is needed,
 * where a name on the way to it or its own stays whatever a list
 * says, or a link or a checkout stands on the way, the folder left
 * among them, since one left by its name was asked for no checkout;
 * or nothing where it isn't there, which is asked first, so a line
 * holds no machine for what its spelling alone would keep. A hidden
 * name on the way stays unless `lays` says the machine the carry
 * goes to lays one.
 */
export async function keptAt(
	scratch: string,
	under: string,
	line: string,
	lays: AlsoGoes,
): Promise<Entry | Stayed | undefined> {
	const parts = line.split("/");
	if ((await stoodAt(join(scratch, ...parts))) === undefined) return undefined;
	const from = under === "" ? 0 : under.split("/").length - 1;
	for (let at = from; at < parts.length - 1; at += 1) {
		const path = parts.slice(0, at + 1).join("/");
		const folder = join(scratch, ...parts.slice(0, at + 1));
		const stood = await stoodAt(folder);
		if (stood?.isSymbolicLink()) return { path, why: WHY.link, needed: true };
		if (!stood?.isDirectory()) return undefined;
		if ((await stoodAt(join(folder, ".git"))) !== undefined) {
			return { path: `${path}/`, why: WHY.checkout, needed: true };
		}
	}
	const stood = await stoodAt(join(scratch, ...parts));
	if (stood === undefined) return undefined;
	const why = whyNotLaid(line, true, lays);
	if (why !== undefined) return { path: line, why, needed: true };
	return {
		name: parts.at(-1) ?? line,
		isDirectory: () => stood.isDirectory(),
		isFile: () => stood.isFile(),
		isSymbolicLink: () => stood.isSymbolicLink(),
	};
}

/**
 * What is said of `entry`, standing at `at` and named `path`, which
 * its session's list leaves: that it stays and is not needed, with
 * the bytes a file holds, and a folder's where `weigh` has entries
 * left for it.
 */
export async function leftAs(
	entry: Entry,
	{ at, path }: { readonly at: string; readonly path: string },
	weigh: Weighing | undefined,
): Promise<Stayed> {
	const folder = entry.isDirectory();
	const weighed = folder && weigh ? await bytesUnder(at, weigh) : undefined;
	const bytes = entry.isFile() ? (await stoodAt(at))?.size : weighed;
	return {
		path: folder ? `${path}/` : path,
		why: WHY.leave,
		needed: false,
		...(bytes === undefined ? {} : { bytes }),
	};
}

/**
 * The lists the scratch at `scratch` holds, each read only where
 * `met` says the walk met it by its name, with the bytes `KEEP` was
 * read from: nothing kept where its `KEEP` is no plain file, isn't
 * there or can't be read, and nothing left where its `LEAVE` is
 * none, or is longer than a list is read.
 */
export async function keepIn(
	scratch: string,
	met: { readonly keep: boolean; readonly leave: boolean },
): Promise<Keep> {
	const other = met.leave
		? await openingOf(join(scratch, LEAVE_NAME), KEEP_READ)
		: undefined;
	const leaves = other === undefined ? KEEPS_NONE.leaves : keepOf(other).holds;
	const file = join(scratch, KEEP_NAME);
	const held = met.keep ? await openingOf(file, KEEP_READ) : undefined;
	if (held === undefined) return { ...KEEPS_NONE, leaves };
	const keep = { ...keepOf(held), leaves };
	if (keep.long !== undefined) return keep;
	const written = (await stoodAt(file))?.mtimeMs ?? Date.now();
	return { ...keep, read: { held, modified: Math.floor(written / 1000) } };
}
