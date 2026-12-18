/**
 * Quest tool dispatcher.
 *
 * Each verb family lives under `./verbs/`: lifecycle
 * (create/load/show/...), stage (think/draft/build/...),
 * reorder (top/bottom/promote/...), alias (alias-add/
 * remove), session (attach/detach/rename), spawn (terminal
 * spawn-*), tree-ops (tree-add/tree-list/...) and queries
 * (find/who/links/tree/expand). This file imports each
 * family and wires its handlers into the action-name
 * switch.
 *
 * Keep it slim: no business logic here. The dispatcher's
 * one job is to route an action name to the right verb
 * module.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { keptPriority } from "../../lib/core/quest/said.ts";
import { keptRowOf } from "../../lib/guardian/kept-rows.ts";
import { leftOnItsRow } from "../../lib/guardian/wanted.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import {
	type AsyncMutex,
	createMutex,
} from "../../lib/internal/process/async-mutex.ts";
import {
	discoverQuests,
	questsWalked,
	readyQuests,
	signingGaveUp,
} from "../../lib/internal/quest/discovery/discovery.ts";
import { questKeepsHome } from "../../lib/internal/quest/documents/kept-home.ts";
import {
	linesAnswer,
	pageWithLines,
} from "../../lib/internal/quest/documents/person-lines-said.ts";
import {
	untickedAtSeal,
	untickedPut,
} from "../../lib/internal/quest/documents/unticked-at-seal.ts";
import { sayConcluded } from "../../lib/internal/quest/fields/concluded.ts";
import { setJournalSession } from "../../lib/internal/quest/fields/structural-journal.ts";
import {
	ramiAtRegress,
	withGivenUpTold,
} from "../../lib/internal/quest/sessions/ramus-given-up.ts";
import { saySessionQuest } from "../../lib/internal/quest/sessions/session-quest.ts";
import { withAddedHeld } from "../../lib/internal/quest/workspace/added-tree.ts";
import { sayLanded, sayUnlanded } from "../../lib/internal/session/landings.ts";
import { askSigning } from "../../lib/internal/session/signing.ts";
import {
	forgetLeftAtSeal,
	keepAskedAtSeal,
	keepAwaitedAtSeal,
	keepLeftAtSeal,
	sealActKey,
} from "../../lib/mesh/looks/awaited.ts";
import type { QuestPriority } from "../../lib/quest/index.ts";
import { isQuestAction, suggestAction } from "./actions.ts";
import { refuseIgnoredDryRun, refuseUndoElsewhere } from "./dry-run.ts";
import { appendJourneyEntry, logOf } from "./lifecycle.ts";
import { ownTreeOf } from "./own-tree.ts";
import { saidOfTheirLine, takenInLog } from "./sessions/answered-in-log.ts";
import { sealedNow, withFarParksAsked } from "./sessions/far-parks-asked.ts";
import { heldAtSweep } from "./sessions/held-by-id.ts";
import { lookAtHyphaState } from "./sessions/hypha-state.ts";
import { extend } from "./sessions/one-at-the-tip.ts";
import { lettingGo } from "./sessions/put-down.ts";
import type { QuestState } from "./state.ts";
import { tie, untie } from "./ties/tie.ts";
import { addressOf } from "./verbs/address.ts";
import { aliasAdd, aliasRemove } from "./verbs/alias.ts";
import { budget } from "./verbs/budget.ts";
import { budgetSweep } from "./verbs/budget-sweep.ts";
import { concludeOrRetire, ownCloseRead } from "./verbs/conclude.ts";
import { config } from "./verbs/config.ts";
import {
	checkedItem,
	journal,
	read,
	retitle,
	section,
	tick,
} from "./verbs/document.ts";
import { showBeneath } from "./verbs/far/beneath.ts";
import { orOfNode } from "./verbs/far/of-node.ts";
import {
	create,
	focus,
	list,
	show,
	unfocus,
	unload,
} from "./verbs/lifecycle.ts";
import { mission } from "./verbs/mission.ts";
import { necromass } from "./verbs/necromass.ts";
import { needAdd, needRemove } from "./verbs/needs.ts";
import { orchestrate, unorchestrate } from "./verbs/orchestrate.ts";
import {
	ancestors,
	expand,
	find,
	linksAction,
	locate,
	recent,
	restore,
	sessions,
	subdirForDocumentId,
	tree,
	who,
} from "./verbs/queries.ts";
import { queueOrder } from "./verbs/queue.ts";
import { priorityJump, priorityShift, reorder } from "./verbs/reorder.ts";
import { reopenQuest } from "./verbs/seal.ts";
import {
	changesAskedAtSeal,
	draftsAtRetire,
	rewordedAtSeal,
	saidWithSeal,
	sealHeld,
	startAtSeal,
	undeliveredAtSeal,
} from "./verbs/seal-asked.ts";
import { spawn } from "./verbs/session.ts";
import {
	sessionAttach,
	sessionAudit,
	sessionDetach,
	sessionRename,
} from "./verbs/session-membership.ts";
import {
	currentSessionId,
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./verbs/shared.ts";
import { sharedOnceMade } from "./verbs/shared-where-made.ts";
import { stageTransition } from "./verbs/stage.ts";
import { reclassify, reparent, undo } from "./verbs/structural.ts";
import {
	treeAdd,
	treeAdopt,
	treeExpand,
	treeList,
	treeRelease,
	withRepoRules,
} from "./verbs/tree-ops.ts";

export type { QuestResult, QuestToolParams };

// Pi runs the tool calls of one assistant message concurrently, and a
// verb reads the quest, awaits something, then writes it back. Two
// prunes of one tree both found it listed and both removed it, and the
// loser recorded a blocked prune against a tree already gone. So every
// verb takes its turn. Marking the tool sequential would do the same
// for quest calls and serialize every other tool in the batch too.
const turns = createMutex();

// Each conversation's calls in the order it issued them: a call readies
// what it reads and takes its turn behind its own earlier calls, so a
// `journal` after a `create` in one message writes into the new quest,
// while a wait on the tree holds no other conversation's calls.
const issued = new WeakMap<QuestState, AsyncMutex>();

/** The order `state`'s conversation issued its calls in. */
function issueOrder(state: QuestState): AsyncMutex {
	const known = issued.get(state);
	if (known) return known;
	const made = createMutex();
	issued.set(state, made);
	return made;
}

/**
 * Dispatch the action to its handler, one call at a time. A call
 * stopped while it waits for the tree or its turn rejects with an
 * `AbortError` and never runs.
 */
export async function handle(
	state: QuestState,
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<QuestResult> {
	// Readied before the shared turn, so one conversation's wait on the
	// tree holds no other's quest calls: a signing that ends is the tree
	// as it stands, and this process's own writes after it are read with
	// it. Readied after this conversation's earlier calls have run, so it
	// reads what they wrote and names the quest they left loaded.
	return issueOrder(state).runExclusive(
		async () => {
			const unready = await ready(state, params, signal);
			if (unready) return refuse(unready);
			const here = await turns.runExclusive(
				async () => {
					const actedOn = targetsOf(state, params);
					// Read before it ends: a sealed quest is put down. Only an
					// ending says anything past this session, so only one reads it.
					const kept = ends(params) && keepsHome(state, actedOn);
					const sealed = ends(params) ? sealedNow(state, actedOn) : undefined;
					const was = state.questId;
					const result = await dispatch(state, pi, ctx, params, signal);
					// Said before anything else of this call, so whoever tells of
					// it reads the quest the session is on now.
					if (state.questId !== was && pi.events) {
						saySessionQuest(pi.events, state.questId);
					}
					tellConcluded(pi, params, actedOn, result, kept);
					tellLanded(pi, params, result);
					// Not waited on: what the hyphae's state comes to is the
					// machine's count, and no part of this call's answer.
					if (LOOKS_AT_HYPHAE.has(params.action)) {
						void lookAtHyphaState(
							state.questsRoot,
							currentSessionId(ctx, undefined),
						);
					}
					if (!sealed) return result;
					return withFarParksAsked(state, pi, params, actedOn, sealed, result);
				},
				{ signal },
			);
			// After the shared turn: a node may take a minute and three
			// quarters to answer, which must hold no other's quest calls.
			const far = await orOfNode(state, params, here, signal);
			// A quest a create made on a cloud room is shared from it, said
			// after what the create said (verbs/shared-where-made.ts).
			return sharedOnceMade(state.questsRoot, params.action, far, {
				...(signal ? { signal } : {}),
			});
		},
		{ signal },
	);
}

/**
 * The actions that load a hypha or list them, after which the tool
 * looks, an hour apart at the least, for hyphae left open with nobody
 * alive (sessions/hypha-state.ts).
 */
const LOOKS_AT_HYPHAE: ReadonlySet<string> = new Set([
	"load",
	"list",
	"tree",
	"sessions",
	"recent",
]);

/**
 * On a host, what an action reads decides what it writes, so it reads
 * the quests it names as they stand, not as a walk a few seconds old
 * found them, and waits on the whole tree signed afresh when what it
 * writes rests on others too. An action that writes nothing answers
 * the last walk when the disk gives no answer in time; one that writes
 * is refused, and this says why.
 */
async function ready(
	state: QuestState,
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<string | undefined> {
	// An action no verb takes is answered with what it might have meant.
	if (!isQuestAction(params.action)) return undefined;
	const named = [
		...targetsOf(state, params),
		state.questId,
		...idsNamed(params.parent),
		...idsNamed(params.target),
	];
	try {
		await readyQuests(state.questsRoot, named, readsAcross(params), signal);
	} catch (error) {
		if (!signingGaveUp(error)) throw error;
		// Never signed whole on the thread, which would hold every
		// conversation on the disk that just gave no answer.
		if (!questsWalked(state.questsRoot)) return `Nothing read: ${NEVER_READ}`;
		if (writesNothing(params)) return undefined;
		return `Nothing changed: ${QUESTS_UNREAD} Try again in a moment; a listing still answers from the last read.`;
	}
	return undefined;
}

/** Why an action that writes can't go ahead while the disk is slow. */
const QUESTS_UNREAD =
	"the hypha folders didn't answer a read in time, and what this writes rests on them.";

/** Why nothing can answer while the disk has never given a walk. */
const NEVER_READ =
	"the hypha folders haven't answered a first read yet. Try again in a moment.";

/** Whether a call writes nothing: a listing, or a dry run of any action. */
function writesNothing(params: QuestToolParams): boolean {
	return params.dryRun === true || WRITES_NOTHING.has(params.action);
}

/**
 * Whether an action decides what it writes from quests it doesn't name:
 * each action not {@link NAMED_ONLY}, and a `load` naming no quest,
 * which finds one by whose trees hold its folder.
 */
function readsAcross(params: QuestToolParams): boolean {
	if (params.action === "load") return idsNamed(params.id).length === 0;
	return !NAMED_ONLY.has(params.action);
}

/** The actions that write nothing, so a walk the disk can't renew answers them. */
const WRITES_NOTHING: ReadonlySet<string> = new Set([
	"expand",
	"show",
	"status",
	"tree-list",
	"list",
	"tree",
	"find",
	"who",
	"links",
	"locate",
	"ancestors",
	"sessions",
	"recent",
	"necromass",
]);

/**
 * The actions that write only the quests and documents they name, or
 * write nothing: each other reads quests it doesn't name to decide what
 * it writes, as a rank among siblings, a parent's cycle check, a
 * quest's children before it is sealed, an alias another quest carries
 * or a checkout another quest adopted. A listing writes nothing, so it
 * answers the last walk, at most a minute old, with the quests it names
 * read again.
 */
const NAMED_ONLY: ReadonlySet<string> = new Set([
	"load",
	"unload",
	"show",
	"status",
	"config",
	"focus",
	"unfocus",
	"journal",
	"tick",
	"untick",
	"section",
	"retitle",
	"need-add",
	"need-remove",
	"budget",
	"mission",
	"lines",
	"think",
	"draft",
	"build",
	"alias-remove",
	"tree-add",
	"tree-list",
	"expand",
	"session-attach",
	"session-detach",
	"session-rename",
	"spawn",
	"spawn-tab",
	"spawn-pane",
	"spawn-window",
	"list",
	"tree",
	"find",
	"who",
	"links",
	"locate",
	"ancestors",
	"sessions",
	"recent",
	"necromass",
]);

/**
 * Read the lines the person typed that the quest `id` names, else the
 * loaded one, holds whole, or set what stands against one
 * (lib/internal/quest/documents/person-lines-said.ts).
 */
function lines(state: QuestState, params: QuestToolParams): QuestResult {
	const target = addressOf(state, params.id, { focused: false });
	if ("refusal" in target) return refuse(target.refusal);
	if (target.documentId) {
		return refuse(
			`${target.documentId} is a document; a hypha holds the person's lines. Name its hypha, ${target.questId}, instead.`,
		);
	}
	const answer = linesAnswer(target.questId, target.questDir, params, {
		machine: thisMachine(),
	});
	return "refused" in answer
		? refuse(answer.refused)
		: ok(answer.said, { count: answer.count });
}

/** A quest's page, as `show` answered it, with its count of the person's lines under it. */
function withLinesUnder(
	state: QuestState,
	id: string | undefined,
	shown: QuestResult,
): QuestResult {
	if (!shown.ok) return shown;
	const target = addressOf(state, id, { focused: false });
	if ("refusal" in target) return shown;
	return { ...shown, message: pageWithLines(shown.message, target.questDir) };
}

/** What a call acts on: the ids it names, else the focused document or quest. */
function targetsOf(state: QuestState, params: QuestToolParams): string[] {
	const named = idsNamed(params.id);
	if (named.length > 0) return named;
	const here = state.documentId ?? state.questId;
	return here ? [here] : [];
}

/**
 * Say on the bus that something was concluded or retired, so the mesh
 * can tell the session's orchestrator (lib/internal/quest/fields/concluded.ts).
 * A refusal or a dry run ended nothing, and says nothing.
 */
function tellConcluded(
	pi: ExtensionAPI,
	params: QuestToolParams,
	ids: readonly string[],
	result: QuestResult,
	kept: boolean,
): void {
	if (!ends(params)) return;
	if (!result.ok || params.dryRun === true || !pi.events) return;
	const how = params.action === "conclude" ? "concluded" : "retired";
	sayConcluded(pi.events, {
		how,
		ids,
		// The answer names titles, and this goes to whoever is above the
		// quest, on any machine: a quest kept home says its ids alone.
		said: kept
			? `${how === "concluded" ? "Autolysed" : "Regressed"} ${ids.join(", ")}.`
			: result.message,
	});
}

/** Whether a call concludes or retires something. */
function ends(params: QuestToolParams): boolean {
	return params.action === "conclude" || params.action === "retire";
}

/**
 * Whether the loaded quest, or any quest among `ids`, keeps its
 * documents home (kept-home.ts), so what is said of its ending past
 * this session names ids alone.
 */
function keepsHome(state: QuestState, ids: readonly string[]): boolean {
	if (state.questDir && questKeepsHome(state.questDir)) return true;
	const { index } = discoverQuests(state.questsRoot);
	return ids.some((id) => {
		const dir = index.quests.get(id)?.dir;
		return dir !== undefined && questKeepsHome(dir);
	});
}

/**
 * Say on the bus that a document's item was ticked, so the mesh keeps
 * it in the session's presence as a landing, where an orchestrator reads
 * it (lib/internal/session/landings.ts), and that an untick takes one
 * back, since the item it named is no longer done.
 */
function tellLanded(
	pi: ExtensionAPI,
	params: QuestToolParams,
	result: QuestResult,
): void {
	if (params.action !== "tick" && params.action !== "untick") return;
	const item = checkedItem(result);
	if (!item || !pi.events) return;
	if (item.ticked) sayLanded(pi.events, item);
	else sayUnlanded(pi.events, item.ref);
}

function idsNamed(id: string | undefined): string[] {
	return (id ?? "")
		.split(",")
		.map((one) => one.trim())
		.filter((one) => one.length > 0);
}

/**
 * A hypha fed or starved: one step where the call names no growth,
 * and straight to the growth it names, in the mycelium's word or the
 * record's. A growth it can't read falls to the step, which refuses it.
 */
function fedOrStarved(
	state: QuestState,
	direction: "up" | "down",
	params: QuestToolParams,
): QuestResult {
	const to = keptPriority(params.priority);
	return to
		? priorityJump(state, to, params)
		: priorityShift(state, direction, params);
}

async function dispatch(
	state: QuestState,
	pi: ExtensionAPI,
	ctx: ExtensionContext,
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<QuestResult> {
	// Whatever this call journals is this session's, for its own undo.
	setJournalSession(currentSessionId(ctx, undefined));
	const ignored = refuseIgnoredDryRun(params, state.questsRoot);
	if (ignored) return ignored;
	const elsewhere = refuseUndoElsewhere(params, state.questsRoot);
	if (elsewhere) return elsewhere;
	switch (params.action) {
		case "create":
			return create(state, pi, ctx, params, signal);
		case "load":
			return lettingGo(state, ctx, () => extend(state, pi, ctx, params));
		case "unload":
			return lettingGo(state, ctx, () => unload(state, ctx));
		case "show":
		case "status":
			// What is named beneath a hypha held here is read from its files.
			// A document, a section or an item is read; a quest is projected.
			return (
				showBeneath(state, params) ??
				(params.title?.trim() ||
				params.query?.trim() ||
				(params.id && subdirForDocumentId(params.id))
					? read(state, params)
					: show(state, params).then((shown) =>
							withLinesUnder(state, params.id, shown),
						))
			);
		case "config":
			return config(state, params);
		case "list":
			return list(state, params);
		case "focus":
			return focus(state, params);
		case "unfocus":
			return unfocus(state);
		case "journal":
			return journal(state, params);
		case "tick":
			return tick(state, params, true);
		case "untick":
			return tick(state, params, false);
		case "section":
			return section(state, params);
		case "retitle":
			return retitle(state, params);
		case "queue-first":
			return queueOrder(state, params, true);
		case "queue-normal":
			return queueOrder(state, params, false);
		case "need-add":
			return needAdd(state, params);
		case "tie":
			return tie(state, params);
		case "untie":
			return untie(state, params);
		case "need-remove":
			return needRemove(state, params);
		case "budget":
			return budget(state, params);
		case "budget-sweep":
			return budgetSweep(state, ctx, params, signal);
		case "mission":
			return mission(state, params, {
				session: currentSessionId(ctx, undefined),
				log: logOf(ctx),
			});
		case "lines":
			return lines(state, params);
		case "orchestrate":
			return orchestrate();
		case "unorchestrate":
			return unorchestrate(state, params);
		case "think":
		case "draft":
		case "build":
			return stageTransition(state, params.action, params);
		case "conclude":
		case "retire": {
			const { action } = params;
			// A dry run of this session's own hypha's close reads it, whole.
			const read = await ownCloseRead(state, pi, ctx, action, params, signal);
			if (read) return read;
			const taken = takenInLog(state, ctx, action, params);
			if (typeof taken === "object") return taken;
			const said = (result: QuestResult) =>
				saidOfTheirLine(result, ctx, action, params, taken);
			// What the loaded hypha would leave unticked, read before the seal
			// and put to the cell that asked for it once the seal has gone on.
			const unticked = untickedAtSeal(state, params);
			// The rami a regress gives up, said to each leading hypha after it.
			const givenUp = ramiAtRegress(state, params);
			// Asked before anything is counted, and first, since a change its
			// host says has merged is then held against their machines: only
			// a change read open now, or one whose host won't say, is open.
			const askedAt = await changesAskedAtSeal(
				state,
				pi,
				params.action,
				params,
				signal,
			);
			// A merge is not a delivery, so what the quest merged that no
			// machine of theirs runs is open.
			const undelivered = await undeliveredAtSeal(
				state,
				pi,
				params.action,
				params,
				signal,
			);
			// A record that names nobody, or a cell only by the cell its work
			// split from, says nothing of who asked the start: its node is asked.
			const start = await startAtSeal(state, params);
			// What a retire would close is said on the row that holds it for
			// their word, so it is counted before the row is raised.
			const closing = await draftsAtRetire(state, params.action, params);
			// Their "Keep It Open" is kept before the seal may ask them anew.
			const row = sealActKey("conclude", state.questId ?? "");
			const before = leftOnItsRow(ctx, row) ? "left" : keptRowOf(row);
			keepLeftAtSeal(state, before);
			const held = sealHeld(
				state,
				ctx,
				params.action,
				params,
				undelivered,
				askedAt,
				start,
				closing,
			);
			// A conclude held by the merge alone is kept, so delivery gives it.
			keepAwaitedAtSeal(state, params.action, held, undelivered);
			// Whether a row stands for their word is read, not taken from the call.
			keepAskedAtSeal(state, before, keptRowOf(row));
			if (held) return said(held);
			const session = currentSessionId(ctx, undefined);
			const sealed = await concludeOrRetire(
				state,
				params.action,
				params,
				signal,
				rewordedAtSeal(state, ctx, params.action, params),
				// Where this session's commands start, so a carried tree's git
				// runs where they do.
				session ? { session, cwd: ctx.cwd } : undefined,
				// Read only where the call comes to a sweep, of each quest it
				// names that this session doesn't have loaded.
				() => heldAtSweep(state, pi, ctx, action, params, signal),
			);
			// Sealed by its session: what they were asked before holds nothing after.
			forgetLeftAtSeal(state, sealed.ok && params.dryRun !== true);
			const closed = saidWithSeal(sealed, undelivered);
			const whole = await withGivenUpTold(closed, givenUp, pi.events);
			if (!sealed.ok || !whole.ok || unticked === undefined) {
				return said(whole);
			}
			const put = await untickedPut(unticked, {
				...(state.questTitle ? { title: state.questTitle } : {}),
				...(pi.events ? { bus: pi.events } : {}),
				journal: (line) => appendJourneyEntry(state, line),
			});
			return said(
				put === "" ? whole : { ...whole, message: `${whole.message} ${put}` },
			);
		}
		case "reopen":
			return reopenQuest(state, params);
		case "top":
		case "bottom":
		case "bump":
		case "sink":
		case "renumber":
		case "before":
		case "after":
			return reorder(state, params);
		case "reparent":
			return reparent(state, params);
		case "undo":
			return undo(state);
		case "alias-add":
			return aliasAdd(state, params);
		case "alias-remove":
			return aliasRemove(state, params);
		case "promote":
			return fedOrStarved(state, "up", params);
		case "demote":
			return fedOrStarved(state, "down", params);
		case "drive":
			return priorityJump(state, "driving" as QuestPriority, params);
		case "park":
			return priorityJump(state, "bench" as QuestPriority, params);
		case "defer":
			return priorityJump(state, "someday" as QuestPriority, params);
		case "reclassify":
			return reclassify(state, params);
		case "tree":
			return tree(state, params);
		case "tree-add": {
			const cwd = params.cwd ?? ctx.cwd;
			const session = currentSessionId(ctx, undefined);
			const added = await treeAdd(state, { ...params, cwd }, signal, session);
			// Written down as this session's adding, so the hypha's last
			// session to leave this machine takes the tree.
			return withRepoRules(withAddedHeld(added, session), ctx);
		}
		case "tree-adopt": {
			const cwd = params.cwd ?? ctx.cwd;
			const asks = state.questDir !== undefined && params.force !== true;
			const own = asks && (await ownTreeOf(pi, ctx)(cwd));
			return withRepoRules(treeAdopt(state, { ...params, cwd }, own), ctx);
		}
		case "tree-list":
			return treeList(state);
		case "tree-release":
			return treeRelease(state, params, signal, ctx.cwd);
		case "tree-expand":
			return treeExpand(state, params, ownTreeOf(pi, ctx));
		case "expand":
			return expand(state, params);
		case "session-attach":
			return sessionAttach(state, ctx, params);
		case "session-detach":
			return lettingGo(state, ctx, () => sessionDetach(state, ctx, params));
		case "session-rename":
			return sessionRename(state, ctx, params);
		case "session-audit":
			return sessionAudit(state, params);
		case "spawn":
		case "spawn-tab":
		case "spawn-pane":
		case "spawn-window":
			return spawn(state, ctx, params, (session) =>
				askSigning(pi.events, session),
			);
		case "find":
			return find(state, params);
		case "who":
			return who(state, params);
		case "links":
			return linksAction(state, params);
		case "locate":
			return locate(state, params);
		case "ancestors":
			return ancestors(state, params);
		case "necromass":
			return necromass(state, params);
		case "sessions":
			return sessions(state, params);
		case "recent":
			return recent(state);
		case "reopen-sessions":
			if (params.machine !== undefined || params.needs !== undefined) {
				return refuse(
					"reopen-sessions reopens sessions on this machine, where pi saved their history, so it can't take a machine or needs. To start a hypha's session on another machine, use inoculate with machine or needs.",
				);
			}
			if (params.host !== undefined) {
				return refuse(
					"reopen-sessions reopens sessions in terminals, so it can't take host. To bring a hypha's session back in the shared host, use inoculate with host.",
				);
			}
			// Listing is the default and acting needs force: reopening a
			// dozen tabs is too large a side effect to fire from a verb
			// the user may have run to look. Naming sessions with id picks
			// them out of either list, recently closed ones included.
			return restore(state, {
				act: params.force === true,
				...(params.id !== undefined ? { ids: params.id } : {}),
				...(params.layout !== undefined ? { layout: params.layout } : {}),
				...(params.terminal !== undefined ? { terminal: params.terminal } : {}),
				...(params.nesting !== undefined ? { nesting: params.nesting } : {}),
				...(params.dryRun === true ? { dryRun: true } : {}),
			});
		default: {
			const suggestion = suggestAction(params.action ?? "");
			const hint = suggestion
				? ` Did you mean "${suggestion}"?`
				: " See the schema for the full list of actions.";
			return refuse(`Unknown action "${params.action}".${hint}`);
		}
	}
}
