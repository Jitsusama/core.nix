/**
 * The sweeper's pass over the trees of hyphae nobody will come back to
 * (`extensions/quest-workflow/sessions/trees/ended-trees-swept.ts`), as `pi-sweep.ts`
 * runs it: last in every run that swept, or alone where asked by
 * `--hypha-trees`, and only listing, changing nothing, by
 * `--hypha-trees=list`.
 *
 * Apart from `pi-sweep.ts` since it joins two workflows, which import
 * nothing of each other: the pass and the hyphae are the hypha
 * workflow's, and what a take is paced and logged by, what stands it
 * down, the modules that give providers and the check a node's word
 * is held to before it lets anything go are the tree sweep's.
 */

import { questsRootNow } from "../extensions/quest-workflow/config.ts";
import { endedTreesPass } from "../extensions/quest-workflow/sessions/trees/ended-trees-swept.ts";
import { freesNothingFor } from "../extensions/work-integration/node-word-frees.ts";
import { logSweep } from "../extensions/work-integration/sweep.ts";
import { ON_A_CALL } from "../extensions/work-integration/sweep-call.ts";
import { callLook } from "../extensions/work-integration/sweep-passes.ts";
import { loadHyphaTreeProviders } from "../extensions/work-integration/sweep-provider-modules.ts";
import { armedAct } from "../lib/core/work/sweep-armed.ts";

/** The argument that asks for this pass alone. */
const ALONE = "--hypha-trees";

/**
 * Whether `args` ask the sweeper for this pass alone, and whether only
 * to list; nothing where they ask for a sweep. `--hypha-trees=list`
 * asks for the list, and so does the flag with anything else after its
 * equals sign, since a mistyped ask to list must take nothing.
 */
export function hyphaTreesAsked(
	args: readonly string[],
): { readonly listOnly: boolean } | undefined {
	if (args.some((arg) => arg.startsWith(`${ALONE}=`))) {
		return { listOnly: true };
	}
	return args.includes(ALONE) ? { listOnly: false } : undefined;
}

/** What one run of the pass is given. */
export interface HyphaTreesRun {
	readonly env: NodeJS.ProcessEnv;
	readonly listOnly: boolean;
	/** How long one provider module may take to load and give its providers. */
	readonly loadWithinMs: number;
	/** Says a line in the unit's journal. */
	readonly tell: (line: string) => void;
	/** The pause before each take but the first, as the sweep's idle takes have. */
	readonly between: () => Promise<void>;
	/** The store of this realm's hyphae; the machine's own by default. */
	readonly questsRoot?: () => Promise<string>;
	/** The pass made; the hypha workflow's own by default. */
	readonly pass?: typeof endedTreesPass;
}

/**
 * Makes the pass once, with the providers the machine's modules give,
 * and answers its runner's exit: 1 where it failed, else 0.
 */
export async function hyphaTreesRun({
	env,
	listOnly,
	loadWithinMs,
	tell,
	between,
	questsRoot = questsRootNow,
	pass = endedTreesPass,
}: HyphaTreesRun): Promise<number> {
	try {
		await loadHyphaTreeProviders(env.PI_SWEEP_PROVIDERS, loadWithinMs, tell);
		await pass({
			questsRoot: await questsRoot(),
			listOnly,
			tell,
			log: logSweep,
			between,
			// Without it the node's word lets no tree go (node-word-frees.ts).
			frees: freesNothingFor,
			standsDownFor: async () =>
				armedAct(env, Date.now()) ??
				((await callLook()) ? ON_A_CALL : undefined),
			env,
		});
		return 0;
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		tell(
			`hypha trees: this machine's pass failed and took nothing more (${why}); a pass after this one asks afresh`,
		);
		return 1;
	}
}
