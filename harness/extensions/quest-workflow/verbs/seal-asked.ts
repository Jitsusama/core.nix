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
 * What this does not stop yet. Open is counted from the quest's own
 * record, and none of what it counts is delivery: a quest whose plan
 * is checked and whose changes are merged, with nothing of it on a
 * machine of theirs, still concludes on no word of theirs. Nor is a
 * quest held that a session closes by id without having it loaded,
 * as another session's sweep does.
 *
 * A quest a session asked for seals as it did, as does any quest
 * where nothing shows the session's rows to the person: a row nobody
 * reads would hold a quest open for good. The session is told of a
 * pick through the load that hears rows (extensions/
 * review-integration), which this package always loads beside this
 * one.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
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
import { isSealedStatus } from "../../../lib/internal/quest/status.ts";
import { noPersonHere } from "../../../lib/internal/session/no-person.ts";
import { personSpokeIn } from "../../../lib/internal/session/person-behind.ts";
import { wantsShown } from "../../../lib/internal/session/wants.ts";
import { FROM_PERSON, questAddress } from "../../../lib/mesh/address.ts";
import { ownChangesBeside } from "../../../lib/mesh/looks/own-changes.ts";
import { openLeftCount } from "../../../lib/mesh/looks/own-open.ts";
import { waitingFolder, waitingOf } from "../../../lib/mesh/waiting.ts";
import type { QuestFrontMatter } from "../../../lib/quest/index.ts";
import { count } from "../../../lib/ui/count.ts";
import { logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { primaryPlanDrift } from "./seal.ts";
import { type QuestResult, type QuestToolParams, refuse } from "./shared.ts";

/** The key a quest's front matter says who asked for it under. */
const ASKER = "asker";

/** How many quests above one are read for who asked, at most. */
const MOST_ABOVE = 16;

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
	const { index } = discoverQuests(questsRoot);
	let at: string | null = id;
	for (let above = 0; at !== null && above < MOST_ABOVE; above += 1) {
		const said: QuestFrontMatter | undefined =
			index.quests.get(at)?.doc.frontMatter;
		if (said === undefined) return true;
		const asker = said._extra?.[ASKER];
		if (typeof asker === "string" && asker !== "") {
			return asker === FROM_PERSON;
		}
		at = said.parent ?? null;
	}
	return true;
}

/**
 * What stands open on the loaded quest, a phrase each, said to
 * `whom` it waits on: none where nothing does.
 */
function openOn(state: QuestState, quest: string, whom: string): string[] {
	const open: string[] = [];
	const drift = primaryPlanDrift(state);
	if (drift) {
		open.push(
			`${count(drift.total - drift.done, "item")} of its plan unchecked`,
		);
	}
	const { index } = discoverQuests(state.questsRoot);
	const live = (index.children.get(quest) ?? []).filter((child) => {
		const status = index.quests.get(child)?.doc.frontMatter.status;
		return status !== undefined && !isSealedStatus(status);
	}).length;
	if (live > 0) open.push(`${count(live, "child quest")} still live`);
	const changes = openLeftCount(ownChangesBeside(stateDir("looks")), quest);
	if (changes === undefined) {
		open.push("a record of what it proposed that can't be read");
	} else if (changes > 0) {
		open.push(`${count(changes, "change")} it proposed that may be open`);
	}
	const waits = waitingOf(waitingFolder(), quest).length;
	if (waits > 0) open.push(`${count(waits, "thing")} waiting on ${whom}`);
	return open;
}

/**
 * Hold the conclude or retire `params` asks of the loaded quest for
 * the person's word, where it is theirs to give: answers the refusal
 * that says so, or nothing where the seal goes on as it would. It
 * goes on where the call names no id that is the loaded quest's (a
 * list that names it is a call that does), or names a document, where
 * the seal would refuse it anyway, where a conclude finds nothing
 * open, where the quest is a session's, where their yes stands, and
 * where nothing shows the session's rows to them.
 */
export function sealHeld(
	state: QuestState,
	session: ExtensionContext,
	action: "conclude" | "retire",
	params: QuestToolParams,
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
		action === "conclude" ? openOn(state, quest, whom) : [];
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
