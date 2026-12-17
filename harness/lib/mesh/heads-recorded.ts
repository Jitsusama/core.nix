/**
 * The heads other cells pushed, read from what every machine already
 * shares of them: the changes each hypha's sessions proposed, kept
 * beside its record (lib/internal/carry/shared-changes.ts).
 *
 * A session read other cells' branches from the trees each presence
 * names (heads.ts). A machine another made is told no other machine's
 * trees, and a session working in a tree its hypha cut holds none by
 * the work records: on one such machine, of 458 live presences 351
 * were of other machines and none of those named a tree, and 51 of
 * the 107 sessions there named none of their own. So a cell's head
 * was seen only by cells beside it that had asked for their trees,
 * while 101 changes stood ready to merge.
 *
 * A hypha's record goes wherever the hypha is shared, and since each
 * machine writes there the changes its sessions proposed, with the
 * branch that holds each, the branches of every hypha a machine keeps
 * a record of can be read with no word from the cell. Only an open
 * change in the session's own repository is taken, of a hypha a live
 * presence is on, and its cells are the sessions on that hypha. A
 * hypha this machine keeps no record of is still unseen.
 */

import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { sharedChangesFrom } from "../internal/carry/shared-changes.ts";
import { isHyphaId } from "../internal/quest/creation/id.ts";
import { parseQuestDoc } from "../internal/quest/documents/quest-doc.ts";
import { answeringTo } from "./address.ts";
import { type HeadCell, isBranch, type OtherHead } from "./heads.ts";
import { isName } from "./one-line.ts";
import type { Presence } from "./presence.ts";

/** The most hyphae one reading opens the records of, so it costs a bound. */
export const MOST_HYPHAE_READ = 400;

/** No machine's name, so every machine's file of a hypha is read. */
const EVERY_MACHINE = "";

/** The largest README read for the trees it names. */
const README_MOST_BYTES = 1024 * 1024;

/**
 * The folders of the trees the record of `hypha` under `hyphae` names,
 * on whatever machine each stands; none where the record can't be
 * read. A session working in a tree its hypha cut holds it by this
 * record alone.
 */
export function recordedTrees(hyphae: string, hypha: string): string[] {
	if (!isHyphaId(hypha)) return [];
	const readme = join(hyphae, hypha, "README.md");
	try {
		if (statSync(readme).size > README_MOST_BYTES) return [];
		const doc = parseQuestDoc(readFileSync(readme, "utf8"));
		return (doc?.frontMatter.trees ?? []).map((tree) => tree.path);
	} catch {
		// No record here, or one out of reach now: it names no tree.
		return [];
	}
}

/**
 * Whether `url` is a change of the repository `repo` names, as a tree
 * names one (`github:owner/name`). A repository on another host is
 * told apart by nothing here, so none of its changes is taken.
 */
export function changeIsOf(repo: string, url: string): boolean {
	const named = /^github:([^/\s]+\/[^/\s]+)$/.exec(repo)?.[1];
	if (named === undefined) return false;
	return url
		.toLowerCase()
		.startsWith(`https://github.com/${named.toLowerCase()}/pull/`);
}

/**
 * The branches that hold the open changes the hypha `hypha` proposed
 * in `repo`, as every machine's file beside its record under `hyphae`
 * says them at `now`, sorted; none where it keeps no record here.
 */
export function recordedBranches(
	hyphae: string,
	hypha: string,
	repo: string,
	now: number,
): string[] {
	if (!isHyphaId(hypha)) return [];
	const { from } = sharedChangesFrom(
		join(hyphae, hypha),
		hypha,
		EVERY_MACHINE,
		now,
	);
	const branches = new Set<string>();
	for (const file of from) {
		for (const change of file.changes) {
			const head = change.stands?.head;
			if (change.stands?.state !== "open" || head === undefined) continue;
			if (isBranch(head) && changeIsOf(repo, change.url)) branches.add(head);
		}
	}
	return [...branches].sort();
}

/**
 * The sessions on each other hypha than the session's own, by the
 * address each signs with: those that haven't ended, the session
 * itself left out.
 */
export function cellsByHypha(
	self: { readonly session: string; readonly hypha?: string },
	everyone: readonly Presence[],
): Map<string, HeadCell[]> {
	const cells = new Map<string, HeadCell[]>();
	for (const one of everyone) {
		const hypha = one.quest;
		if (one.session === self.session || one.ended !== undefined) continue;
		if (hypha === undefined || hypha === self.hypha) continue;
		const address = answeringTo(one, everyone)[0];
		if (address === undefined) continue;
		cells.set(hypha, [
			...(cells.get(hypha) ?? []),
			{
				address,
				...(one.machine !== undefined && isName(one.machine)
					? { machine: one.machine }
					: {}),
			},
		]);
	}
	return cells;
}

/**
 * The branches other hyphae's open changes in `repo` are on, beside
 * the session's `own`, each with the sessions on that hypha by the
 * address each signs with. Only a hypha a session that hasn't ended is
 * on is read, the session's own left out, `MOST_HYPHAE_READ` at most.
 */
export function recordedHeads(
	self: { readonly session: string; readonly hypha?: string },
	hyphae: string,
	repo: string,
	own: ReadonlySet<string>,
	everyone: readonly Presence[],
	now: number,
): OtherHead[] {
	return [...cellsByHypha(self, everyone)]
		.sort(([one], [other]) => one.localeCompare(other))
		.slice(0, MOST_HYPHAE_READ)
		.flatMap(([hypha, on]) =>
			recordedBranches(hyphae, hypha, repo, now)
				.filter((branch) => !own.has(branch))
				.map((branch) => ({ branch, cells: on })),
		);
}
