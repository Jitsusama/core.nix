/**
 * Whether the person wrote in a session on a hypha, as it closes.
 *
 * A hypha a cell asked for is held as the person's where a line of
 * their own stands in a log of its sessions, and one whose record
 * names nobody is held only by such a line (../verbs/seal-asked.ts).
 * This is that reading, for the session that closes the hypha: its
 * own log first, which pi holds, and then the logs of the sessions
 * the hypha's record lists
 * (lib/internal/quest/sessions/wrote-in-another.ts). A line that
 * only answered what its session asked them is no such line
 * (lib/internal/quest/sessions/only-answered.ts): each one left out
 * is written in the hypha's Journey as it closes, by its session and
 * the second it was written, never its words, so a close they never
 * saw can be told from one they answered.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import {
	type LeftOut,
	newerAsk,
	readForClose,
	wroteBy,
} from "../../../lib/internal/quest/sessions/only-answered.ts";
import {
	type WroteInAnother,
	wroteInAnother,
} from "../../../lib/internal/quest/sessions/wrote-in-another.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { appendJourneyEntry, logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { currentSessionId } from "../verbs/shared.ts";
import { type HeldAsTheirs, heldByLine, stampOf } from "./held-as-theirs.ts";

/** A line left out as an answer, and the session whose log holds it. */
type LeftOutIn = LeftOut & { readonly session: string };

/** The lines left out at the last reading of each hypha, by its id. */
const LEFT_OUT = new Map<string, readonly LeftOutIn[]>();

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
	const own = onIt ? readForClose(logOf(session)) : undefined;
	left.push(
		...(own?.leftOut ?? []).map((line) => ({
			...line,
			session: here ?? "this one",
		})),
	);
	const mine = own ? wroteBy(own, (log) => personWroteIn(log)) : undefined;
	if (mine === "wrote" || !state.questDir) return mine;
	const listed =
		discoverQuests(state.questsRoot).index.quests.get(quest)?.doc.frontMatter
			.sessions ?? [];
	const others = wroteInAnother(
		state.questDir,
		listed,
		onIt ? here : undefined,
		(id, lines) =>
			left.push(...lines.map((line) => ({ ...line, session: id }))),
	);
	if (mine === undefined || others === "wrote") return others;
	return typeof others === "object" ? newerAsk(mine, others) : mine;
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
