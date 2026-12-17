/**
 * The heads of a repository's open changes, asked of its host: the
 * one place every cell's pushed work stands, whatever machine it runs
 * on.
 *
 * A session read other cells' branches from the trees each presence
 * names and from the changes each hypha's record holds (heads.ts,
 * heads-recorded.ts). A machine another made is told no other
 * machine's trees, and keeps the record only of a hypha shared with
 * it: on one such machine (17 December) the two readings named the
 * branch of 10 of the repository's 281 open changes, and of 9 of the
 * 56 that had moved in two days. That day two cells on two machines
 * mended one fault in one file, each pushed, and the second learnt of
 * the first when its head no longer joined main.
 *
 * The host lists the open changes with the branch each was proposed
 * from, in one asking. It says no cell: nothing a change carries names
 * the cell that proposed it, so a branch read here alone is told by
 * its change's number, and its cell is found from that (heads.ts's
 * `UNNAMED_CELL`). Only a host this reads is asked, GitHub alone, and
 * only for the changes that moved last, to a bound.
 */

import type { Exec } from "../core/exec/index.ts";
import { isRecord } from "../internal/record.ts";
import { isBranch, type OtherHead } from "./heads.ts";

/** The most open changes one asking takes, those that moved last. */
export const MOST_PROPOSED = 100;

/** A repository on GitHub, as a tree's record keys it. */
const ON_GITHUB =
	/^github:([A-Za-z0-9][\w.-]{0,99})\/([A-Za-z0-9][\w.-]{0,99})$/;

/**
 * What the host of `repo` is asked for its open changes, or nothing
 * where the repository is on no host this reads or its name is not one
 * a query may hold.
 */
export function proposedQuery(repo: string): string | undefined {
	const named = ON_GITHUB.exec(repo);
	if (!named?.[1] || !named[2]) return undefined;
	const [, owner, name] = named;
	return `query { repository(owner: ${JSON.stringify(owner)}, name: ${JSON.stringify(name)}) { pullRequests(states: OPEN, first: ${MOST_PROPOSED}, orderBy: {field: UPDATED_AT, direction: DESC}) { nodes { number headRefName isCrossRepository } } } }`;
}

/**
 * The branches a host's `answer` says open changes were proposed from,
 * beside the session's `own`, each with its change's number and no
 * cell. A fork's branch is left out, since the remote holds none of
 * that name, and so is a name git can't be handed.
 */
export function proposedFrom(
	answer: string,
	own: ReadonlySet<string>,
): OtherHead[] {
	let said: unknown;
	try {
		said = JSON.parse(answer);
	} catch {
		// No answer of the host's: it names no branch.
		return [];
	}
	const data = isRecord(said) ? said.data : undefined;
	const repository = isRecord(data) ? data.repository : undefined;
	const pulls = isRecord(repository) ? repository.pullRequests : undefined;
	const nodes = isRecord(pulls) ? pulls.nodes : undefined;
	if (!Array.isArray(nodes)) return [];
	return nodes.flatMap((node): OtherHead[] => {
		if (!isRecord(node) || node.isCrossRepository !== false) return [];
		const { number, headRefName: branch } = node;
		if (typeof number !== "number" || !Number.isSafeInteger(number)) return [];
		if (typeof branch !== "string" || !isBranch(branch)) return [];
		return own.has(branch) ? [] : [{ branch, cells: [], change: number }];
	});
}

/**
 * The branches the open changes of `repo` were proposed from, asked of
 * its host once: none where the repository is on no host this reads,
 * and none where the host fails or says something else, which is no
 * word that no change is open.
 */
export async function proposedHeads(
	exec: Exec,
	repo: string,
	own: ReadonlySet<string>,
): Promise<OtherHead[]> {
	const query = proposedQuery(repo);
	if (query === undefined) return [];
	const asked = await exec("gh", ["api", "graphql", "-f", `query=${query}`]);
	return asked.code === 0 ? proposedFrom(asked.stdout, own) : [];
}
