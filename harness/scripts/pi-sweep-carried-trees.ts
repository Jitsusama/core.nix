/**
 * The sweeper's pass over the trees a carry brought whose sessions
 * have ended (`lib/core/work/carried-swept.ts`), as `pi-sweep.ts` runs
 * it: after the pass over ended hyphae's trees in every run that
 * swept, or alone where asked by `--carried-trees`, and only listing,
 * changing nothing, by `--carried-trees=list`.
 *
 * Apart from `pi-sweep.ts` since it joins two workflows, which import
 * nothing of each other: the node's word of how a session stands and
 * the hyphae's word of whose a tree is are the hypha workflow's, and
 * the check of how that node is asked, what a take is paced and logged
 * by and what stands it down are the tree sweep's.
 */

import { questsRootNow } from "../extensions/quest-workflow/config.ts";
import { nodeSays } from "../extensions/quest-workflow/sessions/lanes-node.ts";
import { hyphaeOfCarried } from "../extensions/quest-workflow/sessions/trees/carried-hyphae.ts";
import { freesNothingFor } from "../extensions/work-integration/node-word-frees.ts";
import { logSweep } from "../extensions/work-integration/sweep.ts";
import { ON_A_CALL } from "../extensions/work-integration/sweep-call.ts";
import { heldFor, heldNow } from "../extensions/work-integration/sweep-held.ts";
import { callLook } from "../extensions/work-integration/sweep-passes.ts";
import { carriedTreesPass } from "../lib/core/work/carried-swept.ts";
import { armedAct } from "../lib/core/work/sweep-armed.ts";
import { heldLine } from "../lib/core/work/sweep-held.ts";

/** The argument that asks for this pass alone. */
const ALONE = "--carried-trees";

/**
 * Whether `args` ask the sweeper for this pass alone, and whether only
 * to list; nothing where they ask for a sweep. `--carried-trees=list`
 * asks for the list, and so does the flag with anything else after its
 * equals sign, since a mistyped ask to list must take nothing.
 */
export function carriedTreesAsked(
	args: readonly string[],
): { readonly listOnly: boolean } | undefined {
	if (args.some((arg) => arg.startsWith(`${ALONE}=`))) {
		return { listOnly: true };
	}
	return args.includes(ALONE) ? { listOnly: false } : undefined;
}

/** What one run of the pass is given. */
export interface CarriedTreesRun {
	readonly env: NodeJS.ProcessEnv;
	readonly listOnly: boolean;
	/** Says a line in the unit's journal. */
	readonly tell: (line: string) => void;
	/** The pause before each take but the first, as the sweep's idle takes have. */
	readonly between: () => Promise<void>;
	/** The store of this realm's hyphae; the machine's own by default. */
	readonly questsRoot?: () => Promise<string>;
	/** The pass made; the tree sweep's own by default. */
	readonly pass?: typeof carriedTreesPass;
	/** How the node is asked how sessions stand; the hypha workflow's by default. */
	readonly says?: typeof nodeSays;
	/** What the hyphae say of the trees; the hypha workflow's by default. */
	readonly hyphae?: typeof hyphaeOfCarried;
	/** The work state folder, where the whole sweep's hold lies; the machine's by default. */
	readonly state?: string;
}

/**
 * Makes the pass once and answers its runner's exit: 1 where it
 * failed, else 0.
 */
export async function carriedTreesRun({
	env,
	listOnly,
	tell,
	between,
	state,
	questsRoot = questsRootNow,
	pass = carriedTreesPass,
	says = nodeSays,
	hyphae = hyphaeOfCarried,
}: CarriedTreesRun): Promise<number> {
	try {
		const root = await questsRoot();
		// Without the check neither word lets a tree go (node-word-frees.ts).
		const frees = freesNothingFor;
		// Held as it begins, the pass lists as one asked only to list
		// does: it marks no session ended, writes no list and releases
		// nothing, so no tree's day begins (sweep-held.ts).
		const held = heldNow(state);
		if (held !== undefined) tell(heldLine("carried trees", held));
		await pass({
			listOnly: listOnly || held !== undefined,
			tell,
			node: (sessions) => says({ env, frees }, sessions),
			hyphae: (trees) => hyphae({ questsRoot: root, env, frees }, trees),
			log: logSweep,
			between,
			// The hold first, so one laid under the pass stops its next take.
			standsDownFor: async () =>
				heldFor(state) ??
				armedAct(env, Date.now()) ??
				((await callLook()) ? ON_A_CALL : undefined),
		});
		return 0;
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		tell(
			`carried trees: this machine's pass failed and took nothing more (${why}); a pass after this one asks afresh`,
		);
		return 1;
	}
}
