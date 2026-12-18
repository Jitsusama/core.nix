/**
 * A tree a hypha added, written down for the session that added it,
 * in a folder of this machine's own that only this record lies in.
 *
 * A hypha's README lists its trees, and a README is a file a share
 * brings and any session of the hypha writes: by its word alone no
 * folder leaves a machine. The hypha's last session to leave takes a
 * listed tree only where a record of this machine's says which
 * sessions hold it (`harness/lib/internal/carry/quest-trees-along.ts`),
 * and a tree `tree-add` cut had none, so it stayed behind with what
 * was committed in it since. This is that record.
 *
 * It lies apart from the work tool's records, which a sweep, the
 * fence, pi's folder trust and the work tool's own listing all read:
 * a hypha's tree is none of theirs, and a record among them would be
 * read as a tree the session holds to write in, to be trusted in and
 * to answer for. Only the carry reads this one, and only for a tree
 * the hypha's README lists too. The folder lies in pi's own state,
 * which a fenced command can't write.
 *
 * The record names the folder the tree's checkout stands in, by the
 * path the disk has it at, and which folder that was. It says
 * nothing once anything else stands there: a link put in its place,
 * or along the way to it, or a folder made anew. What it can't tell:
 * a folder made anew that the disk gave the same number. A tree
 * added again at a place replaces the record, so only the session
 * that added what stands there is named. `tree-adopt` writes none:
 * what it takes up may be the person's own checkout, which a README
 * line must not send anywhere.
 *
 * A tree that goes by this record is let go on the machine it left
 * once its arrival is confirmed, as any tree a done file names is
 * (`harness/lib/internal/carry/settle.ts`): that is meant, since the
 * tree then stands whole where its hypha's sessions are. One its
 * carry names at a place of its own
 * (`harness/lib/internal/carry/along-placed.ts`) is let go so too,
 * where it stood: its done file names that place and says where the
 * tree stands (`harness/lib/internal/carry/stood-at.ts`).
 */

import { createHash } from "node:crypto";
import {
	mkdirSync,
	readdirSync,
	readFileSync,
	realpathSync,
	rmSync,
	statSync,
} from "node:fs";
import { join } from "node:path";
import type { QuestResult } from "../../../core/quest/verbs/shared.ts";
import { oneLine } from "../../../mesh/one-line.ts";
import { messageOf } from "../../carry/message.ts";
import { stateDir } from "../../paths.ts";
import { writeWhole } from "../../write-whole.ts";
import { checkoutFolder } from "./tree-place.ts";

/** A tree a hypha added, as its record names it. */
export interface AddedTree {
	/** The folder its checkout stands in, as the disk has it. */
	readonly path: string;
	/** The sessions the record names: the one that added it. */
	readonly sessions: readonly string[];
}

/** The folder of the records of the trees hyphae added on this machine. */
export function addedTreeDir(): string {
	return join(stateDir("work"), "added");
}

/**
 * A `tree-add` answer with its tree written down for `session`, and
 * what a carry does with the tree said after it where it couldn't
 * be. A refusal is answered as it was, and so is an answer to a
 * session with no id, which nothing carries.
 */
export function withAddedHeld(
	result: QuestResult,
	session: string | undefined,
	dir?: string,
): QuestResult {
	if (!result.ok || session === undefined) return result;
	const tree = result.details?.tree;
	const path =
		typeof tree === "object" && tree !== null && "path" in tree
			? tree.path
			: undefined;
	if (typeof path !== "string") return result;
	const unheld = holdAddedTree(path, session, dir);
	return unheld === undefined
		? result
		: { ...result, message: `${result.message}\n\n${unheld}` };
}

/**
 * Write the tree a hypha added at `path` down in `dir` as added by
 * `session`, in place of any record of that folder, and take away
 * each record there of a tree that no longer stands. Answers nothing
 * once it is written, and else what a carry then does with the tree,
 * and why.
 */
export function holdAddedTree(
	path: string,
	session: string,
	dir: string = addedTreeDir(),
): string | undefined {
	try {
		const folder = realpathSync(checkoutFolder(path));
		mkdirSync(dir, { recursive: true });
		for (const name of recordsIn(dir)) {
			if (read(join(dir, name)) === undefined) {
				rmSync(join(dir, name), { force: true });
			}
		}
		const record = {
			path: folder,
			sessions: [session],
			folder: numberOf(folder),
		};
		writeWhole(join(dir, fileFor(folder)), JSON.stringify(record, null, 2));
		return undefined;
	} catch (error) {
		return `This machine couldn't write down that this session added the tree (${oneLine(messageOf(error))}), so a carry of its hypha's sessions leaves the tree here. Push what is committed in it before the last of them is carried.`;
	}
}

/**
 * The trees the records in `dir` name that still stand as they were
 * added; none where there is no such folder. A record that can't be
 * read, or whose tree is gone or is another folder now, names none.
 */
export function addedTreesRead(dir: string = addedTreeDir()): AddedTree[] {
	return recordsIn(dir).flatMap((name) => {
		const tree = read(join(dir, name));
		return tree === undefined ? [] : [tree];
	});
}

/** The records' file names in `dir`; none where it can't be listed. */
function recordsIn(dir: string): string[] {
	try {
		return readdirSync(dir).filter((name) => name.endsWith(".json"));
	} catch {
		// No folder yet, or one out of reach: no record says anything.
		return [];
	}
}

/** The file a record of `folder` is written as. */
function fileFor(folder: string): string {
	return `${createHash("sha256").update(folder).digest("hex").slice(0, 32)}.json`;
}

/** Which folder stands at `path`, as the disk numbers it. */
function numberOf(path: string): string {
	const at = statSync(path);
	return `${at.dev}:${at.ino}`;
}

/**
 * The record at `file`, where its tree still stands as it was added:
 * at a path with no link in it, the same folder as then.
 */
function read(file: string): AddedTree | undefined {
	try {
		const said: unknown = JSON.parse(readFileSync(file, "utf8"));
		if (typeof said !== "object" || said === null) return undefined;
		const { path, sessions, folder } = said as Record<string, unknown>;
		if (typeof path !== "string" || typeof folder !== "string") {
			return undefined;
		}
		if (!Array.isArray(sessions) || sessions.length === 0) return undefined;
		const named = sessions.filter(
			(one): one is string => typeof one === "string",
		);
		if (named.length !== sessions.length) return undefined;
		if (realpathSync(path) !== path || numberOf(path) !== folder) {
			return undefined;
		}
		return { path, sessions: named };
	} catch {
		// Half written, gone since the listing, or its tree gone: unsaid.
		return undefined;
	}
}
