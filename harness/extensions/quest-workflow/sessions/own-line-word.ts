/**
 * A session says its own word of the lines the person typed in it, as
 * the word changes, beside the README of each hypha that lists it.
 *
 * A close on a machine that lacks this session's log reads that word
 * in the log's place (lib/internal/quest/sessions/lines-said.ts), so
 * it has to be true whenever it is read. At a line of theirs it turns
 * `unanswered`, before the run that line begins; at a run's end it is
 * read from the log by the one judge of whether their newest line has
 * a finished reply (lib/internal/session/line-unanswered.ts), and a
 * session never typed to says `never`. Nothing is written while the
 * word stands, and the log is read only at the first run's end and
 * after a line of theirs: most runs end on nothing typed.
 *
 * It is said in every hypha on this machine that lists the session,
 * not only the one it extends now: a line typed to it while it
 * extends another hypha would else leave the word it said before
 * standing in the first. A text that only may be theirs turns the
 * word too, and the run's end puts it right.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { discoverQuests } from "../../../lib/internal/quest/discovery/discovery.ts";
import { sayLine } from "../../../lib/internal/quest/sessions/lines-said.ts";
import { currentInstanceId } from "../../../lib/internal/quest/sessions/process-liveness.ts";
import { isPersonsOwnText } from "../../../lib/internal/session/driven.ts";
import {
	type LineWord,
	lineWordOf,
} from "../../../lib/internal/session/line-unanswered.ts";
import { onTurnEnd } from "../../../lib/internal/session/turn-end.ts";
import { logOf } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { currentSessionId } from "../verbs/shared.ts";

/** What a process of a session last said, when it first said a word, and where. */
interface Own {
	readonly word: LineWord;
	readonly since: string;
	/** The hyphae it was said in, or found not to list the session, by folder. */
	readonly told: Set<string>;
}

/** What each process of a session last said, by the session and the process. */
const SAID = new Map<string, Own>();

/**
 * Says the word of the session `ctx` is of where it changed, or where
 * the hypha it extends now was not yet told: `typed` at a line of the
 * person's, and else what its log says, read only where nothing was
 * said yet or a line came since.
 */
export function sayOwnLineWord(
	state: QuestState,
	ctx: ExtensionContext,
	typed?: "unanswered",
): void {
	const session = currentSessionId(ctx, undefined);
	if (session === undefined) return;
	const instance = currentInstanceId(session);
	const before = SAID.get(`${session} ${instance}`);
	const here = state.questDir ?? undefined;
	const told = here === undefined || before?.told.has(here) === true;
	const stands = before !== undefined && before.word !== "unanswered";
	if (typed === undefined && stands && told) return;
	const word = typed ?? (stands ? before.word : lineWordOf(logOf(ctx)));
	if (before?.word === word && told) return;
	const since = before?.since ?? new Date().toISOString();
	const own = { word, since, told: new Set(here === undefined ? [] : [here]) };
	SAID.set(`${session} ${instance}`, own);
	for (const entry of discoverQuests(state.questsRoot).index.quests.values()) {
		if (entry.doc.frontMatter.sessions.some((one) => one.id === session)) {
			sayLine(entry.dir, { id: session, instance, word, since });
			own.told.add(entry.dir);
		}
	}
}

/** Keep the session's word of the person's lines said as it changes. */
export function keepOwnLineWord(pi: ExtensionAPI, state: QuestState): void {
	pi.on("input", async (event, ctx) => {
		if (isPersonsOwnText(event.text)) sayOwnLineWord(state, ctx, "unanswered");
	});
	onTurnEnd(pi, async (event, ctx) => {
		if (event.endsRun === true) sayOwnLineWord(state, ctx);
	});
}
