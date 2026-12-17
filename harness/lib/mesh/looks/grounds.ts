/**
 * What a landing is held against to say it is live: the system a
 * machine is built from, the harness code its living sessions run, or
 * both, by which files the change moved.
 *
 * Joel, 16 December: «every time i try we make tiny progress and then
 * burn tokens on not delivering anything». That evening a change to
 * the harness alone ran in every session on his laptop and read
 * «merged, not live» there, since «live» was held against the commit
 * the machine's system is built from and the harness is laid apart
 * from it. It errs the other way too: a system that holds a harness
 * change says nothing of the sessions still running the harness they
 * started with. The design's holder ruled the same day what each kind
 * of landing is held against:
 *
 * - one that moves only the harness's folder, against the code living
 *   sessions on a machine the person works at run, and it is live once
 *   any of them runs it;
 * - one that moves none of it, against the system, as before;
 * - one that moves both, or whose files could not be read whole,
 *   against both, and it is live when both hold it;
 * - where no living session on such a machine says its code, a landing
 *   the harness's code is asked of is not known, never not live;
 * - a parked session's code counts for nothing.
 *
 * Each of the two is a ground with a name: a repository's own, as a
 * change's URL names it, for the system, and that name with a mark
 * after it for the harness's code, so a point of trunk held is kept,
 * compared and left out by its ground wherever one was by its
 * repository (reach.ts, undelivered.ts, reach-read.ts). No repository
 * is named here: the harness is built from whichever repository holds
 * the commit a session says it runs, and in any other a change to a
 * folder of the same name is held against the system
 * (machine-held.ts).
 *
 * A standing kept before files were asked of says nothing of what it
 * moved. It is held against the system, as it was, until its host is
 * asked once more (own-landed.ts).
 */

import { isRecord } from "../../internal/record.ts";

/** Where the harness's code lies in the repository it is built from. */
export const CODE_FOLDER = "harness/";

/** The most files a host is asked to list of one change. */
export const MOST_FILES_READ = 100;

/** What a change moved: the harness's code alone, none of it, or both. */
export type Moves = "code" | "system" | "both";

/** The three, for a reader of what a file keeps. */
const MOVES: readonly Moves[] = ["code", "system", "both"];

/** What a file keeps of what a change moved, or none where it isn't one of the three. */
export function movesKept(value: unknown): Moves | undefined {
	return MOVES.find((one) => one === value);
}

/**
 * What a change that moved `paths` moved, where its host says it
 * changed `changed` files: both where the list is not the whole of
 * them, as past {@link MOST_FILES_READ} or with no count said, since
 * a file not listed may lie on either side.
 */
export function movesOf(
	paths: readonly string[],
	changed: number | undefined,
): Moves {
	if (changed === undefined || paths.length === 0 || changed !== paths.length) {
		return "both";
	}
	const code = paths.filter((path) => path.startsWith(CODE_FOLDER)).length;
	if (code === paths.length) return "code";
	return code === 0 ? "system" : "both";
}

/**
 * What a host's answer of one pull request says it moved, read from
 * the files it lists and how many it says changed: both where it
 * says neither whole.
 */
export function movesSaid(pull: Record<string, unknown>): Moves {
	const { changedFiles, files } = pull;
	const nodes = isRecord(files) ? files.nodes : undefined;
	const paths = (Array.isArray(nodes) ? nodes : []).flatMap((node: unknown) =>
		isRecord(node) && typeof node.path === "string" ? [node.path] : [],
	);
	return movesOf(
		paths,
		typeof changedFiles === "number" ? changedFiles : undefined,
	);
}

/** What a code's ground ends on, which no repository's name holds. */
const CODE_MARK = "#code";

/** The ground of the harness's code in `repository`. */
export function codeGround(repository: string): string {
	return `${repository}${CODE_MARK}`;
}

/** Whether `ground` is the harness's code in a repository. */
export function isCodeGround(ground: string): boolean {
	return ground.endsWith(CODE_MARK);
}

/**
 * The grounds a landing in `repository` is held against, by what it
 * moved: every one must hold it for it to be live.
 */
export function groundsOf(
	repository: string,
	moves: Moves | undefined,
): string[] {
	if (moves === "code") return [codeGround(repository)];
	if (moves === "both") return [repository, codeGround(repository)];
	return [repository];
}
