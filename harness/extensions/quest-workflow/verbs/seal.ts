/**
 * Sealing the loaded quest, once it has been named, and reopening a
 * sealed one: the record held to its audit, its trees pruned, its
 * documents sealed with it, the seal journalled for `undo`, and its
 * scratch removed.
 */

import { basename, dirname, join } from "node:path";
import {
	auditQuestRecord,
	isRecordSound,
} from "../../../lib/core/internal/quest/record-audit.ts";
import { saidStatus } from "../../../lib/core/quest/said.ts";
import type { SessionPlace } from "../../../lib/core/quest/state.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { abortedPlanSaid } from "../../../lib/internal/quest/documents/plan-at-close.ts";
import { primaryPlanDriftIn } from "../../../lib/internal/quest/documents/plan-drift.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import {
	type JournalChange,
	recordStructuralOp,
} from "../../../lib/internal/quest/fields/structural-journal.ts";
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { gitToGiveBack } from "../../../lib/internal/quest/workspace/carried-git.ts";
import {
	carriedTo,
	type GiveBackGit,
	givenBack,
	wouldStand,
} from "../../../lib/internal/quest/workspace/carried-here.ts";
import { reapQuestScratchDir } from "../../../lib/internal/quest/workspace/scratch.ts";
import { standsHereUnrecorded } from "../../../lib/internal/quest/workspace/tree-place.ts";
import {
	listTreesOnQuest,
	removeTreeFromQuest,
	setPendingPrune,
} from "../../../lib/internal/quest/workspace/trees.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import {
	type DraftsAsked,
	draftHost,
	draftsEndedSaid,
	draftsToClose,
	endOwnDrafts,
	ownDraftsRead,
} from "../../../lib/mesh/looks/own-drafts.ts";
import { openLeftSaid } from "../../../lib/mesh/looks/own-open.ts";
import { oneLine } from "../../../lib/mesh/one-line.ts";
import { clearWaiting, waitingFolder } from "../../../lib/mesh/waiting.ts";
import type { QuestTree } from "../../../lib/quest/index.ts";
import { count, noun, verb } from "../../../lib/ui/count.ts";
import { wakeSealedQuestParks } from "../ends-with-quest.ts";
import {
	appendJourneyEntry,
	logHarnessEntry,
	sealQuestDocuments,
	setLoadedStatus,
	setQuestPriorityByDir,
} from "../lifecycle.ts";
import { outsideWritesSaid, readOutsideWrites } from "../outside-writes.ts";
import { recordBreakage } from "../record-watch.ts";
import {
	sessionsOnRecord as readSessionsFromQuest,
	releaseTreesAtEnd,
} from "../sessions/trees/trees-at-end.ts";
import type { QuestState } from "../state.ts";
import { defaultWorkspaceRoot, workspaceDirOf } from "../workspace.ts";
import { sproutedLanesAtEnd } from "./lanes.ts";
import { subdirForDocumentId } from "./queries.ts";
import { scratchLeftElsewhere, scratchRemoved } from "./scratch-removal.ts";
import {
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";
import {
	heldByAnotherQuest,
	prunesSaid,
	releaserOf,
	sessionsWithin,
} from "./tree-ended.ts";
import { elseStoodIn, machineHere } from "./tree-stood-in.ts";

/**
 * Inspect the loaded quest's primary plan for unchecked work.
 * Returns the plan id and its checkbox tallies when items remain
 * open, so conclude can warn rather than silently sealing a quest
 * with work still on its plan. Returns undefined when there is no
 * primary plan, it is unreadable, is sporulated, has no checkboxes,
 * or is fully checked. An aborted plan's is said as what it is
 * (lib/internal/quest/documents/plan-at-close.ts).
 */
function primaryPlanDrift(
	state: QuestState,
): { planId: string; done: number; total: number } | undefined {
	return state.questDir ? primaryPlanDriftIn(state.questDir) : undefined;
}

/** A tree left standing as the hypha ended, and why. */
export interface Left {
	path: string;
	why: string;
}

/**
 * Why nothing takes the tree at `path` as the hypha ends, read now:
 * a session of the hypha stands within it, another live hypha lists
 * it here, or the machine says something else stands within it or
 * couldn't say. Nothing where none of that holds, or where all the
 * machine couldn't read is its processes, from a pid namespace of
 * its own as every worker's session is: its sessions were each read
 * and name nobody there, and only a tree with nothing uncommitted or
 * unpushed goes by this, so a process left in it loses nothing.
 */
async function whyKept(
	state: QuestState,
	path: string,
): Promise<string | undefined> {
	const { attached } = sessionsWithin(state, path, () =>
		readSessionsFromQuest(state),
	);
	if (attached.length > 0) {
		const n = attached.length;
		return `${noun(n, "a session", "sessions")} of the hypha ${verb(n, "stands", "stand")} within it: ${attached.map((one) => one.id).join(", ")}`;
	}
	const other = heldByAnotherQuest(state, path);
	if (other !== undefined) return `another live hypha, ${other}, lists it`;
	try {
		const asks =
			state.standsWithin ??
			((within: string, own?: string) =>
				elseStoodIn(within, machineHere(), own));
		const stood = await asks(path, state.questId ?? undefined);
		return stood?.unseen ? undefined : stood?.why;
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return `this machine couldn't say who else stands within it: ${oneLine(why)}`;
	}
}

/**
 * Asks the provider of a tree the hypha cut, which stands here under
 * another machine's record alone, to release it plainly: never told
 * its work has ended and never forced, since only its path says the
 * folder is the hypha's (tree-ended.ts). Answers why it stands, or
 * nothing once it is gone.
 */
async function releasedPlainly(
	tree: QuestTree,
	signal?: AbortSignal,
): Promise<string | undefined> {
	const provider = releaserOf(tree);
	if (!provider) return "no applicable provider";
	try {
		await provider.release({ path: tree.path, ...(signal ? { signal } : {}) });
		return undefined;
	} catch (error) {
		return oneLine(error instanceof Error ? error.message : String(error));
	}
}

/**
 * Gives back the trees a carry brought to the hypha on this machine
 * (carried-here.ts), and those it cut that stand here under another
 * machine's record, each only where nothing in it would be lost; the
 * rest are left as they were, each with why. `judged` are the trees
 * the pruning before this took or kept, which are asked after no
 * more. A tree left so holds no seal back and waits on nobody: it is
 * said in the answer and once in the Journey, for whoever reads either
 * and for the machine's sweep to find by its own rules.
 *
 * A tree given back that the hypha lists for this machine, as an
 * arrival lists one it adopted, has that record dropped with it; a
 * record that names another machine stays, for that machine alone to
 * drop. A carried tree's git runs where the commands of the session
 * at `place`, which ends the hypha, run: inside its fence where one
 * is laid.
 *
 * With `listOnly` each tree is judged the same and none is touched:
 * no folder goes, no record is dropped, no provider is asked and the
 * Journey is told nothing, so `back` holds the trees that would go.
 */
export async function carriedGivenBack(
	state: QuestState,
	judged: ReadonlySet<string>,
	signal?: AbortSignal,
	place?: SessionPlace,
	listOnly = false,
): Promise<{ back: string[]; left: Left[] }> {
	const back: string[] = [];
	const left: Left[] = [];
	const questDir = state.questDir;
	if (!questDir) return { back, left };
	const seen = new Set(judged);
	const settle = (path: string, why: string | undefined, said: string) => {
		seen.add(path);
		if (why !== undefined) return left.push({ path, why });
		if (!listOnly) appendJourneyEntry(state, said);
		return back.push(path);
	};
	// Asked for once, and only where a tree is to be read.
	let git: GiveBackGit | string | undefined;
	const read = async (path: string) => {
		git ??= await gitToGiveBack(place, signal, state.fenceOf);
		if (typeof git === "string") return git;
		return listOnly
			? wouldStand(path, git, undefined, true)
			: givenBack(path, git);
	};
	const sessions = readSessionsFromQuest(state).map((one) => one.id);
	const listing = listTreesOnQuest(questDir);
	const listed = listing.ok ? listing.trees : [];
	// A record written for another machine names a folder here only
	// where the two spell it alike, as cloud machines do.
	const folders = listed.flatMap((tree) => [tree.path, join(tree.path, "src")]);
	for (const { path, others } of carriedTo(sessions, folders)) {
		if (signal?.aborted) break;
		if (seen.has(path)) continue;
		const why = others ?? (await whyKept(state, path)) ?? (await read(path));
		settle(path, why, `Gave back the carried tree at ${path}.`);
		if (why !== undefined || listOnly) continue;
		// The hypha names a checkout in a `src` by the folder above it.
		removeTreeFromQuest(questDir, path);
		if (basename(path) === "src") removeTreeFromQuest(questDir, dirname(path));
	}
	for (const tree of listed) {
		if (signal?.aborted) break;
		if (seen.has(tree.path) || seen.has(join(tree.path, "src"))) continue;
		if (!standsHereUnrecorded(tree, listed)) continue;
		const why =
			(await whyKept(state, tree.path)) ??
			(listOnly ? undefined : await releasedPlainly(tree, signal));
		settle(
			tree.path,
			why,
			`Gave back the tree at ${tree.path}, which stood here under the record of ${tree.host}; that record stays, for ${tree.host} alone to drop.`,
		);
	}
	if (left.length > 0 && !listOnly) {
		appendJourneyEntry(state, `${leftSaid(left)} Each stays as it was.`);
	}
	return { back, left };
}

/**
 * What an answer says of the trees a carry brought: those given back,
 * those left, and the way a session asks after those again.
 */
function carriedSaid(
	carried: { back: readonly string[]; left: readonly Left[] },
	action: "conclude" | "retire",
): string {
	const { back, left } = carried;
	const gave =
		back.length > 0
			? ` Gave back ${count(back.length, "tree")} a carry brought: ${back.join(", ")}.`
			: "";
	if (left.length === 0) return gave;
	const verbed = action === "conclude" ? "autolyse" : "regress";
	return `${gave} ${leftSaid(left)} \`hypha ${verbed}\` of it again asks after each afresh.`;
}

/** What is said of the trees a carry brought that were left standing. */
function leftSaid(left: readonly Left[]): string {
	return `Left ${count(left.length, "tree")} a carry brought standing: ${left.map((one) => `${one.path}: ${one.why}`).join("; ")}.`;
}

/**
 * Reopen a concluded or retired quest, returning it to active. The
 * inverse of concluding the whole quest; the resuscitate pattern in
 * the quest convention. Document stages are left as they are, so a
 * reopened quest keeps whatever plans it had concluded; the author
 * moves the ones they want back to build deliberately.
 *
 * An `id` naming another quest reopens that one where it lies, as a
 * conclude or a retire by id seals one, and this session stays on its
 * own. Until 4 December the verb was handed no id, so it answered about
 * the loaded quest whatever was named, and reopening another meant
 * loading it, reopening and unloading.
 */
export function reopenQuest(
	state: QuestState,
	params: Pick<QuestToolParams, "id"> = {},
): QuestResult {
	const named = (params.id ?? "").trim();
	if (named.length > 0 && named !== state.questId) {
		return reopenNamed(state, named);
	}
	if (!state.questId || !state.questDir) {
		return refuse("Extend a hypha before regrowing it.");
	}
	if (state.questStatus !== "concluded" && state.questStatus !== "retired") {
		return refuse(
			`Hypha ${state.questId} is ${saidStatus(state.questStatus ?? "active")}, not autolysed or regressed; there is nothing to regrow.`,
		);
	}
	const result = setLoadedStatus(state, "active");
	if (!result.ok) return refuse(result.guidance);
	appendJourneyEntry(state, "Regrew the hypha.");
	return ok(`Regrew hypha ${state.questId}; now growing.`, {
		status: "active",
	});
}

/**
 * Reopen the quest `id` names, which isn't the one loaded here.
 *
 * Its status is judged where it is written, under the quest's lock, so
 * a seal or a reopen that lands between the look and the write is the
 * one answered about. The change is journalled as a seal by id is, so
 * the asking session's `undo` takes this reopen back rather than
 * whatever it did before. The answer names the priority the seal left,
 * since nobody on another quest is looking at this one.
 */
function reopenNamed(state: QuestState, id: string): QuestResult {
	if (subdirForDocumentId(id)) {
		return refuse(
			`${id} is a document, and a finished document is never regrown: forage or colonise beside it starts a fresh loop. regrow takes a hypha's id.`,
		);
	}
	const entry = discoverQuests(state.questsRoot).index.quests.get(id);
	if (!entry) {
		return refuse(
			`No hypha goes by ${id}, so nothing was regrown. regrow takes one hypha's id; \`locate\` resolves an alias to it.`,
		);
	}
	let found: string | undefined;
	const result = mutateQuestFrontMatter(
		entry.dir,
		(fm) => {
			found = fm.status ?? "active";
			return found === "concluded" || found === "retired"
				? { ...fm, status: "active" }
				: undefined;
		},
		{ op: "reopen", questsRoot: state.questsRoot },
	);
	if (!result.ok) return refuse(result.guidance);
	if (found !== "concluded" && found !== "retired") {
		return refuse(
			`Hypha ${id} is ${saidStatus(found ?? "active")}, not autolysed or regressed; there is nothing to regrow.`,
		);
	}
	appendJourneyByPath(entry.dir, "Regrew the hypha.");
	const left = `Its priority is still ${result.fm.priority ?? "active"} and its documents stay as the seal left them.`;
	const here = state.questId
		? `This session stays on ${state.questId}.`
		: "Nothing was loaded.";
	return ok(`Regrew hypha ${id}; now growing. ${left} ${here}`, {
		status: "active",
	});
}

/**
 * What a quest being sealed says of the changes its sessions proposed
 * that still stand open (lib/mesh/looks/own-open.ts), from this
 * machine's record of them: none where it left none.
 */
export function openChangesLeft(quest: string): string | undefined {
	return openLeftSaid(ownChangesBeside(stateDir("looks")), quest);
}

/** How long a host may take to read or to close one draft as a quest is retired. */
const DRAFT_PATIENCE_MS = 15_000;

/**
 * Who is asked of a retiring quest's drafts now: their hosts, and the
 * quests under `questsRoot` for which of them are live. A quest with
 * no record here counts as live, since nothing says it ended.
 */
function draftsAsked(questsRoot: string): DraftsAsked {
	const { quests } = discoverQuests(questsRoot).index;
	return {
		host: draftHost(DRAFT_PATIENCE_MS),
		live: (id) => {
			const status = quests.get(id)?.doc.frontMatter.status;
			return status === undefined || !isSealedStatus(status);
		},
		now: Date.now(),
	};
}

/**
 * Close the drafts a quest being retired proposed that are its alone
 * to end (lib/mesh/looks/own-drafts.ts), and say what became of each
 * change of its that may be open: closed, left open and why, or not
 * closed and why. None where it proposed none that may be open. It
 * never throws, so no host fails a retire.
 */
export async function ownDraftsEnded(
	quest: string,
	questsRoot: string,
): Promise<string | undefined> {
	return draftsEndedSaid(
		await endOwnDrafts(
			ownChangesBeside(stateDir("looks")),
			quest,
			draftsAsked(questsRoot),
		),
	);
}

/**
 * How many drafts a retire of `quest` would close, read on their
 * hosts and closing none: nothing where a change it proposed can't be
 * read, and then a retire closes none.
 */
export async function ownDraftsToClose(
	quest: string,
	questsRoot: string,
): Promise<number | undefined> {
	return draftsToClose(
		await ownDraftsRead(
			ownChangesBeside(stateDir("looks")),
			quest,
			draftsAsked(questsRoot),
		),
	);
}

/**
 * What a conclude or a retire of the loaded quest is refused with
 * before anything of it is touched, and the conclude's reading of its
 * record: a regress that gives no reason, or a conclude of a record
 * that is not whole. No refusal where neither holds, and no reading
 * of a quest closed that way already, which changes nothing. A seal
 * judges by this, and a dry run of one says it.
 */
export function sealRefused(
	state: QuestState,
	action: "conclude" | "retire",
	params: Pick<QuestToolParams, "reason">,
): { refusal?: string; audit?: ReturnType<typeof auditQuestRecord> } {
	if (action === "retire" && !params.reason?.trim()) {
		return {
			refusal: "Regress needs a `reason`: why is the hypha being abandoned?",
		};
	}
	if (action === "retire" || !state.questDir) return {};
	if (state.questStatus === "concluded") return {};
	// A concluded quest's record is what the backup keeps and what a
	// later reader trusts, so it must be whole before the quest seals:
	// nothing outside the record, no attachment over the limits, no link
	// into attachments/ that leads nowhere. A retired quest is abandoned
	// as it stands, so it is not held to this.
	const audit = auditQuestRecord(state.questDir);
	if (isRecordSound(audit)) return { audit };
	const workspace = workspaceDirOf(defaultWorkspaceRoot(), state.questId) ?? "";
	const lines = recordBreakage(audit, workspace).map((b) => `- ${b.line}`);
	return {
		refusal: `${state.questId}'s record is not whole yet, so it cannot autolyse. Put these right first:\n${lines.join("\n")}`,
		audit,
	};
}

/**
 * Conclude or retire the loaded quest, once it has been named. Its
 * Journey line and its answer say how many items of its plan were
 * `reworded`, not ticked, since a conclude of it was refused. `place`
 * is where the commands of the session that seals it start.
 */
export async function sealLoadedQuest(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
	signal?: AbortSignal,
	reworded = 0,
	place?: SessionPlace,
): Promise<QuestResult> {
	if (!state.questDir) {
		return refuse("Extend a hypha before ending anything.");
	}
	const { refusal, audit } = sealRefused(state, action, params);
	if (refusal !== undefined) return refuse(refusal);
	const target = action === "conclude" ? "concluded" : "retired";
	if (state.questStatus === target) {
		// A tree a carry brought that the seal left is asked after afresh.
		const again = await carriedGivenBack(state, new Set(), signal, place);
		return ok(
			`Hypha already ${saidStatus(target)}.${carriedSaid(again, action)}`,
			{ carriedBack: again.back, carriedLeft: again.left },
		);
	}
	// Prune before flipping status so a prune that cannot complete
	// leaves the quest in its prior state with the blocked trees
	// recorded, rather than sealing a still-active quest.
	const { pruned, blocked, said } = await releaseTreesAtEnd(
		state,
		signal ? { signal } : {},
	);
	const told = prunesSaid(said);
	const carried = await carriedGivenBack(
		state,
		new Set([...pruned, ...blocked.map((one) => one.path)]),
		signal,
		place,
	);
	// Stopped mid-prune is the person taking the seal back, so the quest
	// stays as it was. A tree already removed stays removed, and says so.
	if (signal?.aborted) {
		const went = [...pruned, ...carried.back];
		const gone =
			went.length > 0
				? ` ${count(went.length, "tree")} already pruned: ${went.join(", ")}.`
				: "";
		// Said either way, as the Journey already holds it: a tree's
		// work a provider moved is where it says, though the quest
		// stays as it was.
		return refuse(
			`Stopped while pruning trees, so ${state.questId} was not ${action === "conclude" ? "autolysed" : "regressed"}.${gone}${told ? ` ${told}` : ""}`,
		);
	}
	// Capture the pre-seal status and priority so the seal can be
	// journalled and reversed by undo, the same way the bulk path is.
	const priorStatus = state.questStatus ?? "active";
	const priorPriority = state.questPriority ?? "active";
	const questId = state.questId;
	const result = setLoadedStatus(state, target);
	if (!result.ok) {
		return refuse(`${result.guidance}${told ? ` ${told}` : ""}`);
	}
	// Only a seal this session wrote is its own: one that found the quest
	// sealed on disk already changed nothing, and another session sealed it.
	if (result.changed && questId) state.sealedHere = questId;
	// Cascade the seal so the quest leaves nothing live behind: drop
	// the priority to the least prominent bucket and seal every
	// still-active document to the same terminal stage. Drop the
	// priority rank-preserving, matching the bulk path: the seal must
	// not renumber the quest's rank, because undo restores only the
	// priority bucket, so a rank moved here would strand the quest at a
	// foreign, colliding rank in its restored bucket.
	if (state.questDir && priorPriority !== "someday") {
		setQuestPriorityByDir(state.questDir, "someday");
		state.questPriority = "someday";
	}
	const sealedDocs = sealQuestDocuments(state.questDir, target);
	// What it had waiting on the person goes with it, so Needs You never
	// shows a sealed quest's item. Undo doesn't bring them back: a quest
	// taken up again raises what still waits.
	if (questId) clearWaiting(waitingFolder(), questId);
	// Journal the seal so undo restores the status and the prior
	// priority bucket, not just the bulk path's version of the same.
	// A seal found on disk already is another session's, and the journal
	// is what says whose it is (ends-with-quest.ts), so only a status
	// this session wrote is journalled as its own.
	if (questId) {
		const changes: JournalChange[] = result.changed
			? [{ id: questId, field: "status", old: priorStatus, new: target }]
			: [];
		if (priorPriority !== "someday") {
			changes.push({
				id: questId,
				field: "priority",
				old: priorPriority,
				new: "someday",
			});
		}
		if (changes.length > 0) {
			recordStructuralOp(state.questsRoot, action, changes);
		}
	}
	// Reap any scratch dir recorded before workspaces existed; the
	// workspace itself goes at the end, once what it records is read.
	const reapedScratch = reapQuestScratchDir(state.questDir, state.scratchDir);
	state.scratchDir = null;
	// A close over a plan given up says so, why and what came in its
	// place, in its Journey line and in what the session is answered.
	const aborted =
		action === "conclude" && questId
			? abortedPlanSaid(
					state.questDir,
					questId,
					ownChangesBeside(stateDir("looks")),
				)
			: undefined;
	appendJourneyEntry(
		state,
		action === "conclude"
			? `Autolysed the hypha${reworded > 0 ? `, with ${count(reworded, "item")} of its plan reworded, not ticked` : ""}.${aborted ? ` ${aborted}` : ""}`
			: `Regressed the hypha: ${params.reason?.trim()}.`,
	);
	for (const path of pruned) {
		logHarnessEntry(state, `Pruned tree at ${path}.`);
	}
	if (reapedScratch) {
		logHarnessEntry(state, "Reaped the managed scratch directory.");
	}
	// What the gates let through outside every tree, said once at the
	// end, so the record shows everything the quest touched.
	const outside = outsideWritesSaid(
		readOutsideWrites(defaultWorkspaceRoot(), state.questId),
	);
	if (outside) appendJourneyEntry(state, outside);
	const named = state.questTitle
		? `${state.questId} (${state.questTitle})`
		: state.questId;
	let message =
		action === "conclude"
			? `Autolysed hypha ${named}.`
			: `Regressed hypha ${named}.`;
	if (sealedDocs > 0) {
		appendJourneyEntry(
			state,
			`Sealed ${count(sealedDocs, "document")} with the hypha.`,
		);
		message += ` Sealed ${count(sealedDocs, "document")}.`;
	}
	if (reworded > 0) {
		message += ` ${count(reworded, "item")} of its plan ${verb(reworded, "was", "were")} reworded, not ticked, since its autolyse was refused.`;
	}
	if (pruned.length > 0) message += ` Pruned ${count(pruned.length, "tree")}.`;
	message += carriedSaid(carried, action);
	// Where a provider kept a tree's uncommitted work is for the person
	// to read here; the Journey holds it since it was said.
	if (told) message += ` ${told}`;
	if (audit && audit.uncited.length > 0) {
		message += ` No document cites ${audit.uncited.join(", ")}, so the backup leaves ${audit.uncited.length === 1 ? "it" : "them"} out.`;
	}
	// Warn about live children, matching the bulk path: sealing a loaded
	// parent leaves its live subquests orphaned but live, so surface them
	// rather than cascading or silently stranding them.
	if (questId) {
		const { index } = discoverQuests(state.questsRoot);
		const liveChildren: string[] = [];
		for (const childId of index.children.get(questId) ?? []) {
			const child = index.quests.get(childId);
			if (child && !isSealedStatus(child.doc.frontMatter.status)) {
				liveChildren.push(childId);
			}
		}
		if (liveChildren.length > 0) {
			message += ` Warning: ${count(liveChildren.length, "live hypha it leads", "live hyphae it lead")} ${verb(liveChildren.length, "remains", "remain")} under an ended leading hypha: ${liveChildren.join(", ")}.`;
		}
	}
	const drift = action === "conclude" ? primaryPlanDrift(state) : undefined;
	if (aborted) {
		message += ` ${aborted} Say that in the reply that tells the person of this close.`;
	} else if (drift) {
		const open = drift.total - drift.done;
		message += ` Warning: primary plan ${drift.planId} still has ${count(open, "unchecked item")} (${drift.done}/${drift.total} done); autolysed anyway.`;
	}
	if (blocked.length > 0) {
		const detectedAt = new Date().toISOString();
		for (const b of blocked) {
			setPendingPrune(state.questDir, {
				path: b.path,
				reason: b.reason,
				detectedAt,
			});
		}
		message += ` ${count(blocked.length, "tree")} ${verb(blocked.length, "needs", "need")} manual resolution: ${blocked.map((b) => `${b.path}: ${b.reason}`).join("; ")}. Run \`tree-release\` with its cwd once that is settled.`;
	}
	if (outside) message += ` ${outside}`;
	// The changes it proposed that still stand open go with nobody once
	// it is sealed, so they are said here, where the one sealing reads
	// them, and kept in its Journey for whoever takes them up. A retire
	// closes the drafts among them first, since nothing takes an
	// abandoned quest's draft up, and says each one it closed.
	const open = !questId
		? undefined
		: action === "retire"
			? await ownDraftsEnded(questId, state.questsRoot)
			: openChangesLeft(questId);
	if (open) {
		appendJourneyEntry(state, open);
		message += ` ${open}`;
	}
	const removed = await scratchRemoved(
		state.questId,
		signal,
		undefined,
		undefined,
		state.inUse,
	);
	if (removed) {
		logHarnessEntry(state, removed);
		message += ` ${removed}`;
	}
	const elsewhere = state.questId
		? scratchLeftElsewhere(state.questId, readSessionsFromQuest(state))
		: undefined;
	if (elsewhere) {
		logHarnessEntry(state, elsewhere);
		message += ` ${elsewhere}`;
	}
	const woke = questId ? wakeSealedQuestParks(questId) : undefined;
	if (woke) {
		logHarnessEntry(state, woke);
		message += ` ${woke}`;
	}
	// The lanes this session sprouted make quests of their own, so the
	// session ending with its quest ends none of them: each whose work is
	// over is ended here, by its starter, and the rest are named.
	const lanes = await sproutedLanesAtEnd(state.questsRoot, {
		...(signal ? { signal } : {}),
	});
	if (lanes) {
		logHarnessEntry(state, lanes);
		message += ` ${lanes}`;
	}
	return ok(message, {
		scope: "quest",
		action,
		prunedTrees: pruned,
		blockedTrees: blocked,
		prunesSaid: said,
		carriedBack: carried.back,
		carriedLeft: carried.left,
		...(drift ? { planDrift: drift } : {}),
	});
}
