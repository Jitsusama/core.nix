/**
 * Concluding or retiring quests by id, the loaded one aside: core
 * seals the records, a conclude holds each to the record audit, and
 * each one's scratch goes, said in full since `undo` never brings it
 * back. A quest held for the person's word is left open, as a close
 * by its own session leaves it (../sessions/held-by-id.ts).
 */

import { existsSync } from "node:fs";
import {
	auditQuestRecord,
	isRecordSound,
} from "../../../lib/core/internal/quest/record-audit.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendHarnessLog } from "../../../lib/internal/quest/documents/harness-log.ts";
import { reapQuestScratchDir } from "../../../lib/internal/quest/workspace/scratch.ts";
import { clearWaiting, waitingFolder } from "../../../lib/mesh/waiting.ts";
import { count } from "../../../lib/ui/count.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { wakeSealedQuestParks } from "../ends-with-quest.ts";
import { recordBreakage } from "../record-watch.ts";
import type { HeldForWord } from "../sessions/held-by-id.ts";
import type { QuestState } from "../state.ts";
import { defaultWorkspaceRoot, workspaceDirOf } from "../workspace.ts";
import {
	scratchKeptFor,
	scratchLeftElsewhere,
	scratchRemoved,
	scratchStays,
} from "./scratch-removal.ts";
import { openChangesLeft, ownDraftsEnded } from "./seal.ts";
import { type QuestResult, type QuestToolParams, refuse } from "./shared.ts";
import { bulkConcludeOrRetire } from "./structural.ts";

/** A quest a sweep held back, and what its record needs first. */
interface HeldQuest {
	id: string;
	lines: string[];
}

/**
 * The quests in a conclude sweep whose records are not whole, held to
 * the same audit a single conclude is. Unknown ids and quests already
 * concluded pass through, so core answers for them as it always has.
 */
function unwholeRecords(questsRoot: string, targets: string[]): HeldQuest[] {
	const { index } = discoverQuests(questsRoot);
	const held: HeldQuest[] = [];
	for (const id of targets) {
		const entry = index.quests.get(id);
		if (!entry || entry.doc.frontMatter.status === "concluded") continue;
		const audit = auditQuestRecord(entry.dir);
		if (isRecordSound(audit)) continue;
		const workspace = workspaceDirOf(defaultWorkspaceRoot(), id) ?? "";
		const lines = recordBreakage(audit, workspace).map((b) => b.line);
		held.push({ id, lines });
	}
	return held;
}

function describeHeld(held: HeldQuest[]): string {
	return held
		.map(({ id, lines }) => `${id}:\n${lines.map((l) => `- ${l}`).join("\n")}`)
		.join("\n");
}

/**
 * Conclude or retire a list of quests, then remove what each one's
 * conclude would have: its whole scratch folder and any scratch
 * recorded before workspaces. Core seals the records; the workspace
 * root is this package's to know.
 *
 * Both the answer and a dry run's say which scratch folders go, since
 * `undo` brings back only status and priority: on 2026-11-04 a sweep
 * of 11 quests said it was reversible and took 1,010 files an archive
 * of them was to keep (N10TYF [1ed1ae94]).
 *
 * A conclude holds each record to the audit a single conclude does,
 * concluding the whole ones and naming the rest with what to put right,
 * so one untidy quest neither slips through nor stalls the batch. A
 * retire is abandoned as it stands, as it is one quest at a time, and
 * closes the drafts each quest proposed, as one quest's retire does.
 */
async function sweepRecords(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
): Promise<QuestResult> {
	const targets = (params.id ?? "")
		.split(",")
		.map((t) => t.trim())
		.filter((t) => t.length > 0);
	const held =
		action === "conclude" ? unwholeRecords(state.questsRoot, targets) : [];
	const heldIds = new Set(held.map((h) => h.id));
	const sweeping = targets.filter((id) => !heldIds.has(id));
	if (held.length > 0 && sweeping.length === 0) {
		return refuse(
			`No record in the batch is whole yet, so nothing was autolysed. Put these right first:\n${describeHeld(held)}`,
		);
	}
	const swept = bulkConcludeOrRetire(state, action, {
		...params,
		id: sweeping.join(","),
	});
	if (!swept.ok) return swept;
	const result: QuestResult =
		held.length === 0
			? swept
			: {
					...swept,
					message: `${swept.message} ${swept.details?.dryRun ? "Would skip" : "Skipped"} ${count(held.length, "hypha", "hyphae")} whose record is not whole yet; put these right, then autolyse ${held.length === 1 ? "it" : "them"}:\n${describeHeld(held)}`,
					details: { ...swept.details, skipped: [...heldIds] },
				};
	const changes = (result.details?.changes ?? []) as { id: string }[];
	const { index } = discoverQuests(state.questsRoot);
	if (result.details?.dryRun) {
		return {
			...result,
			message: `${result.message}\n${scratchToGo(changes, index)}`,
		};
	}
	const removed: string[] = [];
	const stayed: string[] = [];
	const left: string[] = [];
	const woken: string[] = [];
	const open: string[] = [];
	for (const { id } of changes) {
		// What it had waiting on the person goes with it, as a single
		// conclude's does, so Needs You never shows a sealed quest's item.
		clearWaiting(waitingFolder(), id);
		const entry = index.quests.get(id);
		if (!entry) continue;
		const older = entry.doc.frontMatter.scratchDir ?? null;
		if (reapQuestScratchDir(entry.dir, older)) {
			appendHarnessLog(entry.dir, "Reaped the managed scratch directory.");
			removed.push(
				`${id}: Removed its older scratch directory, ${displayPath(older ?? "")}.`,
			);
		}
		if (id === state.questId) state.scratchDir = null;
		const said = await scratchRemoved(
			id,
			undefined,
			undefined,
			undefined,
			state.inUse,
		);
		if (said) {
			appendHarnessLog(entry.dir, said);
			// A folder left is said apart, as a dry run says it: under what
			// went for good it read as gone.
			(scratchStays(said) ? stayed : removed).push(`${id}: ${said}`);
		}
		const elsewhere = scratchLeftElsewhere(
			id,
			entry.doc.frontMatter.sessions ?? [],
		);
		if (elsewhere) {
			appendHarnessLog(entry.dir, elsewhere);
			left.push(`${id}: ${elsewhere}`);
		}
		const woke = wakeSealedQuestParks(id);
		if (woke) {
			appendHarnessLog(entry.dir, woke);
			woken.push(`${id}: ${woke}`);
		}
		const stillOpen =
			action === "retire"
				? await ownDraftsEnded(id, state.questsRoot)
				: openChangesLeft(id);
		if (stillOpen) {
			appendHarnessLog(entry.dir, stillOpen);
			open.push(`${id}: ${stillOpen}`);
		}
	}
	const beyond =
		(stayed.length === 0
			? ""
			: `\nWhat it left standing here:\n${stayed.map((l) => `- ${l}`).join("\n")}`) +
		(left.length === 0
			? ""
			: `\nWhat it couldn't remove from here:\n${left.map((l) => `- ${l}`).join("\n")}`) +
		(woken.length === 0
			? ""
			: `\nTheir parked sessions:\n${woken.map((l) => `- ${l}`).join("\n")}`) +
		(open.length === 0
			? ""
			: `\n${action === "retire" ? "The changes they proposed" : "Changes they proposed, left open"}:\n${open.map((l) => `- ${l}`).join("\n")}`);
	return {
		...result,
		message:
			(removed.length === 0
				? `${result.message} ${stayed.length === 0 ? "None had a scratch folder to remove" : "None of their scratch folders was removed"}; ${UNDO_KEEPS}.`
				: `${result.message}\nWhat went with them, for good, since ${UNDO_KEEPS}:\n${removed.map((l) => `- ${l}`).join("\n")}`) +
			beyond,
	};
}

/**
 * Conclude or retire the quests `params` names by id, but those
 * `heldForWord` answers are held for the person's word, which stay
 * open: the rest are swept, and the answer names each one held with
 * what its session is told of it. Where every quest named is held,
 * nothing is swept and that is the refusal. With no `heldForWord`
 * none is held: what closes a hypha on no call of its session's has
 * read who asked for it already.
 */
export async function sweepQuests(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
	heldForWord?: () => Promise<HeldForWord[]>,
): Promise<QuestResult> {
	const waits = (await heldForWord?.()) ?? [];
	const [first] = waits;
	if (first === undefined) return sweepRecords(state, action, params);
	const waiting = new Set(waits.map((one) => one.id));
	const free = (params.id ?? "")
		.split(",")
		.map((t) => t.trim())
		.filter((t) => t.length > 0 && !waiting.has(t));
	const raised = waits.filter((one) => one.raised).length;
	const each =
		waits.map(({ id, why }) => `- ${id}: ${why}`).join("\n") +
		(raised === 0
			? ""
			: `\nThis call raised ${count(raised, "row")} for the person's word.`);
	const closed = action === "conclude" ? "concluded" : "retired";
	if (free.length === 0) {
		return refuse(
			waits.length === 1
				? first.why
				: `Nothing was ${closed}: each hypha named is held for the person's word.\n${each}`,
		);
	}
	const said = `Held ${count(waits.length, "hypha", "hyphae")} for the person's word, not ${closed}:\n${each}`;
	const swept = await sweepRecords(state, action, {
		...params,
		id: free.join(","),
	});
	if (!swept.ok) return refuse(`${swept.guidance}\n${said}`);
	return {
		...swept,
		message: `${swept.message}\n${said}`,
		details: { ...swept.details, heldForWord: [...waiting] },
	};
}

/** What `undo` gives back of a sweep, said wherever a sweep answers. */
const UNDO_KEEPS =
	"undo brings back only their status and priority, never a scratch folder";

/**
 * What a dry run of a sweep would remove: each quest's scratch folder
 * that exists, and any scratch recorded before workspaces. One a
 * carry from this machine is owed a settle by is named apart, as
 * staying, with why.
 */
function scratchToGo(
	changes: readonly { id: string }[],
	index: ReturnType<typeof discoverQuests>["index"],
): string {
	const going: string[] = [];
	const staying: string[] = [];
	const left: string[] = [];
	for (const { id } of changes) {
		const dir = workspaceDirOf(defaultWorkspaceRoot(), id);
		const older = index.quests.get(id)?.doc.frontMatter.scratchDir;
		const kept = dir && existsSync(dir) ? scratchKeptFor(id) : undefined;
		if (dir && kept) staying.push(`  ${id}: ${displayPath(dir)}/: ${kept}`);
		const paths = [
			...(dir && existsSync(dir) && !kept ? [`${displayPath(dir)}/`] : []),
			...(older && existsSync(older) ? [displayPath(older)] : []),
		];
		if (paths.length > 0) going.push(`  ${id}: ${paths.join(", ")}`);
		const elsewhere = scratchLeftElsewhere(
			id,
			index.quests.get(id)?.doc.frontMatter.sessions ?? [],
		);
		if (elsewhere) left.push(`  ${id}: ${elsewhere}`);
	}
	const stays =
		staying.length === 0
			? ""
			: `\nWhat it leaves standing here:\n${staying.join("\n")}`;
	const beyond = `${stays}${
		left.length === 0
			? ""
			: `\nWhat it can't remove from here:\n${left.join("\n")}`
	}`;
	if (going.length === 0) {
		return `None has a scratch folder to remove; ${UNDO_KEEPS}.${beyond}`;
	}
	return `Run for real, it also removes ${going.length === 1 ? "this scratch folder" : `these ${going.length} scratch folders`}, whole, and ${UNDO_KEEPS}; move what is worth keeping into each hypha's attachments/ first:\n${going.join("\n")}${beyond}`;
}
