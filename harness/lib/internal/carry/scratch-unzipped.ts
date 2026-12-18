/**
 * A scratch's archive that crossed gzipped (scratch-gzipped.ts),
 * read where it landed.
 *
 * What lays an archive, and what holds one against its scratch,
 * read a plain tar by where each file lies in it. So a gzipped one
 * is unzipped first, to a copy under the archive's own name, read
 * as one that crossed plain is, and taken away once it is read. The
 * file that crossed stays as it landed: it is what a done file
 * names and sizes, what a record sums, and what is taken away once
 * the scratch holds all of it (scratch-taken.ts).
 *
 * The copy lies in a folder of its own in the staging folder beside
 * the hypha's scratch (stage.ts), made for this one reading and
 * owned by this process alone. Not beside the file that crossed: a
 * fenced command of the hypha writes there, and could swap the copy
 * between its unzipping and its reading, and a share carries what
 * appears there on to other machines. And in no temporary folder: a
 * cloud machine keeps those in memory, and an archive may hold
 * 448 MiB.
 *
 * A process stopped while it reads leaves its copy. Each reading
 * first takes away the copies of processes that are gone from this
 * machine, which the folder's name says: the machine, the process
 * and a name of its own. One whose hypha gets no later reading
 * stands until its staging folder is taken away.
 *
 * A command inside a session's fence makes no folder there, so an
 * asking that runs inside one reads no gzipped archive: it leaves
 * the archive and its record as it found them ({@link unreadHere}),
 * for the session's pi, which asks outside every fence.
 */

import { randomUUID } from "node:crypto";
import {
	closeSync,
	fstatSync,
	lstatSync,
	mkdirSync,
	openSync,
	readdirSync,
	rmdirSync,
	rmSync,
} from "node:fs";
import { hostname } from "node:os";
import { basename, dirname, join } from "node:path";
import { tidyTree } from "../files/remove-tree.ts";
import { messageOf } from "./message.ts";
import { BOUNDS } from "./scratch-goes.ts";
import {
	isGzippedName,
	plainNameOf,
	unzipFile,
	unzipHeld,
} from "./scratch-gzipped.ts";
import {
	type Laying,
	layScratch,
	READ_AS_FILE,
	type ScratchLaid,
} from "./scratch-laid.ts";
import { stagingBeside } from "./stage.ts";

/** What a copy's folder is named by, before its machine. */
const UNZIPPED = "unzipped-";

/**
 * What parts a copy's folder's name: its machine from its process
 * from a name of its own. The last two hold none, so a name is read
 * from its end, whatever its machine's name holds.
 */
const BETWEEN = "_";

/** How an archive's why opens where it is here and wasn't unzipped. */
const NOT_UNZIPPED = "wasn't unzipped";

/** An archive held open, and the bytes it holds. */
interface Opened {
	readonly fd: number;
	readonly size: number;
}

/** Whether the process `pid` runs on this machine, as far as can be told. */
function runs(pid: number): boolean {
	try {
		process.kill(pid, 0);
		return true;
	} catch (error) {
		// EPERM is a live process another user owns.
		return (error as NodeJS.ErrnoException).code !== "ESRCH";
	}
}

/**
 * Takes away each copy's folder in `staging` that a process of this
 * machine made and left: one that is gone. One that can't be taken
 * away is left for the next reading.
 */
function leftGone(staging: string): void {
	for (const name of readdirSync(staging)) {
		if (!name.startsWith(UNZIPPED)) continue;
		const parts = name.slice(UNZIPPED.length).split(BETWEEN);
		const pid = Number(parts.at(-2));
		if (parts.slice(0, -2).join(BETWEEN) !== hostname()) continue;
		if (!Number.isSafeInteger(pid) || pid === process.pid || runs(pid)) {
			continue;
		}
		tidyTree(join(staging, name));
	}
}

/**
 * Makes a folder of this process's own beside the hypha's scratch
 * `scratch` for one unzipped copy; thrown where the staging folder
 * is a link or can't be made.
 */
function folderBeside(scratch: string): string {
	const staging = stagingBeside(scratch);
	try {
		leftGone(staging);
	} catch {
		// What others left costs space, and never this reading.
	}
	const own = [hostname(), process.pid, randomUUID()].join(BETWEEN);
	const folder = join(staging, `${UNZIPPED}${own}`);
	mkdirSync(folder, { mode: 0o700 });
	return folder;
}

/** Takes the copy at `copy` away, then its folder, as far as each goes. */
function gone(copy: string): void {
	try {
		rmSync(copy, { force: true });
		rmdirSync(dirname(copy));
	} catch {
		// The next reading beside this scratch takes it, once this
		// process is gone.
	}
}

/**
 * Whether anything stands at `path`: so too where it can't be looked
 * at, which its opening then says why.
 */
function there(path: string): boolean {
	try {
		return lstatSync(path, { throwIfNoEntry: false }) !== undefined;
	} catch {
		return true;
	}
}

/**
 * Whether this process can't read the archive at `at.archive`: one
 * that crossed gzipped, where no folder can be made for its copy
 * beside the hypha's scratch `at.scratch`, as inside a session's
 * fence. What asks of such an archive leaves it and its record as
 * they stand, since nothing it could say would be the archive's own
 * state. An arrival runs inside no fence, and asks no such thing.
 */
export function unreadHere(at: {
	readonly archive: string;
	readonly scratch: string;
}): boolean {
	if (!isGzippedName(basename(at.archive))) return false;
	try {
		rmdirSync(folderBeside(at.scratch));
		return false;
	} catch {
		return true;
	}
}

/**
 * Lays the archive `laying` names as scratch-laid.ts's `layScratch`
 * does, unzipped first where it crossed gzipped. One that isn't
 * there, or goes as it is opened, is said as `layScratch` says one;
 * one that is there and doesn't unzip isn't laid, and is named by
 * the archive's own name with why. Nothing is thrown: an arrival is
 * never stopped by one.
 */
export function layCrossed(laying: Laying): ScratchLaid {
	const name = basename(laying.archive);
	if (!isGzippedName(name)) return layScratch(laying);
	// A path nothing stands at, which is laid as an archive not there.
	const nowhere = join(
		dirname(laying.archive),
		randomUUID(),
		plainNameOf(name),
	);
	if (!there(laying.archive))
		return layScratch({ ...laying, archive: nowhere });
	const unlaid = (why: string) =>
		layScratch({
			...laying,
			archive: nowhere,
			absent: `the archive ${NOT_UNZIPPED}: ${why}`,
		});
	let folder: string;
	try {
		folder = folderBeside(laying.scratch);
	} catch (error) {
		return unlaid(`no folder could be made for it (${messageOf(error)})`);
	}
	const archive = join(folder, plainNameOf(name));
	try {
		const most = (laying.bounds ?? BOUNDS).archiveBytes;
		const why = unzipFile(laying.archive, archive, most);
		if (why === undefined) return layScratch({ ...laying, archive });
		// Gone since it was looked at: awaited again, as one not there.
		if (!there(laying.archive)) {
			return layScratch({ ...laying, archive: nowhere });
		}
		return unlaid(why);
	} catch (error) {
		return unlaid(`it couldn't be read (${messageOf(error)})`);
	} finally {
		gone(archive);
	}
}

/**
 * What `read` answers of the plain archive of `held`, a file named
 * `at.name` held open: that file where it crossed plain, else a copy
 * unzipped of it beside the hypha's scratch `at.scratch`, holding
 * `at.most` bytes at the most and taken away after. Why, where it
 * crossed gzipped and wasn't unzipped.
 */
export function withPlain<T>(
	held: Opened,
	at: {
		readonly name: string;
		readonly scratch: string;
		readonly most: number;
	},
	read: (plain: Opened) => T,
): T | { readonly why: string } {
	if (!isGzippedName(at.name)) return read(held);
	let folder: string;
	try {
		folder = folderBeside(at.scratch);
	} catch (error) {
		return {
			why: `it ${NOT_UNZIPPED}: no folder could be made for it (${messageOf(error)})`,
		};
	}
	const copy = join(folder, plainNameOf(at.name));
	try {
		const why = unzipHeld(held.fd, copy, at.most);
		if (why !== undefined) return { why: `it ${NOT_UNZIPPED}: ${why}` };
		const fd = openSync(copy, READ_AS_FILE);
		try {
			return read({ fd, size: fstatSync(fd).size });
		} finally {
			closeSync(fd);
		}
	} finally {
		gone(copy);
	}
}
