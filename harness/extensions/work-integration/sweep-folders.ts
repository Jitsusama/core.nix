/**
 * The listing of every folder where the broker cuts its trees, read
 * from what this machine holds: the broker's records, the processes
 * that hold them, the last sweep's file of the trees it kept, its
 * memories of the trees its rules kept and whatever claims its caller
 * reads. `pi-sweep.ts --folders` runs it,
 * outside every host, and it changes nothing it reads.
 */

import { dirname } from "node:path";
import {
	type FoldersListed,
	foldersListed,
} from "../../lib/core/work/folders-listed.ts";
import { createTreeMemory, recallOff } from "../../lib/core/work/memory.ts";
import { cutTreeDir, treeRecordDir } from "../../lib/internal/work-records.ts";
import { sweepLockPath } from "./sweep.ts";
import { readKept, readRemembered } from "./sweep-kept.ts";

/** The argument that asks the sweeper for the listing in place of a sweep. */
const FOLDERS_FLAG = "--folders";

/** The argument that says how many seconds the listing's sizes may take. */
const WITHIN_FLAG = "--within=";

/**
 * How long the sizes may take where nobody says: a minute, which walks
 * a few million entries on a quiet disk, and which a session's shell
 * call outlasts.
 */
const FOLDERS_WITHIN_MS = 60 * 1000;

/**
 * Whether `args` ask for the listing, and for how long its sizes may
 * run: nothing where they don't, and in words why a time they give
 * can't be read.
 */
export function foldersAsked(
	args: readonly string[],
): { withinMs: number } | string | undefined {
	if (!args.includes(FOLDERS_FLAG)) return undefined;
	const within = args.find((one) => one.startsWith(WITHIN_FLAG));
	if (within === undefined) return { withinMs: FOLDERS_WITHIN_MS };
	const seconds = Number(within.slice(WITHIN_FLAG.length));
	if (!Number.isFinite(seconds) || seconds <= 0) {
		return `${within} names no time: give the seconds its sizes may take, as ${WITHIN_FLAG}300`;
	}
	return { withinMs: seconds * 1000 };
}

/** What a reading that threw said, in a line. */
function whyNot(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/**
 * List every folder under the trees as this machine stands, its sizes
 * walked for `withinMs`. The records are read with none dropped, as
 * the broker's own recall drops one whose tree is gone, and the
 * holders seen running are asked of that reading. A record's tree
 * was last used at the later of the time its record keeps and its
 * file's last write, which every ask of the tree makes. `claimedBy` gives
 * the quests that list each claimed tree, and throws why where it
 * can't. A size is an upper bound on a Mac, whose disk clones files.
 */
export async function listFolders(asked: {
	withinMs: number;
	claimedBy: () => Promise<ReadonlyMap<string, readonly string[]>>;
	platform?: NodeJS.Platform;
}): Promise<FoldersListed> {
	const dir = treeRecordDir();
	const memory = createTreeMemory(dir);
	const records = await recallOff(dir).catch(whyNot);
	const held =
		typeof records === "string"
			? records
			: await memory.heldNow(undefined, undefined, records).catch(whyNot);
	const usedAt = new Map<string, number>();
	for (const tree of typeof records === "string" ? [] : records) {
		const used = Math.max(
			tree.usedAt ?? 0,
			memory.askedAt(tree.path, tree.identity.key) ?? 0,
			usedAt.get(tree.path) ?? 0,
		);
		if (used > 0) usedAt.set(tree.path, used);
	}
	const beside = dirname(sweepLockPath());
	const paths = (trees: typeof held) =>
		typeof trees === "string" ? trees : trees.map((tree) => tree.path);
	return foldersListed({
		dir: cutTreeDir(),
		recorded: paths(records),
		held: paths(held),
		claimedBy: await asked.claimedBy().catch(whyNot),
		said: readKept(beside),
		remembered: readRemembered(beside),
		usedAt,
		cloned: (asked.platform ?? process.platform) === "darwin",
		withinMs: asked.withinMs,
	});
}

/**
 * The listing where `args` ask for it, written whole to `out`: the
 * code to exit with, or nothing where they ask for a sweep. The code
 * is 2 where the seconds they give name no time, which `tell` is
 * told. `claimedBy` reads the quests' claims, and a store it can't
 * read is said in the listing's last line.
 */
export function foldersFor(
	args: readonly string[],
	claimedBy: () => Promise<ReadonlyMap<string, readonly string[]>>,
	tell: (line: string) => void,
	out: NodeJS.WritableStream = process.stdout,
): Promise<number> | undefined {
	const asked = foldersAsked(args);
	return asked === undefined
		? undefined
		: foldersWritten(asked, claimedBy, tell, out);
}

/** Write the listing `asked` for, and answer the code to exit with. */
async function foldersWritten(
	asked: Exclude<ReturnType<typeof foldersAsked>, undefined>,
	claimedBy: () => Promise<ReadonlyMap<string, readonly string[]>>,
	tell: (line: string) => void,
	out: NodeJS.WritableStream,
): Promise<number> {
	if (typeof asked === "string") {
		tell(asked);
		return 2;
	}
	const listed = await listFolders({ ...asked, claimedBy });
	const text = `${[...listed.lines, listed.ending].join("\n")}\n`;
	// Waited on, since an exit cuts off what a pipe hasn't taken yet.
	await new Promise<void>((done) => out.write(text, () => done()));
	return 0;
}
