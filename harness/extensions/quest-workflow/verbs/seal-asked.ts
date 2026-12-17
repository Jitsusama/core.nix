/**
 * Who asked for a quest, and what closing one of the person's takes.
 *
 * A session could conclude its own quest with items of its plan
 * unchecked, child quests live, changes open and asks of the person
 * unanswered: each was a warning, the quest was sealed all the same,
 * what it had waiting on them went with it, and minutes later the
 * session ended itself. Quests they had asked for closed that way on
 * a merge, with nothing of it on their machines, and no session's
 * memory of a rule stopped the next.
 *
 * So a quest says who asked for it as it is made ({@link
 * askerAtBirth}), and where a session means to conclude the quest it
 * has loaded, one of theirs, with something open, or to retire it,
 * nothing is sealed: the act is held for their word
 * (lib/guardian/wanted.ts). Their yes on its row, or a yes typed in
 * the session's window while it is held, closes it by the same call;
 * leaving it keeps it open; and closing what was open needs no word
 * of theirs. A session that no longer wants the close takes its row
 * back by the name the refusal quotes, which closes nothing. The row
 * is for closing with something open and never for blessing a quest
 * that has nothing open, which seals as it did.
 *
 * A row is raised only where the session asks for their word on
 * purpose. On 16 December two sessions were refused a conclude,
 * settled what was open and concluded, once 28 seconds on, and each
 * time a row had stood and the bell been judged over a thing that
 * never needed the person. So a conclude that gives no `reason`
 * raises nothing and is told the two ways; the same call with a
 * `reason` raises the row, which says what is open and that reason.
 * A retire always gave one.
 *
 * A held close is one ask. On 17 December a retire raised three rows
 * in four minutes, and two rang: a reason said in other words put
 * the row back, and a line they typed that was no yes ended the row
 * and left nothing, so the next retire asked anew. So the row says
 * what it asks apart from the reason: a close tried again keeps its
 * row, its start and the reason first said, and stands anew only
 * where what is open, or what a retire closes, has changed. And a
 * line they type that is no yes is their answer, kept as Keep It
 * Open is: the same call raises no row, and is told they wrote.
 * Their word still has two roads to a close they left
 * (../sessions/left-close.ts): a yes as their next line, and a
 * press of the row put back for a call inside a run of theirs.
 *
 * The second way is said with what it costs ({@link rowOffered}).
 * Told only that a reason raises a row, a cell took it as the way
 * to close and rang the person, on 16 December, over a hypha a cell
 * had asked for.
 *
 * One of those sessions settled what was open by rewriting three
 * unchecked items of its plan as prose. That is a session's to do,
 * and it is said: what was unchecked at a refusal is kept by the
 * session, and the seal counts in its Journey line the items among
 * them neither ticked nor still open ({@link rewordedAtSeal}).
 *
 * What can't be read is not known, and not known is open: a README,
 * a primary plan, a folder of quests, a record of what it proposed
 * or a record of what waits on them that is there and can't be read
 * each holds the conclude, said as what it is and never as a count
 * (lib/mesh/open-on-quest.ts).
 *
 * A change it proposed holds the conclude only as its host says, asked
 * as the quest concludes ({@link changesAskedAtSeal}): one read open
 * since, or one nothing was read of since, said as its host giving
 * no answer, each named. What a session's clock last kept of a change is not
 * counted, since a row stood an hour on 16 December over a change
 * merged two minutes before (lib/mesh/looks/own-open.ts).
 *
 * A merge is not a delivery, so what a quest merged that is not on a
 * machine the person works at is open too
 * (lib/mesh/looks/undelivered.ts): the conclude asks the machine's
 * node what each of their machines is built from, and the changes'
 * host where that build holds trunk, before anything is counted
 * ({@link undeliveredAtSeal}). A change in a repository none of their
 * machines is built from can't be held against any, so it holds
 * nothing and is said with the conclude as one that could not be
 * read ({@link saidWithSeal}); so is every change where no node
 * answers. A change merged and then undone reads as delivered once
 * a machine holds both.
 *
 * Where that is all that is open, the hold is said to the session
 * alone. Five times in ninety minutes on 16 December a session on a
 * machine lent for the work concluded its hypha on a merge, and each
 * time a row stood for the person and rang, over a question that was
 * never theirs: no word of theirs puts a change on a machine. So no
 * row is raised for it, with a reason or without; the session is told
 * each change and the machine it is not on, and that the same call
 * concludes the hypha once they are there. A yes typed in its window
 * takes no such conclude either: the session is told to ask nothing,
 * so a yes there would be their word for something else. A row that
 * stood from before is lowered by such a call, unless they answered
 * it by keeping the hypha open, which stays their answer; and by any
 * seal that goes on, a cell's hypha among them.
 *
 * A quest closed by id, from a session that doesn't have it loaded,
 * is read the same way, under the same act (../sessions/held-by-id.ts), and a
 * session that puts a quest down lowers the row it raised for it
 * (../sessions/put-down.ts). In a session with no window, a line of
 * theirs in its log answers the row where the session says so
 * (../sessions/answered-in-log.ts).
 *
 * A quest a session asked for seals as it did, as does any quest
 * where nothing shows the session's rows to the person: a row nobody
 * reads would hold a quest open for good. One a cell asked for is
 * held as theirs all the same where a line of their own stands in
 * the log of the session that closes it: its record names the cell
 * for good, so work they took up after it was made would close on
 * the session's word, and the log is read as it closes, as it was
 * as the hypha was made. So are the logs of its other sessions
 * (lib/internal/quest/sessions/wrote-in-another.ts): a line of theirs in any of them
 * holds it the same way, and so does one of them this machine can't
 * read, which says nothing either way. And one whose record names no asker, read
 * as a cell's by the cell its work split from, is held as theirs
 * where the session's node may say they asked its start
 * ({@link startAtSeal}). One whose record names nobody at all is
 * theirs as it was, but on a worker machine only where a line of
 * their own stands in that log or its node says they asked the
 * session's start: else it stays open and raises no row, since a
 * row there rang them over work a cell's need began. The session is
 * told of a pick through the load that hears rows (extensions/
 * review-integration), which this package always loads beside this
 * one.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import {
	auditQuestRecord,
	isRecordSound,
} from "../../../lib/core/internal/quest/record-audit.ts";
import { saidSeal } from "../../../lib/core/quest/said.ts";
import { sessionSlot } from "../../../lib/core/session/index.ts";
import {
	dropWanted,
	leftOnItsRow,
	takeBackDoor,
	waitsOnWord,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { primaryPlanItemsIn } from "../../../lib/internal/quest/documents/plan-drift.ts";
import {
	ASKER,
	askerRead,
	askerSaid,
} from "../../../lib/internal/quest/fields/asker.ts";
import { noPersonHere } from "../../../lib/internal/session/no-person.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { wantsShown } from "../../../lib/internal/session/wants.ts";
import { FROM_PERSON, questAddress } from "../../../lib/mesh/address.ts";
import { hostedChange } from "../../../lib/mesh/looks/own-asked.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import {
	askOpenLeft,
	openLeftHeldOn,
	openLeftSince,
} from "../../../lib/mesh/looks/own-open.ts";
import { reachReadSaid } from "../../../lib/mesh/looks/reach-read.ts";
import {
	notOnSaid,
	reachAsksHere,
	type Undelivered,
	undeliveredAsked,
	unreadSaid,
	unsaidSaid,
} from "../../../lib/mesh/looks/undelivered.ts";
import { openOnQuest, questsListed } from "../../../lib/mesh/open-on-quest.ts";
import { waitingFolder } from "../../../lib/mesh/waiting.ts";
import { workerSocket } from "../../../lib/mesh/worker-socket.ts";
import { count } from "../../../lib/ui/count.ts";
import { logOf } from "../lifecycle.ts";
import {
	cellAskedAtBirth,
	cellSeededAtBirth,
	personAskedAtSeal,
} from "../sessions/cell-asked-at-birth.ts";
import { HELD_AS_THEIRS } from "../sessions/held-as-theirs.ts";
import {
	askedAnew,
	backRefused,
	closeOnTypedYes,
	heldAgain,
	KEEP_IT_OPEN,
	leftRefused,
	yesForWhatItShowed,
} from "../sessions/left-close.ts";
import { wroteOnHypha } from "../sessions/wrote-on-hypha.ts";
import type { QuestState } from "../state.ts";
import { ownDraftsToClose } from "./seal.ts";
import { type QuestResult, type QuestToolParams, refuse } from "./shared.ts";

/** How long one ask of the changes' host may take as a quest concludes. */
const HOST_PATIENCE_MS = 15_000;

/** The act a conclude or a retire of `quest` is held under. */
function sealKey(action: "conclude" | "retire", quest: string): string {
	return `seal:${action}:${quest}`;
}

/**
 * Whether a conclude or a retire of `quest` waits in `session` on the
 * person's word: held for their yes, or left by them to stay open.
 * What closes a hypha on no call of its session's asks this first
 * (../sessions/seeded-hypha-end.ts), so nothing closes under a row and
 * no row is left standing over a hypha that is closed.
 */
export function sealWaitsOnWord(
	session: ExtensionContext,
	quest: string,
): boolean {
	return (["conclude", "retire"] as const).some((action) =>
		waitsOnWord(session, sealKey(action, quest)),
	);
}

/** Parts said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/**
 * What a conclude refused for giving no reason is told of the row a
 * reason raises: that it rings the person and is for work they asked
 * for or took up, and that the reason for closing a hypha a cell
 * asked for goes to that cell, with no row. With `cellFirst`, where
 * the hypha is held only because nothing says a cell asked for it,
 * the cell's road is said before the row's.
 */
function rowOffered(cellFirst: boolean): string {
	const row =
		"An autolyse by the same call with a `reason` raises a row in their launcher, which rings them with what is open and your reason: it is for work they asked for or took up";
	return cellFirst
		? `Where a cell asked for this hypha, say to that cell why it should close with that open and leave the hypha open, raising no row. ${row}.`
		: `${row} that should close with that open. Where a cell asked for this hypha and its record doesn't say so, say your reason to that cell and leave the hypha open, raising no row.`;
}

/**
 * What a quest made now in `session`, whose loaded quest is `loaded`,
 * says of who asked for it: the person, where a line of theirs
 * stands in its log; else the quest the session is on, by its
 * address, since a session at work on one makes another for that
 * work; else the cell its node says asked the session's start, since
 * a hypha such a session makes with none loaded is that start's work
 * (../sessions/cell-asked-at-birth.ts), and never where the node may
 * say the person asked it; else, on a machine with no node to ask,
 * the cell its sprout's seed says it came from. Nothing where none
 * of them says, which is read as the person's: unsure is theirs.
 */
export async function askerAtBirth(
	session: ExtensionContext,
	loaded: string | null | undefined,
): Promise<Readonly<Record<string, string>>> {
	if (personWroteIn(logOf(session))) return { [ASKER]: FROM_PERSON };
	if (loaded) return { [ASKER]: questAddress(loaded) };
	const cell = (await cellAskedAtBirth()) ?? cellSeededAtBirth(session);
	return cell === undefined ? {} : { [ASKER]: cell };
}

/**
 * Whether the person asked for the quest `id` under `questsRoot`: by
 * what it says of its asker, else by what the nearest quest above it
 * says. One that says nothing, with nothing above it that does, is
 * theirs, as is one that can't be read. One that names no asker and
 * says the cell its work split from is that cell's
 * (lib/internal/quest/fields/asker.ts).
 */
function askedByPerson(questsRoot: string, id: string): boolean {
	const said = askerSaid(discoverQuests(questsRoot).index, id);
	return said === undefined || said === FROM_PERSON;
}

/**
 * What a hypha's session's start says of whose it is, as its node
 * says as the hypha closes: `theirs`, where it may be the person's;
 * `nobodys`, where its record names nobody and nothing shows they
 * asked; nothing, where the record is read as it stands.
 */
export type SealStart = "theirs" | "nobodys" | undefined;

/**
 * How nobody's hypha is named to the session that would close it:
 * `named` stays open, with no row. With `onIt` false no node was asked.
 */
function namesNobody(
	named: string,
	action: "conclude" | "retire",
	onIt: boolean,
): string {
	const node = onIt
		? "its node doesn't say they asked its start"
		: "no node was asked whether they asked its start, since this session is none of its own";
	return `Nothing shows who asked for ${named}: its record names nobody, the person wrote nothing in its sessions, and ${node}. So it stays open: no row is raised and nobody is rung. Where a cell asked for this work, write \`asker: ADDRESS\`, with that cell's address, in the front matter of its README with your edit tool, since no act of this tool writes it, and ${saidSeal(action)} again, which needs no word of theirs. Where you can't tell who asked, say what is open to the cell that started this session, or to need, and rest.`;
}

/**
 * Whether the hypha the call closes may be the person's by its
 * session's start, asked of the node as the hypha closes: of one
 * whose record names no asker and is read as a cell's by the cell its
 * work split from. That line is written also for a start the person
 * asked through a cell, and the record keeps no mark of which, so on a
 * worker machine the node is asked once more who asked this session's
 * start (../sessions/cell-asked-at-birth.ts), and the hypha is theirs
 * where it names no cell: it may say they asked, or it gives no
 * answer. On a machine that names no worker socket there is no node
 * to ask, and the split stands as the seed's word did. What a session
 * is told of its own record, and what its own end reads, ask no node
 * and go by the split alone (lib/mesh/own-record.ts): this is the
 * stricter of the two.
 *
 * A record that names nobody at all, with nothing above it that does,
 * says less still. On a worker machine its node is asked whether the
 * person asked this session's start or stood behind it: where it says
 * so the hypha is theirs as before, and where it names a cell or
 * nobody, or gives no answer, the hypha is `nobodys`, which
 * {@link sealHeld} neither closes nor raises a row for. With no worker
 * socket such a record is theirs, as it was.
 *
 * The node speaks only of the start of the session that asks it. So
 * where `onIt` is false, as for one that closes the hypha by id
 * (../sessions/held-by-id.ts), no node is asked: a record that names
 * nobody is `nobodys` there, and one read by its split stands.
 */
export async function startAtSeal(
	state: QuestState,
	params: QuestToolParams,
	onIt = true,
): Promise<SealStart> {
	const quest = state.questId;
	if (
		!quest ||
		params.dryRun === true ||
		!(params.id ?? "").split(",").some((id) => id.trim() === quest) ||
		workerSocket() === undefined
	) {
		return undefined;
	}
	const read = askerRead(discoverQuests(state.questsRoot).index, quest);
	if (read === undefined) {
		return onIt && (await personAskedAtSeal()) ? undefined : "nobodys";
	}
	if (read.split !== true || !onIt) return undefined;
	return (await cellAskedAtBirth()) === undefined ? "theirs" : undefined;
}

/**
 * What stands open on the loaded quest beside what it merged that is
 * not delivered, a phrase each, said to `whom` it waits on: none
 * where nothing does. The changes it proposed are said by what was
 * read of each on its host since `askedAt`, when their hosts were
 * asked: read here, as the rest is, so a change proposed since that
 * ask holds too.
 */
function openOn(
	state: QuestState,
	quest: string,
	whom: string,
	askedAt: number | undefined,
): string[] {
	const proposed = ownChangesBeside(stateDir("looks"));
	const { planUnchecked, planUnread, liveChildren, waiting } = openOnQuest(
		{
			questDir: state.questDir ?? undefined,
			index: questsListed(state.questsRoot),
			ownChanges: proposed,
			waiting: waitingFolder(),
		},
		quest,
	);
	const left = openLeftSince(proposed, quest, askedAt);
	const open: string[] = [];
	if (planUnchecked === undefined) {
		open.push(
			planUnread === "readme"
				? "a README that can't be read"
				: "a primary plan it names that can't be found or read",
		);
	} else if (planUnchecked > 0) {
		open.push(`${count(planUnchecked, "item")} of its plan unchecked`);
	}
	if (liveChildren === undefined) {
		open.push("a folder of hyphae that can't be read");
	} else if (liveChildren > 0) {
		open.push(
			`${count(liveChildren, "hypha it leads", "hyphae it lead")} still live`,
		);
	}
	if (left === undefined) {
		open.push("a record of what it proposed that can't be read");
	} else {
		open.push(...openLeftHeldOn(left));
	}
	if (waiting === undefined) {
		open.push(`a record of what waits on ${whom} that can't be read`);
	} else if (waiting > 0) {
		open.push(`${count(waiting, "thing")} waiting on ${whom}`);
	}
	return open;
}

/** Whether `params` asks to conclude the quest `state` has loaded, whole. */
function concludesLoaded(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
): boolean {
	const quest = state.questId;
	return (
		action === "conclude" &&
		!!quest &&
		!!state.questDir &&
		(params.id ?? "").split(",").some((id) => id.trim() === quest) &&
		params.scope !== "document" &&
		params.dryRun !== true &&
		state.questStatus !== "concluded"
	);
}

/**
 * The items of a quest's primary plan that stood unchecked as a
 * conclude of it was refused in `session`, by their words, for each
 * quest so refused. Kept by the session alone: one that starts again
 * between a refusal and the seal counts nothing reworded.
 */
const openAtRefusal = (session: ExtensionContext) =>
	sessionSlot<Map<string, Set<string>>>(
		"pi:plan-open-at-a-refused-conclude",
		session,
		() => new Map(),
	);

/** Keep what the plan of `quest`, in `questDir`, leaves unchecked as its conclude is refused. */
function keepOpenItems(
	session: ExtensionContext,
	quest: string,
	questDir: string,
): void {
	const kept = openAtRefusal(session);
	const items = kept.get(quest) ?? new Set<string>();
	for (const item of primaryPlanItemsIn(questDir)?.open ?? []) items.add(item);
	kept.set(quest, items);
}

/**
 * How many items of the loaded quest's plan left it by an edit and
 * not a tick since a conclude of it was refused in `session`, as
 * `params` asks to conclude it: those unchecked at a refusal whose
 * words the plan now holds neither ticked nor unchecked. None for
 * any other call, or where no conclude was refused.
 */
export function rewordedAtSeal(
	state: QuestState,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
): number {
	if (!state.questId || !state.questDir) return 0;
	if (!concludesLoaded(state, action, params)) return 0;
	const kept = openAtRefusal(session).get(state.questId);
	const now = primaryPlanItemsIn(state.questDir);
	if (kept === undefined || now === undefined) return 0;
	const stands = new Set([...now.open, ...now.ticked]);
	return [...kept].filter((item) => !stands.has(item)).length;
}

/**
 * Ask their hosts how the changes the loaded quest proposed stand
 * that may be open, as `params` asks to conclude it: GitHub through
 * `pi`, another host through the review provider that claims the
 * change. What each says is kept, and what is counted after reads
 * it. Answers when it asked, or nothing for any other call, which
 * asks nobody. A quest with no change that may be open asks nobody
 * either.
 */
export async function changesAskedAtSeal(
	state: QuestState,
	pi: ExtensionAPI,
	action: "conclude" | "retire",
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<number | undefined> {
	if (!state.questId || !concludesLoaded(state, action, params)) {
		return undefined;
	}
	const askedAt = Date.now();
	await askOpenLeft(
		ownChangesBeside(stateDir("looks")),
		state.questId,
		{
			gh: (args) =>
				pi.exec("gh", [...args], {
					timeout: HOST_PATIENCE_MS,
					...(signal ? { signal } : {}),
				}),
			hosted: (url) => hostedChange(url, HOST_PATIENCE_MS),
		},
		askedAt,
	);
	return askedAt;
}

/**
 * How many drafts the loaded quest proposed a retire of it would
 * close (lib/mesh/looks/own-drafts.ts), read on their hosts as
 * `params` asks to retire it, so the row that holds the retire for
 * the person's word says it and their yes is a yes to that too.
 * Nothing for any other call, or where no count can be read.
 */
export async function draftsAtRetire(
	state: QuestState,
	action: "conclude" | "retire",
	params: QuestToolParams,
): Promise<number | undefined> {
	const quest = state.questId;
	if (
		action !== "retire" ||
		!quest ||
		!(params.id ?? "").split(",").some((id) => id.trim() === quest) ||
		params.scope === "document" ||
		params.dryRun === true ||
		state.questStatus === "retired"
	) {
		return undefined;
	}
	return ownDraftsToClose(quest, state.questsRoot);
}

/**
 * What the loaded quest merged that is not on a machine the person
 * works at, asked as `params` asks to conclude it: of this machine's
 * node, what each machine is built from, and of the changes' host,
 * through `pi`, where that build holds trunk. Nothing for any other
 * call, or where the record of what it proposed can't be read. A
 * quest with no change on trunk asks nobody.
 */
export async function undeliveredAtSeal(
	state: QuestState,
	pi: ExtensionAPI,
	action: "conclude" | "retire",
	params: QuestToolParams,
	signal?: AbortSignal,
): Promise<Undelivered | undefined> {
	if (!state.questId || !concludesLoaded(state, action, params)) {
		return undefined;
	}
	return undeliveredAsked(
		ownChangesBeside(stateDir("looks")),
		state.questId,
		reachAsksHere(
			async (args) =>
				(
					await pi.exec("gh", [...args], {
						timeout: HOST_PATIENCE_MS,
						...(signal ? { signal } : {}),
					})
				).stdout,
			Date.now(),
		),
	);
}

/**
 * The answer `result` of a conclude that went on, with what of the
 * quest is `undelivered` said after it: the changes it merged that
 * are not on a machine of the person's, where it concluded all the
 * same (a session's own quest, or theirs on their yes), those
 * nothing could be held against, and which machines its changes were
 * held against and which they could not be, so a conclude that read
 * every change as delivered says of which machines that is true. A
 * refusal is answered as it was.
 */
export function saidWithSeal(
	result: QuestResult,
	undelivered: Undelivered | undefined,
): QuestResult {
	if (!result.ok || !undelivered) return result;
	const notOn = notOnSaid(undelivered.notOn);
	const said = [
		...(notOn.length > 0
			? [
					`It autolysed with ${SAID_TOGETHER.format(notOn)}: merged, not delivered.`,
				]
			: []),
		...[unreadSaid(undelivered.unread)].filter((line) => line !== undefined),
		...[reachReadSaid(undelivered.machines, true)].filter(
			(line) => line !== "",
		),
	];
	if (said.length === 0) return result;
	return { ...result, message: `${result.message} ${said.join(" ")}` };
}

/**
 * Hold the conclude or retire `params` asks of the loaded quest for
 * the person's word, where it is theirs to give: answers the refusal
 * that says so, or nothing where the seal goes on as it would. It
 * goes on where the call names no id that is the loaded quest's (a
 * list that names it is a call that does), or names a document, where
 * the seal would refuse it anyway, where a conclude finds nothing
 * open, where the quest is a session's, no line of the person's
 * stands in the log of any session on it and each of those logs can
 * be read ({@link wroteOnHypha}), where their yes stands, and
 * where nothing shows the session's rows to them. What the quest
 * merged that is `undelivered` is open with the rest, where the
 * caller asked ({@link undeliveredAtSeal}), and the changes it
 * proposed are open as their hosts said since `askedAt`, when the
 * caller asked them ({@link changesAskedAtSeal}); with none, nobody
 * asked, and each that may be open holds as one not answered for.
 * A conclude that gives no reason raises no row, and is told how
 * to ask for one. Where what it merged that is undelivered is all
 * that is open, no row is raised with a reason either: the session
 * is told each change and the machine it is not on, and no yes typed
 * in its window takes it. A seal that goes on, and a conclude so
 * told, lower each row of the hypha's that stood from before, but a
 * conclude so told leaves one they answered by keeping it open.
 * A close tried again while its row stands leaves the row as it is,
 * whatever reason is said, and one they answered by a line that was
 * no yes raises none and is told so.
 * `start` says what the hypha's session's start makes of it, where
 * the caller asked ({@link startAtSeal}): one that is `nobodys` and
 * that no session's log shows a line of theirs in neither closes nor
 * raises a row, since nothing shows they asked for it and a row
 * would ring them over work that isn't theirs. Its session is told
 * to write who asked into its record, and each row of the hypha's
 * that stood unanswered is lowered. With a line of theirs in a
 * session of it, it is held as one they wrote in. `onIt` says
 * the session is one of the hypha's own, as one that has it loaded
 * is: a line of theirs in the log of a session that only names the
 * hypha by id (../sessions/held-by-id.ts) is no line in its session,
 * and the logs of the sessions its record lists are read either way.
 */
export function sealHeld(
	state: QuestState,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
	undelivered?: Undelivered,
	askedAt?: number,
	start?: SealStart,
	closing?: number,
	onIt = true,
): QuestResult | undefined {
	const quest = state.questId;
	const reason = params.reason?.trim() ?? "";
	if (
		!quest ||
		!state.questDir ||
		!(params.id ?? "").split(",").some((id) => id.trim() === quest) ||
		params.scope === "document" ||
		params.dryRun === true ||
		state.questStatus === (action === "conclude" ? "concluded" : "retired") ||
		(action === "retire" && reason === "")
	) {
		return undefined;
	}
	const key = sealKey(action, quest);
	const other = sealKey(action === "conclude" ? "retire" : "conclude", quest);
	const notOn = action === "conclude" ? (undelivered?.notOn ?? []) : [];
	const beside = (whom: string) =>
		action === "conclude" ? openOn(state, quest, whom, askedAt) : [];
	const open = (whom: string) => [...beside(whom), ...notOnSaid(notOn)];
	// Read once: whether anything is open beside what it merged that is
	// undelivered, and so whether that is all that is.
	const noneBeside = beside("the person").length === 0;
	const mergeAlone = action === "conclude" && noneBeside && notOn.length > 0;
	// The seal goes on, so a row raised while it was held goes, the
	// other act's with it: the hypha closes on no word of theirs, and
	// no row is left standing over one that is closed.
	const goesOn = () => {
		dropWanted(session, key);
		dropWanted(session, other);
		return undefined;
	};
	if (action === "conclude" && noneBeside && notOn.length === 0) {
		return goesOn();
	}
	if (noPersonHere() || !wantsShown()) return goesOn();
	// A cell's hypha is its cell's to close, whatever a row said of it
	// while its record named the person: but not one whose start they
	// may have asked, or one they wrote in a session of, since work they
	// took up is not closed without them. The logs are read last.
	const written = () => {
		const by = wroteOnHypha(state, quest, session, onIt);
		return by === undefined ? undefined : HELD_AS_THEIRS[by];
	};
	// One that names nobody is theirs only by a line of theirs that can
	// be read: its node was asked, and didn't say they asked its start.
	const nobodys = start === "nobodys" && written() !== HELD_AS_THEIRS.wrote;
	const why = nobodys
		? undefined
		: start === "nobodys"
			? HELD_AS_THEIRS.wrote
			: askedByPerson(state.questsRoot, quest)
				? HELD_AS_THEIRS.asked
				: start === "theirs"
					? HELD_AS_THEIRS.start
					: written();
	if (why === undefined && !nobodys) return goesOn();
	const named = state.questTitle ? `the hypha ${state.questTitle}` : quest;
	const with_ = (whom: string) => SAID_TOGETHER.format(open(whom));
	// What their yes would be a yes to, apart from why the session asks.
	const asked =
		action === "conclude"
			? `autolysing ${named}, with ${with_("you")}`
			: `regressing ${named}${closing ? `, and closing ${count(closing, "draft")} of yours that nobody else touched` : ""}`;
	// A yes they gave on a row that came back is for what it showed.
	yesForWhatItShowed(state, session, key, asked);
	const yes = yesTo(session, key, Date.now());
	if (yes !== undefined) {
		closeOnTypedYes(state, yes);
		return goesOn();
	}
	// A record that is not whole refuses the conclude by itself, and
	// says what to put right: no row is raised for a call that can't go.
	if (
		action === "conclude" &&
		!isRecordSound(auditQuestRecord(state.questDir))
	) {
		return undefined;
	}
	if (why === undefined) {
		// Nothing shows whose it is: it stays open and nothing rings. A
		// row that stood from before goes, but for one they answered.
		for (const act of [key, other]) {
			if (!leftOnItsRow(session, act)) dropWanted(session, act);
		}
		return refuse(namesNobody(named, action, onIt));
	}
	const theirs = why.opens(named);
	// Said to the session after what is open, never on the person's row.
	const reach = reachReadSaid(undelivered?.machines, true);
	const reached = reach === "" ? "" : ` ${reach}`;
	if (mergeAlone) {
		// All that is open is what it merged that is not on a machine of
		// the person's, which no word of theirs delivers: no row is raised,
		// nothing rings and nothing is held for a yes typed in a window,
		// and a row that stood from before goes. One they answered by
		// keeping the hypha open is left: that stays their answer.
		for (const act of [key, other]) {
			if (!leftOnItsRow(session, act)) dropWanted(session, act);
		}
		const each = SAID_TOGETHER.format(notOnSaid(notOn, notOn.length));
		// One not known only for want of a living session's code is told
		// with its cause and the way on (XL4N3E, 17 December).
		const unsaid = unsaidSaid(notOn);
		const notKnown = unsaid === undefined ? "" : ` ${unsaid}`;
		return refuse(
			`${theirs}, and all that is open of it is ${each}: merged, not delivered. No row is raised for the person and nothing is asked of them, since no word of theirs puts a change on a machine: don't ask them another way. Rest, and autolyse by the same call, which asks their machines afresh each time, once each change is on every machine named with it: that needs no word of theirs.${notKnown}${reached}`,
		);
	}
	if (action === "conclude") keepOpenItems(session, quest, state.questDir);
	// Only a call that says why asks for their word: with no reason no
	// row is raised, and the act is held only where a window stands for
	// them to type a yes in, which takes it as it took a row's.
	const asks = reason !== "";
	const typed = session.hasUI === true;
	const says = action === "conclude" ? "Autolyse It" : "Regress It";
	const what =
		action === "conclude"
			? `${asked}${asks ? `; its session says: ${reason}` : ""}`
			: `${asked}: ${reason}`;
	const row = asks
		? {
				yes: says,
				leave: KEEP_IT_OPEN,
				since: why.since,
				typed,
				asks: asked,
			}
		: undefined;
	// A row they lowered, by a line or on its row, is back for their
	// press where the call comes inside a run a line of theirs began.
	const back = row
		? backRefused(state, session, key, action, named, says, { what, row })
		: undefined;
	if (back) return back;
	// Asked before their leaving is read: an act they left is asked anew
	// once it has waited half a day, so a quest is not kept from closing
	// for the life of the session by one answer.
	const fresh = (asks || typed) && heldAgain(state, session, key, what, row);
	// A row that stood again and asks another thing now says so, counted.
	if (fresh) askedAnew(state, session, key, asked);
	if (!fresh && leftOnItsRow(session, key)) {
		return leftRefused(state, session, key, action, named, asked);
	}
	if (!asks) {
		return refuse(
			`${theirs}, and it has ${with_("the person")}, so this session's word alone doesn't autolyse it. No row is raised for them by this call. Close what is open and autolyse again, which needs no word of theirs. ${rowOffered(why === HELD_AS_THEIRS.start)}${reached}`,
		);
	}
	const held = `The ${saidSeal(action)} is held on a row in their launcher, and you are told their answer at once: on their yes, ${saidSeal(action)} by the same call. Don't ask them another way.${fresh ? "" : " It is the row raised when this was first asked, and it keeps the words it had then: calling again changes nothing on it."} ${takeBackDoor(key)}`;
	return refuse(
		action === "conclude"
			? `${theirs}, and it has ${with_("the person")}, so this session's word alone doesn't autolyse it. ${held} Or close what is open and autolyse again, which needs no word of theirs.${reached}`
			: `${theirs}, so this session's word alone doesn't regress it. ${held}`,
	);
}
