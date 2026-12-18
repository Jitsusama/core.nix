/**
 * Which conclude or retire a call means: the loaded quest sealed in
 * full, a document finished by id here or in another quest, the
 * focused document through the stage machine, or a sweep of quests;
 * and, for a dry run that names the loaded quest alone, that close
 * read and said with nothing changed.
 */

import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { documentsAtSeal } from "../../../lib/core/quest/documents.ts";
import { saidId } from "../../../lib/core/quest/said.ts";
import type { SessionPlace } from "../../../lib/core/quest/state.ts";
import { unmarked } from "../../../lib/core/quest/verbs/shared.ts";
import { appendJourneyByPath } from "../../../lib/internal/quest/documents/append-journey.ts";
import { parseDocumentFrontMatter } from "../../../lib/internal/quest/documents/frontmatter.ts";
import { mutateQuestFrontMatter } from "../../../lib/internal/quest/fields/mutate.ts";
import { gitToGiveBack } from "../../../lib/internal/quest/workspace/carried-git.ts";
import {
	type GiveBackGit,
	workHeld,
} from "../../../lib/internal/quest/workspace/carried-here.ts";
import {
	closedAlreadySaid,
	closePreviewSaid,
	type TreeAtClose,
} from "../../../lib/internal/quest/workspace/close-previewed.ts";
import { isReapableScratch } from "../../../lib/internal/quest/workspace/scratch.ts";
import { treesHere } from "../../../lib/internal/quest/workspace/tree-place.ts";
import { listTreesOnQuest } from "../../../lib/internal/quest/workspace/trees.ts";
import { count } from "../../../lib/ui/count.ts";
import { displayPath } from "../../../lib/ui/path.ts";
import { refuseSealingDryRun } from "../dry-run.ts";
import { focusDocument, writeDocumentStage } from "../lifecycle.ts";
import { transition } from "../machine.ts";
import type { HeldForWord } from "../sessions/held-by-id.ts";
import {
	releaseTreesAtEnd,
	sessionsOnRecord,
} from "../sessions/trees/trees-at-end.ts";
import type { QuestState } from "../state.ts";
import { type Address, addressOf } from "./address.ts";
import { subdirForDocumentId } from "./queries.ts";
import { scratchAtSeal, scratchLeftElsewhere } from "./scratch-removal.ts";
import {
	carriedGivenBack,
	openChangesLeft,
	sealLoadedQuest,
	sealRefused,
} from "./seal.ts";
import {
	changesAskedAtSeal,
	draftsAtRetire,
	sealHeld,
	startAtSeal,
	undeliveredAtSeal,
} from "./seal-asked.ts";
import {
	currentSessionId,
	ok,
	type QuestResult,
	type QuestToolParams,
	refuse,
} from "./shared.ts";
import { stageTransition } from "./stage.ts";
import { sweepQuests } from "./sweep.ts";

/**
 * Conclude or retire a specific document by id: focus it so the
 * stage machine and widget stay in sync, then drive the document
 * transition. This shares the focused-document semantics, so like
 * any document conclusion it is not reversible through `undo`
 * (only the quest sweep journals a structural op).
 *
 * The id comes from the agent, so the resolved path is contained to
 * the quest's subdirectory: a crafted id carrying path separators
 * or `..` resolves outside it and is refused, never reaching the
 * filesystem. Any prior focus is restored afterward so concluding a
 * sibling document does not silently move the user's focus.
 *
 * A document of another quest, or one named from a session with no
 * quest loaded, is finished where it lies (see `concludeElsewhere`).
 */
function concludeDocumentById(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
	id: string,
	subdir: string,
): QuestResult {
	const probeDir = resolve(state.questDir ?? state.questsRoot, subdir);
	if (dirname(resolve(probeDir, `${id}.md`)) !== probeDir) {
		return refuse(
			`Document id ${id} is not a plain id; it must not contain path separators.`,
		);
	}
	const target = addressOf(state, id, { focused: false });
	if ("refusal" in target || target.documentId === undefined) {
		return refuse(
			`Document ${id} not found in any hypha. Check the id, or pass a hypha's tag to autolyse or regress it.`,
		);
	}
	if (!target.loaded) return concludeElsewhere(action, params, state, target);
	const path = target.path;
	const priorFocus = state.documentPath;
	const focused = focusDocument(state, path);
	if (!focused.ok) return refuse(focused.guidance);
	const result = stageTransition(state, action, params);
	// Restore the focus the user had before, unless they were already
	// focused on the document just concluded.
	if (priorFocus && priorFocus !== path) focusDocument(state, priorFocus);
	return result;
}

/**
 * Conclude or retire a document of a quest this session has not
 * loaded. Nothing there is focused, so the stage machine runs on the
 * stage the file holds, the stage is written to the file, and the
 * Journey entry goes to the document's own quest. The session stays
 * on its own quest and its focus does not move.
 */
function concludeElsewhere(
	action: "conclude" | "retire",
	params: QuestToolParams,
	state: QuestState,
	target: Address,
): QuestResult {
	const shown = displayPath(target.path);
	let text: string;
	try {
		text = readFileSync(target.path, "utf8");
	} catch (err) {
		return refuse(`Cannot read ${shown}: ${(err as Error).message}`);
	}
	const parsed = parseDocumentFrontMatter(text);
	if (!parsed) {
		return refuse(
			`${shown} has front matter the parser cannot read, so its stage is unknown. Load ${target.questId} and repair it first.`,
		);
	}
	const { id, kind, stage } = parsed.frontMatter;
	const result = transition(
		{ stage },
		{ action, note: params.note, reason: params.reason },
	);
	if (!result.ok) return refuse(result.guidance);
	// Core writes the stage through the loaded quest's slots; a view
	// aimed at the other quest reuses that validated, locked write
	// rather than keeping a second copy of it here.
	const view: QuestState = {
		...state,
		questDir: target.questDir,
		documentPath: target.path,
	};
	if (!writeDocumentStage(view, result.state.stage)) {
		return refuse(
			`Could not write the stage change to ${shown}; the document stays ${stage}.`,
		);
	}
	const said =
		action === "conclude"
			? `Sporulated ${kind} ${id}.`
			: `Aborted ${kind} ${id}: ${params.reason ?? "no reason given"}.`;
	appendJourneyByPath(target.questDir, said);
	// An identity transform: the write stamps `updated` and nothing else.
	mutateQuestFrontMatter(target.questDir, (fm) => fm);
	const here = state.questId
		? `This session stays on ${state.questId}.`
		: "Nothing was loaded.";
	return ok(`${said} It belongs to ${target.questId}. ${here}`, {
		stage: result.state.stage,
	});
}

/** What is said of a tree git reads as holding nothing a close would lose. */
const HOLDS_NO_WORK = "nothing uncommitted or unpushed";

/**
 * The trees of the loaded quest on this machine as a close would find
 * them, none touched: those it cut, by the judging its sealing makes
 * (`../sessions/trees/trees-at-end.ts`, asked to list only), those a carry
 * brought, by the judging their giving back makes, and those it only
 * lists, which a close leaves. The work each holds is read by the git
 * a giving back runs, where the session at `place` runs its commands.
 */
async function treesAtClose(
	state: QuestState,
	place: SessionPlace | undefined,
	signal?: AbortSignal,
): Promise<TreeAtClose[]> {
	let git: GiveBackGit | string | undefined;
	const work = async (path: string) => {
		git ??= await gitToGiveBack(place, signal, state.fenceOf);
		if (typeof git === "string") return git;
		// The hypha names a checkout in a `src` by the folder above it.
		const inner = join(path, "src");
		const at =
			!existsSync(join(path, ".git")) && existsSync(join(inner, ".git"))
				? inner
				: path;
		return (await workHeld(at, git)) ?? HOLDS_NO_WORK;
	};
	const cut = await releaseTreesAtEnd(state, {
		listOnly: true,
		...(signal ? { signal } : {}),
	});
	const trees: TreeAtClose[] = [];
	for (const { path, withheld } of cut.would) {
		trees.push({
			path,
			work: await work(path),
			fate:
				withheld === undefined
					? "its provider would be asked to release it, told its work has ended"
					: `its provider would be asked for a plain release, not told its work has ended: ${withheld}`,
		});
	}
	for (const { path, reason } of cut.blocked) {
		trees.push({
			path,
			work: await work(path),
			fate: `it would be left standing: ${reason}`,
		});
	}
	const carried = await carriedGivenBack(
		state,
		new Set(trees.map((tree) => tree.path)),
		signal,
		place,
		true,
	);
	for (const path of carried.back) {
		// One a carry brought is read before it is listed as going; one
		// that stands here under another machine's record is read now.
		const held = await work(path);
		trees.push({
			path,
			work: held,
			fate:
				held === HOLDS_NO_WORK
					? "it would be given back, as a tree that came here from another machine"
					: "its provider would be asked for a plain release, which refuses a tree that holds work",
		});
	}
	for (const { path, why } of carried.left) {
		trees.push({ path, fate: `it would be left standing: ${why}` });
	}
	// The hypha names a checkout in a `src` by the folder above it.
	const said = new Set(
		trees.flatMap(({ path }) =>
			basename(path) === "src" ? [path, dirname(path)] : [path],
		),
	);
	const listing = state.questDir ? listTreesOnQuest(state.questDir) : undefined;
	for (const { path, origin } of listing?.ok ? treesHere(listing.trees) : []) {
		if (origin === "scaffolded" || said.has(path)) continue;
		trees.push({
			path,
			fate: "it would stay, since the hypha lists it and didn't cut it here: `tree-release` with its cwd gives one back",
		});
	}
	return trees;
}

/**
 * What closing the loaded quest would do, read and said with nothing
 * changed, where `params` asks a dry run of it by its id alone:
 * nothing for any other call, which goes on as it did. What would
 * refuse it is the refusal the close itself is given, by the calls a
 * close makes of the changes' hosts and its node first, and what it
 * would remove and leave is read where the seal judges each
 * (`./seal.ts`). No row is raised, no provider is asked to release
 * and nothing is written.
 */
export async function ownCloseRead(
	state: QuestState,
	pi: ExtensionAPI,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<QuestResult | undefined> {
	const { questId: id, questDir } = state;
	if (
		params.dryRun !== true ||
		!id ||
		!questDir ||
		(params.id ?? "").trim() !== id ||
		params.scope === "document"
	) {
		return undefined;
	}
	const target = action === "conclude" ? "concluded" : "retired";
	const named = { action, id, ...titled(state) };
	if (state.questStatus === target) {
		return ok(closedAlreadySaid(named), { dryRun: true });
	}
	// The close's own calls, as a call that is no dry run makes them.
	const real = { ...params, dryRun: false };
	const askedAt = await changesAskedAtSeal(state, pi, action, real, signal);
	const undelivered = await undeliveredAtSeal(state, pi, action, real, signal);
	const start = await startAtSeal(state, real);
	const closing = await draftsAtRetire(state, action, real);
	const held = sealHeld(
		state,
		session,
		action,
		real,
		undelivered,
		askedAt,
		start,
		closing,
		true,
		undefined,
		true,
	);
	const refusal =
		held && !held.ok
			? unmarked(held.guidance)
			: sealRefused(state, action, real).refusal;
	const here = currentSessionId(session, undefined);
	const place = here ? { session: here, cwd: session.cwd } : undefined;
	const older =
		state.scratchDir && existsSync(state.scratchDir)
			? state.scratchDir
			: undefined;
	const reaped = older !== undefined && isReapableScratch(older);
	const trees = await treesAtClose(state, place, signal);
	if (signal?.aborted) {
		return refuse(
			"The dry run was stopped before it had read the close whole, so nothing is said of it here. Nothing was done; ask it again to read it.",
		);
	}
	const scratch = scratchAtSeal(id, state.inUse);
	const elsewhere = scratchLeftElsewhere(id, sessionsOnRecord(state));
	const open = action === "conclude" ? openChangesLeft(id) : undefined;
	return ok(
		closePreviewSaid({
			...named,
			...(refusal === undefined ? {} : { refusal }),
			status: state.questStatus ?? "active",
			priority: state.questPriority ?? "active",
			...(scratch ? { scratch } : {}),
			...(older !== undefined && reaped ? { older } : {}),
			trees,
			documents: documentsAtSeal(questDir, target),
			more: [
				...(older !== undefined && !reaped
					? [
							`Its older scratch directory, ${older}, would stay, with only the record of it cleared: a close removes one only under this machine's temporary folder.`,
						]
					: []),
				...(elsewhere ? [elsewhere] : []),
				...(open ? [open] : []),
				...(closing
					? [
							`It would close ${count(closing, "draft")} it proposed that nobody else spoke on.`,
						]
					: []),
			],
		}),
		{ dryRun: true },
	);
}

/** The loaded quest's title, where it has one. */
function titled(state: QuestState): { title?: string } {
	return state.questTitle ? { title: state.questTitle } : {};
}

/**
 * Quest-or-document scoped conclude/retire. With a focused
 * document and no explicit scope, delegates to
 * stageTransition. Otherwise concludes or retires the
 * whole quest and auto-prunes its trees. A seal of the loaded
 * quest says how many items of its plan were `reworded`, and runs
 * what it runs of a carried tree where the commands of the session
 * at `place` run. Quests named by id that aren't loaded go by the
 * sweep, which leaves open each that `heldForWord` answers is held
 * for the person's word.
 */
export async function concludeOrRetire(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
	signal?: AbortSignal,
	reworded = 0,
	place?: SessionPlace,
	heldForWord?: () => Promise<HeldForWord[]>,
): Promise<QuestResult> {
	// An explicit id targets that id rather than the loaded quest, so
	// naming an id never silently falls through to the loaded quest.
	// A single document-kind id concludes that document (not
	// undoable, see concludeDocumentById); a quest id or any comma
	// list runs the sweep, which removes each quest's scratch folder and
	// whose undo restores only status and priority.
	const targetId = (params.id ?? "").trim();
	const declaredScope =
		params.scope === "quest" || params.scope === "document"
			? params.scope
			: undefined;
	// Naming the loaded quest seals it in full: trees pruned, workspace
	// cleared, documents sealed. The sweep is for quests not loaded here.
	if (
		targetId.length > 0 &&
		targetId === state.questId &&
		declaredScope !== "document"
	) {
		return (
			refuseSealingDryRun(
				params,
				action,
				`the hypha this session extends ${targetId}`,
			) ?? sealLoadedQuest(state, action, params, signal, reworded, place)
		);
	}
	if (targetId.length > 0) {
		// A single document-kind id (PLAN/RSCH/BRIF/RPRT) concludes or
		// retires that document under the loaded quest, with the same
		// (non-undoable) semantics as concluding a focused document.
		// Quest ids, and any comma list, run the quest sweep.
		const subdir = targetId.includes(",")
			? undefined
			: subdirForDocumentId(targetId);
		// A declared scope wins over id-shape inference, so the caller
		// can be explicit rather than relying on the tool guessing from
		// whether the id looks like a document or a quest.
		if (declaredScope === "document") {
			if (!subdir) {
				return refuse(
					`scope:document needs a single document id (PLAN, RSCH, BRIF or RPRT); "${targetId}" is not one.`,
				);
			}
			return (
				refuseSealingDryRun(params, action, `document ${targetId}`) ??
				concludeDocumentById(state, action, params, targetId, subdir)
			);
		}
		if (declaredScope === "quest") {
			return sweepQuests(state, action, params, heldForWord);
		}
		if (subdir) {
			return (
				refuseSealingDryRun(params, action, `document ${targetId}`) ??
				concludeDocumentById(state, action, params, targetId, subdir)
			);
		}
		return sweepQuests(state, action, params, heldForWord);
	}
	if (!state.questDir) {
		return refuse("Extend a hypha before ending anything.");
	}
	const scope =
		params.scope === "quest" || params.scope === "document"
			? params.scope
			: state.documentId
				? "document"
				: "quest";
	if (scope === "document") {
		return (
			refuseSealingDryRun(
				params,
				action,
				`the focused document ${state.documentId ?? ""}`.trim(),
			) ?? stageTransition(state, action, params)
		);
	}
	// Sealing a quest is final, prunes its trees and sets it to someday,
	// so it is never inferred from what happens to be loaded. A quest was
	// once concluded this way when the person meant to put it down.
	const [ending, act] =
		action === "conclude"
			? ["Autolysis", "autolyse"]
			: ["Regression", "regress"];
	return refuse(
		`${ending} ends a hypha for good, so it needs the hypha named: pass \`id: ${saidId(state.questId ?? "")}\` (${state.questTitle ?? "the one this session extends"}) to ${act} it. To stop extending it and leave its record as it stands, use \`retract\`.`,
	);
}
