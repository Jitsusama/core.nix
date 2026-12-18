/** The last question of a survey: is anybody using what git would let go? */
import { createTreeMemory } from "../../../lib/core/work/memory.ts";
import {
	IN_USE,
	treeUse,
	USE_UNKNOWN,
} from "../../../lib/core/work/reclaim.ts";
import {
	CANT_SAY,
	GUARD_WORDS,
	type KeptTree,
	type SetAsideTree,
	type StrandedTree,
	setAside,
	splitStranded,
	strandedDir,
	strandedTrees,
	WORKED_IN,
} from "../../../lib/core/work/stranded.ts";
import type { OrphanPlan } from "../../../lib/core/work/tidy.ts";
import { gitRules } from "../../../lib/internal/sandbox/sandbox.ts";
import { gitRun } from "../../../lib/internal/sandbox/tree-git.ts";
import { treeRecordDir } from "../../../lib/internal/work-records.ts";
import { count } from "../../../lib/ui/count.ts";
import { treeDir } from "../broker.ts";
import { GLYPH } from "../render.ts";
import type { HeavySaid } from "./heavy-trees.ts";
import { writtenOut } from "./held.ts";

/** The trees left behind beside a checkout, and those nothing can use. */
export interface LeftBehind extends OrphanPlan {
	/** What is said of the trees a call's naming of heavy ones bears on. */
	heavy: HeavySaid;
	/** Trees git won't read that nothing holds, which reclaim sets aside. */
	stranded: StrandedTree[];
	/** Stranded trees kept for now, each saying why. */
	strandedKept: KeptTree[];
}

/**
 * A single reading covers both the trees git lists and those it won't
 * read. A partial view of the machine frees neither kind of tree.
 */
export async function keepInUse(
	plan: OrphanPlan & { heavy: HeavySaid },
	kept: readonly string[],
): Promise<LeftBehind> {
	const rules = gitRules();
	const found = strandedTrees({
		dir: treeDir(),
		kept: new Set(kept),
		refusal: (path) => {
			const run = gitRun(path, ["rev-parse", "HEAD"], rules);
			// The guard's words name a path a fenced command can choose. One
			// the tree's own session can end from inside leaves it usable.
			return "refused" in run && !run.curable ? GUARD_WORDS : undefined;
		},
	});

	const busy = await treeUse(
		[...plan.reclaimable, ...found].map((tree) => tree.path),
	);
	const split = await splitStranded(found, { busyAmong: async () => busy });
	const retained = [...plan.retained];
	const reclaimable = plan.reclaimable.filter(({ path }) => {
		if (busy !== undefined && !busy.has(path)) return true;
		retained.push({ path, why: busy === undefined ? USE_UNKNOWN : IN_USE });
		return false;
	});
	return {
		...plan,
		retained,
		reclaimable,
		stranded: split.free,
		strandedKept: split.kept,
	};
}

/**
 * Intersect the offers with the exact names tidy prints. Never follow
 * a link a caller names: the tree it points to may have changed.
 * Keep the full survey for deciding which claims cover nested trees.
 */
export function namedOffers(
	plan: LeftBehind,
	only: readonly string[],
): LeftBehind {
	const names = new Set(only.map(writtenOut));
	const named = ({ path }: { path: string }) => names.has(path);
	const known = new Set(
		[
			...plan.reclaimable,
			...plan.retained,
			...plan.stranded,
			...plan.strandedKept,
		].map((t) => t.path),
	);
	const retained = plan.retained.filter(named);
	for (const path of names) {
		if (!known.has(path))
			retained.push({
				path,
				why: "the survey did not list this tree, so check the path in work tidy",
			});
	}
	return {
		...plan,
		retained,
		reclaimable: plan.reclaimable.filter(named),
		stranded: plan.stranded.filter(named),
		strandedKept: plan.strandedKept.filter(named),
	};
}

/** A count beside the reasons, even where the listing is cut short. */
export function useSummary(kept: readonly KeptTree[]): string[] {
	const lines: string[] = [];
	for (const [why, other] of [
		[IN_USE, WORKED_IN],
		[USE_UNKNOWN, CANT_SAY],
	] as const) {
		const n = kept.filter(
			(tree) => tree.why === why || tree.why === other,
		).length;
		if (n > 0)
			lines.push(`${GLYPH.refused} Kept ${count(n, "tree", "trees")}: ${why}.`);
	}
	return lines;
}

/** Read each again at its turn: taking back the others may take minutes. */
export async function setStrandedAside(
	trees: readonly StrandedTree[],
	unread: boolean,
): Promise<SetAsideTree[]> {
	const done: SetAsideTree[] = [];
	if (trees.length === 0) return done;
	const records = createTreeMemory(treeRecordDir());
	let stopped = unread;
	for (const tree of trees) {
		const again = await splitStranded([tree], {
			busyAmong: async (paths) => (stopped ? undefined : treeUse(paths)),
		});
		for (const kept of again.kept) {
			if (kept.why === CANT_SAY) stopped = true;
			done.push({ kind: "kept", ...kept });
		}
		if (again.free.length > 0)
			done.push(
				...(await setAside(again.free, {
					into: strandedDir(treeDir()),
					records,
				})),
			);
	}
	return done;
}
