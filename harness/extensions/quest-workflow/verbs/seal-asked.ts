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
 * nothing is sealed: the act is held on a row of the session's own
 * (lib/guardian/wanted.ts), which says what is open. Their yes
 * there, or a yes typed in the session's window while the row
 * stands, closes it by the same call; leaving it keeps it open; and
 * closing what was open needs no word of theirs. The row is for
 * closing with something open and never for blessing a quest that
 * has nothing open, which seals as it did.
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
 * What this does not stop yet: a quest that a session closes by id
 * without having it loaded, as another session's sweep does.
 *
 * A quest a session asked for seals as it did, as does any quest
 * where nothing shows the session's rows to the person: a row nobody
 * reads would hold a quest open for good. The session is told of a
 * pick through the load that hears rows (extensions/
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
import {
	dropWanted,
	leftOnItsRow,
	noteWanted,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { ASKER, askerSaid } from "../../../lib/internal/quest/fields/asker.ts";
import { noPersonHere } from "../../../lib/internal/session/no-person.ts";
import { personSpokeIn } from "../../../lib/internal/session/person-behind.ts";
import { wantsShown } from "../../../lib/internal/session/wants.ts";
import { FROM_PERSON, questAddress } from "../../../lib/mesh/address.ts";
import { builtFromAt } from "../../../lib/mesh/built-from.ts";
import { hostedChange } from "../../../lib/mesh/looks/own-asked.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import {
	askOpenLeft,
	openLeftHeldOn,
	openLeftSince,
} from "../../../lib/mesh/looks/own-open.ts";
import { trunkHeldDir } from "../../../lib/mesh/looks/trunk-held.ts";
import {
	notOnSaid,
	type Undelivered,
	undeliveredAsked,
	unreadSaid,
} from "../../../lib/mesh/looks/undelivered.ts";
import { openOnQuest, questsListed } from "../../../lib/mesh/open-on-quest.ts";
import { waitingFolder } from "../../../lib/mesh/waiting.ts";
import { count } from "../../../lib/ui/count.ts";
import { logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { type QuestResult, type QuestToolParams, refuse } from "./shared.ts";

/** How long one ask of the changes' host may take as a quest concludes. */
const HOST_PATIENCE_MS = 15_000;

/** What the answer that keeps a quest open is called on its row. */
const KEEP_IT_OPEN = "Keep It Open";

/** Parts said as one phrase: one, one and another, or a list. */
const SAID_TOGETHER = new Intl.ListFormat("en", { type: "conjunction" });

/**
 * What a quest made now in `session`, whose loaded quest is `loaded`,
 * says of who asked for it: the person, where a line of theirs
 * stands in its log; else the quest the session is on, by its
 * address, since a session at work on one makes another for that
 * work. Nothing where neither says, which is read as the person's:
 * unsure is theirs.
 */
export function askerAtBirth(
	session: ExtensionContext,
	loaded: string | null | undefined,
): Readonly<Record<string, string>> {
	if (personSpokeIn(logOf(session))) return { [ASKER]: FROM_PERSON };
	return loaded ? { [ASKER]: questAddress(loaded) } : {};
}

/**
 * Whether the person asked for the quest `id` under `questsRoot`: by
 * what it says of its asker, else by what the nearest quest above it
 * says. One that says nothing, with nothing above it that does, is
 * theirs, as is one that can't be read.
 */
function askedByPerson(questsRoot: string, id: string): boolean {
	const said = askerSaid(discoverQuests(questsRoot).index, id);
	return said === undefined || said === FROM_PERSON;
}

/**
 * What stands open on the loaded quest, a phrase each, said to
 * `whom` it waits on: none where nothing does. What it merged that
 * is `undelivered` is said by the machine it is not on, and the
 * changes it proposed by what was read of each on its host since
 * `askedAt`, when their hosts were asked: read here, as the rest is,
 * so a change proposed since that ask holds too.
 */
function openOn(
	state: QuestState,
	quest: string,
	whom: string,
	undelivered: Undelivered | undefined,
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
		undelivered,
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
		open.push("a folder of quests that can't be read");
	} else if (liveChildren > 0) {
		open.push(`${count(liveChildren, "child quest")} still live`);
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
	open.push(...notOnSaid(undelivered?.notOn ?? []));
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
	return undeliveredAsked(ownChangesBeside(stateDir("looks")), state.questId, {
		trunkHeld: trunkHeldDir(),
		built: () => builtFromAt(),
		gh: async (args) =>
			(
				await pi.exec("gh", [...args], {
					timeout: HOST_PATIENCE_MS,
					...(signal ? { signal } : {}),
				})
			).stdout,
		now: Date.now(),
	});
}

/**
 * The answer `result` of a conclude that went on, with what of the
 * quest is `undelivered` said after it: the changes it merged that
 * are not on a machine of the person's, where it concluded all the
 * same (a session's own quest, or theirs on their yes), and those
 * nothing could be held against. A refusal is answered as it was.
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
					`It concluded with ${SAID_TOGETHER.format(notOn)}: merged, not delivered.`,
				]
			: []),
		...[unreadSaid(undelivered.unread)].filter((line) => line !== undefined),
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
 * open, where the quest is a session's, where their yes stands, and
 * where nothing shows the session's rows to them. What the quest
 * merged that is `undelivered` is open with the rest, where the
 * caller asked ({@link undeliveredAtSeal}), and the changes it
 * proposed are open as their hosts said since `askedAt`, when the
 * caller asked them ({@link changesAskedAtSeal}); with none, nobody
 * asked, and each that may be open holds as one not answered for.
 */
export function sealHeld(
	state: QuestState,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
	undelivered?: Undelivered,
	askedAt?: number,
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
	const key = `seal:${action}:${quest}`;
	const other = `seal:${action === "conclude" ? "retire" : "conclude"}:${quest}`;
	const open = (whom: string) =>
		action === "conclude"
			? openOn(state, quest, whom, undelivered, askedAt)
			: [];
	if (action === "conclude" && open("the person").length === 0) {
		// Nothing is open any more, so a row raised while something was
		// goes, a retire's with it: the quest concludes on no word of
		// theirs, and no row is left standing over a quest that is closed.
		dropWanted(session, key);
		dropWanted(session, other);
		return undefined;
	}
	if (noPersonHere() || !wantsShown()) return undefined;
	if (!askedByPerson(state.questsRoot, quest)) return undefined;
	if (yesTo(session, key, Date.now()) !== undefined) {
		// Their yes closes it, so the other act's row goes too.
		dropWanted(session, other);
		return undefined;
	}
	// A record that is not whole refuses the conclude by itself, and
	// says what to put right: no row is raised for a call that can't go.
	if (
		action === "conclude" &&
		!isRecordSound(auditQuestRecord(state.questDir))
	) {
		return undefined;
	}
	const named = state.questTitle ? `the quest ${state.questTitle}` : quest;
	const with_ = (whom: string) => SAID_TOGETHER.format(open(whom));
	// Asked before their leaving is read: an act they left is asked anew
	// once it has waited half a day, so a quest is not kept from closing
	// for the life of the session by one answer.
	const fresh = noteWanted(
		session,
		key,
		action === "conclude"
			? `concluding ${named}, with ${with_("you")}`
			: `retiring ${named}: ${reason}`,
		Date.now(),
		{
			yes: action === "conclude" ? "Conclude It" : "Retire It",
			leave: KEEP_IT_OPEN,
			since: "you asked for this quest",
			typed: session.hasUI === true,
		},
	);
	if (!fresh && leftOnItsRow(session, key)) {
		return refuse(
			`The person answered "${KEEP_IT_OPEN}" on the row that held this, so ${named} stays open: don't ${action} it or ask them another way, and carry on with its work.${action === "conclude" ? " Once nothing of it is open it concludes on no word of theirs." : ""}`,
		);
	}
	const held = `The ${action} is held on a row in their launcher, and you are told their answer at once: on their yes, ${action} by the same call. Don't ask them another way.`;
	return refuse(
		action === "conclude"
			? `The person asked for ${named}, and it has ${with_("the person")}, so this session's word alone doesn't conclude it. ${held} Or close what is open and conclude again, which needs no word of theirs.`
			: `The person asked for ${named}, so this session's word alone doesn't retire it. ${held}`,
	);
}
