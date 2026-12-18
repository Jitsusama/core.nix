/**
 * Whether the person wrote in a session on a hypha, as it closes.
 *
 * A hypha whose record names nobody is held as the person's only by
 * a line of their own in a log of its sessions
 * (../verbs/seal-asked.ts). This is that reading, for the session
 * that closes the hypha: its own log first, which pi holds, and then
 * the logs of the sessions the hypha's record lists
 * (lib/internal/quest/sessions/wrote-in-another.ts). A hypha a cell
 * asked for is held by less: by the newest line they typed in the
 * closing session only where it has no finished reply, and by the
 * newest in another session's log the same way, answered or more
 * than an answer making no difference; its first such hold, and its
 * first for a split its node names no cell for, is written in the
 * hypha's Journey in the line a session's own end is counted by
 * (lib/mesh/told-theirs.ts). A line that
 * only answered what its session asked them is no such line
 * (lib/internal/quest/sessions/only-answered.ts): each one left out
 * is written in the hypha's Journey as it closes, by its session and
 * the second it was written, never its words, so a close they never
 * saw can be told from one they answered.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { journeyLinesHolding } from "../../../lib/internal/quest/documents/journey.ts";
import {
	type LeftOut,
	newerAsk,
	readForClose,
	wroteBy,
} from "../../../lib/internal/quest/sessions/only-answered.ts";
import {
	unansweredInAnother,
	type WroteInAnother,
	wroteInAnother,
} from "../../../lib/internal/quest/sessions/wrote-in-another.ts";
import { newestLineUnanswered } from "../../../lib/internal/session/line-unanswered.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { questAddress, sessionAddress } from "../../../lib/mesh/address.ts";
import { heldCounted } from "../../../lib/mesh/told-theirs.ts";
import type { Whose } from "../../../lib/mesh/whose-work.ts";
import { appendJourneyEntry, logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { currentSessionId } from "../verbs/shared.ts";
import {
	HELD_AS_THEIRS,
	type HeldAsTheirs,
	heldByLine,
	maybeTheirs,
	stampOf,
	unansweredIn,
} from "./held-as-theirs.ts";

/** A line left out as an answer, and the session whose log holds it. */
type LeftOutIn = LeftOut & { readonly session: string };

/** The lines left out at the last reading of each hypha, by its id. */
const LEFT_OUT = new Map<string, readonly LeftOutIn[]>();

/**
 * The machines that list a session of each hypha whose log this
 * machine lacked at its last reading, and whose word of it was not
 * believed: where the close is asked next, by the hypha's id.
 */
const ASK_ON = new Map<string, readonly string[]>();

/**
 * What the session that would `action` the hypha `quest`, said as
 * `named`, is told where it stays open over a log this machine can't
 * read: with the machines to ask the close on, as its last reading
 * found them, each once and in order; none where every session it
 * could not read is listed by no machine it can name.
 */
export function staysUnread(
	quest: string,
	named: string,
	action: "conclude" | "retire",
): string {
	const machines = [...new Set(ASK_ON.get(quest) ?? [])].sort();
	return maybeTheirs(named, action, machines);
}

/** The most lines left out that one Journey entry names. */
const MOST_NAMED = 8;

/** What a line left out was, as the Journey says it. */
const SAID_AS = {
	pick: "a pick from their look list",
	yes: "a plain yes to what it asked",
	no: "a plain no to what it asked",
} as const;

/**
 * How the hypha `quest` is the person's by what they wrote, as
 * `session` closes it: `wrote`, where a line of their own stands in
 * its log, or in the log of another session on the hypha; that they
 * wrote only words after a session asked them something; `unread`,
 * where one of those sessions has no log this machine can read, which
 * may hold one. Nothing where every session on it can be read and
 * none holds a line of theirs. The other sessions' logs are read
 * only where its own holds none. Where `onIt` is false the session
 * is none of the hypha's own, as one that closes it by id is
 * (./held-by-id.ts): its log is then no log of the hypha's
 * and is read only where the hypha's record lists it, with the rest.
 */
function wroteOnHypha(
	state: QuestState,
	quest: string,
	session: ExtensionContext,
	onIt: boolean,
): WroteInAnother | undefined {
	const here = currentSessionId(session, undefined);
	const left: LeftOutIn[] = [];
	LEFT_OUT.set(quest, left);
	ASK_ON.delete(quest);
	const own = onIt ? readForClose(logOf(session)) : undefined;
	left.push(
		...(own?.leftOut ?? []).map((line) => ({
			...line,
			session: here ?? "this one",
		})),
	);
	const mine = own ? wroteBy(own, (log) => personWroteIn(log)) : undefined;
	if (mine === "wrote" || !state.questDir) return mine;
	const rest = wroteInAnother(
		state.questDir,
		listedOn(state, quest),
		onIt ? here : undefined,
		(id, lines) =>
			left.push(...lines.map((line) => ({ ...line, session: id }))),
	);
	if (mine === undefined || rest === "wrote") return rest;
	return typeof rest === "object" ? newerAsk(mine, rest) : mine;
}

/** The sessions the record of the hypha `quest` lists, as this machine reads it. */
function listedOn(state: QuestState, quest: string) {
	const { index } = discoverQuests(state.questsRoot);
	return index.quests.get(quest)?.doc.frontMatter.sessions ?? [];
}

/**
 * Why the hypha `quest` is held as the person's by what they wrote,
 * as {@link wroteOnHypha} reads it for `session`, or nothing.
 */
export function heldByWriting(
	state: QuestState,
	quest: string,
	session: ExtensionContext,
	onIt: boolean,
): HeldAsTheirs | undefined {
	return heldByLine(wroteOnHypha(state, quest, session, onIt));
}

/**
 * Why the hypha `quest`, which a cell asked for, is held as the
 * person's all the same, as `session` closes it: the newest line
 * they typed in that session has no finished reply, where `onIt`
 * says the session is the hypha's own. A line of theirs there that
 * has one holds nothing: it is delivered, and the work is its
 * asker's. The other sessions on the hypha are read the same way,
 * each by the newest line they typed in it, and one so held is named
 * by its address; one whose log this machine can't read is read by
 * the word the machine that keeps it says beside the README
 * (lib/internal/quest/sessions/lines-said.ts), and where none is
 * believed it may hold such a line, and is said as unread, with the
 * machines to ask kept for the refusal ({@link staysUnread}).
 */
export function heldByUnanswered(
	state: QuestState,
	quest: string,
	session: ExtensionContext,
	onIt: boolean,
): HeldAsTheirs | undefined {
	if (onIt && newestLineUnanswered(logOf(session))) {
		return HELD_AS_THEIRS.unanswered;
	}
	// No line is left out as an answer here: none is read for what it said.
	LEFT_OUT.delete(quest);
	ASK_ON.delete(quest);
	if (!state.questDir) return undefined;
	const rest = unansweredInAnother(
		state.questDir,
		listedOn(state, quest),
		onIt ? currentSessionId(session, undefined) : undefined,
		(machines) =>
			ASK_ON.set(quest, [...(ASK_ON.get(quest) ?? []), ...machines]),
	);
	if (rest === undefined || rest === "unread") return heldByLine(rest);
	return unansweredIn(sessionAddress(rest.session));
}

/**
 * Write in the Journey of the hypha `quest`, which `state` has loaded
 * and whose close is held, the one line the count of such holds
 * reads, where `judged` says a cell asked for its work and it is held
 * for the person all the same: by the newest line they typed in a
 * session of it, which has no finished reply, or by a split its node
 * names no cell for. Once a hold: nothing where its Journey holds the line
 * already, as from an earlier call or its session's own end.
 */
export function journalHeld(
	state: QuestState,
	quest: string,
	judged: Whose<HeldAsTheirs>,
): void {
	if (judged.whose !== "person" || !state.questDir) return;
	const line = judged.by === "unanswered";
	if (!line && judged.by !== "start") return;
	const counted = heldCounted(
		questAddress(quest),
		line ? "line" : "start",
		state.questTitle ?? undefined,
	);
	const holds = (kept: string) => kept.includes(counted);
	if (journeyLinesHolding(state.questDir, holds).length > 0) return;
	appendJourneyEntry(state, counted);
}

/**
 * Write in the Journey of the hypha `quest`, which `state` has loaded
 * and which closes on its session's word, each line of the person's
 * its last reading left out as an answer.
 */
export function journalLeftOut(state: QuestState, quest: string): void {
	const left = LEFT_OUT.get(quest) ?? [];
	LEFT_OUT.delete(quest);
	if (left.length === 0) return;
	const named = left
		.slice(0, MOST_NAMED)
		.map(
			(line) =>
				`${SAID_AS[line.as]} in session ${line.session}, ${stampOf(line.at)}`,
		);
	const more = left.length - named.length;
	appendJourneyEntry(
		state,
		`Closed on its session's word with ${left.length} of the person's lines left out as answers to what a session asked: ${named.join("; ")}${more > 0 ? `; and ${more} more` : ""}.`,
	);
}
