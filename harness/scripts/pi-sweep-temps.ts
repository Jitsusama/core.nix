/**
 * The sweeper's pass over the temporary folders of sealed hyphae
 * (`lib/internal/quest/workspace/temps-swept.ts`), as `pi-sweep.ts`
 * runs it: after the passes of every run that swept, or alone where
 * asked by `--temp-folders`, and only listing, changing nothing, by
 * `--temp-folders=list`. And what the sweeper reads of the hyphae's
 * records for the lines it says of their folders: each one's status
 * for the count of scratch folders, and each one's record for this
 * pass.
 *
 * Apart from `pi-sweep.ts` since it joins two workflows, which import
 * nothing of each other: the hyphae, how the node says their sessions
 * stand and who stands in a tree are the hypha workflow's, and what
 * stands a take down, where it is logged and the check a node's word
 * is held to before it lets anything go are the tree sweep's.
 *
 * Its takes are not paced as the sweep's idle takes are: each waits
 * on a look for a call, and they are a handful a pass, on a machine
 * that keeps temporary folders apart, which a person's desk doesn't.
 */

import { dirname } from "node:path";
import {
	questStatusesAt,
	storesOf,
	whyQuestsUnread,
} from "../extensions/quest-workflow/claims.ts";
import { questsRootNow } from "../extensions/quest-workflow/config.ts";
import { nodeSays } from "../extensions/quest-workflow/sessions/lanes-node.ts";
import {
	elseStoodIn,
	machineHere,
} from "../extensions/quest-workflow/verbs/tree-stood-in.ts";
import { freesNothingFor } from "../extensions/work-integration/node-word-frees.ts";
import { logSweep } from "../extensions/work-integration/sweep.ts";
import { ON_A_CALL } from "../extensions/work-integration/sweep-call.ts";
import { heldFor, heldNow } from "../extensions/work-integration/sweep-held.ts";
import { callLook } from "../extensions/work-integration/sweep-passes.ts";
import { armedAct } from "../lib/core/work/sweep-armed.ts";
import { heldLine } from "../lib/core/work/sweep-held.ts";
import { whyRealmsUnlisted } from "../lib/internal/paths.ts";
import { discoverQuests } from "../lib/internal/quest/discovery/discovery.ts";
import { isSealedStatus } from "../lib/internal/quest/status.ts";
import {
	type HyphaRead,
	type TempsSweptAsking,
	tempsSweptPass,
} from "../lib/internal/quest/workspace/temps-swept.ts";
import { questTempsApart } from "../lib/internal/quest/workspace/workspace-root.ts";

/** The argument that asks for this pass alone. */
const ALONE = "--temp-folders";

/**
 * Whether `args` ask the sweeper for this pass alone, and whether only
 * to list; nothing where they ask for a sweep. `--temp-folders=list`
 * asks for the list, and so does the flag with anything else after its
 * equals sign, or with a word that is no flag after it, since a
 * mistyped ask to list must take nothing.
 */
export function tempsAsked(
	args: readonly string[],
): { readonly listOnly: boolean } | undefined {
	if (args.some((arg) => arg.startsWith(`${ALONE}=`))) {
		return { listOnly: true };
	}
	const at = args.indexOf(ALONE);
	if (at < 0) return undefined;
	const after = args[at + 1];
	return { listOnly: after !== undefined && !after.startsWith("--") };
}

/**
 * Each hypha's status for the count of scratch folders, read where
 * the sweep read its claims, or nothing where the hyphae can't be
 * found or can't all be read: the count then calls no folder a
 * finished hypha's or nobody's.
 */
export async function questStatusesNow(): Promise<
	ReadonlyMap<string, string> | undefined
> {
	try {
		return questStatusesAt(await questsRootNow());
	} catch {
		return undefined;
	}
}

/**
 * Every hypha's record under `questsRoot` and every other realm's
 * store, by its id: its status, the store it lies in and the trees
 * it names, on whichever machine, since a tree moved here keeps the
 * record of the machine it left. The first store to hold an id says
 * it, unless that one says it is sealed and a later one that it is
 * under way, which then says it, so no copy under way is read as
 * sealed. Why they can't all be read, where they can't: a hypha left
 * out would read as one with no record, and one read from a store
 * that isn't whole may be sealed in a copy that was undone.
 */
export function hyphaeRead(
	questsRoot: string,
): ReadonlyMap<string, HyphaRead> | { readonly unread: string } {
	const unread = whyQuestsUnread(questsRoot) ?? whyRealmsUnlisted("data");
	if (unread !== undefined) return { unread };
	const hyphae = new Map<string, HyphaRead>();
	for (const store of storesOf(questsRoot)) {
		for (const [id, entry] of discoverQuests(store).index.quests) {
			const { status, trees } = entry.doc.frontMatter;
			const held = hyphae.get(id);
			if (
				held !== undefined &&
				(isSealedStatus(status) || !isSealedStatus(held.status))
			) {
				continue;
			}
			hyphae.set(id, {
				status,
				records: dirname(entry.dir),
				trees: (trees ?? []).map((tree) => tree.path),
			});
		}
	}
	return hyphae;
}

/** What one run of the pass is given beside what it is asked; a test's stand-ins. */
export interface TempsRun {
	readonly env?: NodeJS.ProcessEnv;
	/** The store of this realm's hyphae; the machine's own by default. */
	readonly questsRoot?: () => Promise<string>;
	/** The folder temporary folders lie apart under; the machine's own by default. */
	readonly temps?: string;
	/** The pass made; the machine's own by default. */
	readonly pass?: (asking: TempsSweptAsking) => Promise<void>;
	/** How the machine's nodes are asked how sessions stand; their reader by default. */
	readonly says?: typeof nodeSays;
	/** The work state folder, where the whole sweep's hold lies; the machine's by default. */
	readonly state?: string;
}

/**
 * Makes the pass once, only listing where `listOnly`, saying each
 * line through `tell`, and answers its runner's exit: 1 where it
 * failed, else 0.
 */
export async function tempsRun(
	listOnly: boolean,
	tell: (line: string) => void,
	{
		env = process.env,
		questsRoot = questsRootNow,
		temps = questTempsApart(),
		pass = tempsSweptPass,
		says = nodeSays,
		state,
	}: TempsRun = {},
): Promise<number> {
	try {
		// Held as it begins, the pass lists as one asked only to list
		// does: it marks no machine as having listed and takes no
		// folder, which nothing brings back (sweep-held.ts).
		const held = heldNow(state);
		if (held !== undefined) tell(heldLine("temporary folders", held));
		await pass({
			temps,
			listOnly: listOnly || held !== undefined,
			tell,
			log: logSweep,
			hyphae: async () => hyphaeRead(await questsRoot()),
			// Without the check the node's word lets nothing go
			// (node-word-frees.ts).
			nodeSays: (sessions) => says({ env, frees: freesNothingFor }, sessions),
			stoodIn: async (path) => (await elseStoodIn(path, machineHere()))?.why,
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
			`temporary folders: this machine's pass failed and took nothing more (${why}); a pass after this one judges them afresh.`,
		);
		return 1;
	}
}
