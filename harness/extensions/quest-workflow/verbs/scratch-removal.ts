/**
 * What sealing a quest does to its scratch: the folder here removed,
 * with what it held said, and the scratch other machines hold named,
 * since a seal can't remove that from here. Both a single seal and a
 * sweep say these.
 *
 * The folder here stays where a carry from this machine is owed a
 * settle (lib/internal/carry/left-unsettled.ts): the done file that
 * settle reads lies in it, and with it gone the trees the carry left
 * here stood for good.
 */

import { hostname } from "node:os";
import {
	questWorkspace,
	removeQuestWorkspace,
	type WorkspaceUsers,
} from "../../../lib/core/internal/quest/workspace.ts";
import {
	leftUnsettled,
	type Unsettled,
	unsettledSaid,
} from "../../../lib/internal/carry/left-unsettled.ts";
import {
	duMeasure,
	formatSize,
	type Measure,
	type Size,
} from "../../../lib/internal/quest/workspace/footprint.ts";
import {
	machinesHoldingScratch,
	scratchElsewhereSaid,
	sharedScratchMachines,
} from "../../../lib/internal/quest/workspace/scratch-elsewhere.ts";
import {
	cacheWorkspacesRoot,
	questTempsRoot,
} from "../../../lib/internal/quest/workspace/workspace-root.ts";
import type { QuestSession } from "../../../lib/quest/index.ts";
import { dropTempLink } from "../scratch.ts";
import { defaultWorkspaceRoot, workspaceDirOf } from "../workspace.ts";

/**
 * What a seal says of the quest's scratch on other machines, which it
 * can't remove from here: each machine its sessions ran on, or a share
 * copied its scratch to. Nothing when none other holds any.
 */
export function scratchLeftElsewhere(
	questId: string,
	sessions: readonly QuestSession[],
	here: string = hostname(),
	env: NodeJS.ProcessEnv = process.env,
): string | undefined {
	return scratchElsewhereSaid(
		machinesHoldingScratch(sessions, here, sharedScratchMachines(questId, env)),
	);
}

/** The carries from this machine that `hypha`'s scratch under `workspaces` is kept for. */
type Owed = (workspaces: string, hypha: string) => readonly Unsettled[];

const owedHere: Owed = (workspaces, hypha) =>
	leftUnsettled({ workspaces, hypha });

/**
 * Why a seal would leave the quest's scratch folder standing for a
 * carry's settle, as {@link scratchRemoved} says it after the folder
 * and what it held; nothing where it would remove it.
 */
export function scratchKeptFor(
	questId: string,
	root: string = defaultWorkspaceRoot(),
	owed: Owed = owedHere,
): string | undefined {
	return unsettledSaid(questId, owed(root, questId));
}

/**
 * How long a conclude may spend measuring the workspace it keeps.
 *
 * The largest workspace here, 19 GB, took a quarter of a second with
 * the cache warm, and all 133 took eleven seconds cold. A conclude
 * waits on this, so one slower than the deadline says "at least"
 * rather than holding it up.
 */
const CONCLUDE_MEASURE_MS = 5_000;

/**
 * Remove a sealed quest's scratch folder, its caches and builds with it,
 * and say what that freed: a cache goes with its owner, not with its
 * age. One a process or hosted conversation still works in stays for
 * the disk guard, and one `owed` names a carry for, which reads the
 * hypha's own handover under `root`, stays for that carry's settle,
 * said with the command that asks it. Nothing
 * when it has no scratch folder. Its temporary folder under `temps`,
 * where those lie apart from the scratches, is counted and goes with
 * it, and stays with it.
 */
export async function scratchRemoved(
	questId: string | null,
	signal?: AbortSignal,
	measure: Measure = duMeasure({
		deadlineMs: CONCLUDE_MEASURE_MS,
		...(signal ? { signal } : {}),
	}),
	root: string = defaultWorkspaceRoot(),
	users?: WorkspaceUsers,
	temps: string | undefined = questTempsRoot(),
	owed: Owed = owedHere,
): Promise<string | undefined> {
	const dir = questId ? workspaceDirOf(root, questId) : undefined;
	if (!questId || !dir) return undefined;
	const apart = temps ? questWorkspace(root, questId, temps).tmp : undefined;
	const size = both(
		await measure(dir),
		apart ? await measure(apart) : undefined,
	);
	const held = size ? `, which held ${formatSize(size)}` : "";
	const unsettled = scratchKeptFor(questId, root, owed);
	if (unsettled) return `Left its scratch folder${held}: ${unsettled}`;
	const removal = await removeQuestWorkspace(root, questId, users, temps);
	if (removal.removed) {
		dropTempLink(questId, undefined, cacheWorkspacesRoot());
		return `Removed its scratch folder${held}.`;
	}
	if (removal.why === "in use") {
		return `Left its scratch folder${held}, since a process or a hosted conversation still works in it; the disk guard takes it once nothing does.`;
	}
	if (removal.why === "stuck") {
		const why =
			removal.error instanceof Error ? ` (${removal.error.message})` : "";
		return `Could not remove all of its scratch folder${held}${why}; the disk guard takes what is left.`;
	}
	return undefined;
}

/** What two folders hold together, where either was measured. */
function both(
	one: Size | undefined,
	other: Size | undefined,
): Size | undefined {
	if (!one || !other) return one ?? other;
	return {
		bytes: one.bytes + other.bytes,
		complete: one.complete && other.complete,
	};
}
