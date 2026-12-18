/**
 * What this machine's last carry of a session took from it, kept in
 * the machine's own state as the carry itself held it.
 *
 * A carry's done file and the patches beside it lie in its hypha's
 * handover, where a fenced command of any session of the hypha
 * writes, for as long as the session is away. A carry that lets a
 * tree go on a session's return (given-back.ts) holds the tree
 * against what went: on that branch, at that commit, with those
 * uncommitted changes. Held against the done file, a command that
 * wrote that file anew to match a tree's present state had the tree
 * judged as standing as it was left, and work made in it since
 * taken with it. So the carry writes down here, as it places its
 * done file, each tree as it named it and the SHA-256 of each
 * tree's patch, and a tree is let go by that word alone: nothing in
 * the handover is read for it again. No fenced command writes under
 * the machine's state.
 *
 * One file a session, written whole by each carry of it from here,
 * so it says the last one only; a carry that can't write it down
 * takes away what the one before it wrote, and nothing is then let
 * go by either.
 *
 * What it leaves: a patch is summed where it is staged, in the
 * handover, moments after git wrote it. A command that put another
 * in its place in between has that one's sum written down, and the
 * other machine is sent that one; a tree here is let go by it only
 * where its changes are then the very ones that command wrote.
 */

import { createHash } from "node:crypto";
import { createReadStream, rmSync } from "node:fs";
import { join } from "node:path";
import { pipeline } from "node:stream/promises";
import { readPlain } from "../../core/work/plain-file.ts";
import { stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { writeWhole } from "../write-whole.ts";
import { carryOf } from "./arrival-holds.ts";
import { type HandedTree, isHandedTree } from "./handover.ts";

/** One tree a carry took, as its done file names it. */
export interface LeftTree {
	readonly tree: HandedTree;
	/** The SHA-256 of its patch as the carry staged it, in hex, where it has one. */
	readonly changes?: string;
}

/** What one carry of a session from this machine took. */
export interface LeftBy {
	/** The carry, as its done file's time names it ({@link carryOf}). */
	readonly carry: string;
	/** The hypha its done file names. */
	readonly quest: string;
	readonly trees: readonly LeftTree[];
}

/** The most trees one carry's file names; a carry of more writes none down. */
export const MOST_LEFT = 256;

/** The most such a file is read to, in bytes. */
const LEFT_LIMIT = 4 * 1024 * 1024;

/** A session's id as a file may be named for it. */
const NAMED = /^[A-Za-z0-9_][A-Za-z0-9._-]*$/;

const SUM = /^[0-9a-f]{64}$/;

/** The folder the files lie in, beside the work tool's tree records. */
export function leftDir(): string {
	return join(stateDir("work"), "left");
}

/** The SHA-256 of the file at `path`, in hex, read as a stream. */
async function sumOf(path: string): Promise<string> {
	const hash = createHash("sha256");
	await pipeline(createReadStream(path), hash);
	return hash.digest("hex");
}

/**
 * Each of `trees` with the sum of its patch as it lies in `staged`,
 * the folder the carry staged it in, or nothing where one can't be
 * read: a carry that can't say all it took says none of it.
 */
export async function leftOf(
	trees: readonly HandedTree[],
	staged: string,
): Promise<LeftTree[] | undefined> {
	try {
		const left: LeftTree[] = [];
		for (const tree of trees) {
			left.push(
				tree.patch === undefined
					? { tree }
					: { tree, changes: await sumOf(join(staged, tree.patch)) },
			);
		}
		return left;
	} catch {
		// As the header says: nothing is then let go by this carry.
		return undefined;
	}
}

function treeIn(said: unknown): LeftTree | undefined {
	if (!isRecord(said) || !isHandedTree(said.tree)) return undefined;
	const { tree, changes } = said;
	if (tree.patch === undefined) {
		return changes === undefined ? { tree } : undefined;
	}
	return typeof changes === "string" && SUM.test(changes)
		? { tree, changes }
		: undefined;
}

/**
 * What the last carry of `session` from this machine wrote down, or
 * nothing where none did, the file can't be read, or any tree in it
 * is not as a carry writes one: a word that is not whole is no word.
 */
export function leftBy(
	session: string,
	dir: string = leftDir(),
): LeftBy | undefined {
	if (!NAMED.test(session)) return undefined;
	try {
		const text = readPlain(join(dir, `${session}.json`), LEFT_LIMIT);
		const said: unknown = text === undefined ? undefined : JSON.parse(text);
		if (!isRecord(said) || typeof said.quest !== "string") return undefined;
		const carry = carryOf(said.carry);
		if (carry === undefined || !Array.isArray(said.trees)) return undefined;
		if (said.trees.length > MOST_LEFT) return undefined;
		const trees = said.trees.map(treeIn);
		const whole = trees.filter((one) => one !== undefined);
		return whole.length === trees.length
			? { carry, quest: said.quest, trees: whole }
			: undefined;
	} catch {
		// Cut short or no JSON: no carry is known by it.
		return undefined;
	}
}

/**
 * Writes down what a carry of `session` took, over what the one
 * before it wrote, or takes that away where this one has nothing to
 * say: it took more trees than a file names, or says no time. Throws
 * where it can't, for its caller to pass over.
 */
export function noteLeft(
	session: string,
	left: LeftBy | undefined,
	dir: string = leftDir(),
): void {
	if (!NAMED.test(session)) return;
	const file = join(dir, `${session}.json`);
	if (left === undefined || left.trees.length > MOST_LEFT) {
		rmSync(file, { force: true });
	} else writeWhole(file, `${JSON.stringify(left)}\n`);
}

/**
 * Writes down that the carry of `session` whose done file says the
 * time `at` took `trees`, for `quest`; where it can't, or the carry
 * says no time or no trees, takes away what the carry before it
 * wrote. Never throws: a carry goes whether or not it is written
 * down. The hypha's own carry is of trees no session gives back.
 */
export function leftNoted(
	session: string,
	quest: string,
	at: unknown,
	trees: readonly LeftTree[] | undefined,
	dir: string = leftDir(),
): void {
	if (session === quest) return;
	const carry = carryOf(at);
	const left =
		carry === undefined || trees === undefined
			? undefined
			: { carry, quest, trees };
	try {
		noteLeft(session, left, dir);
	} catch {
		try {
			noteLeft(session, undefined, dir);
		} catch {
			// The state can't be written at all: the next carry reads a
			// word of another carry than the one its arrival is told of.
		}
	}
}
