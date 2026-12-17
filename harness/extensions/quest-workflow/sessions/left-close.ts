/**
 * What a close the person left is told, and the two roads their
 * word still has to it.
 *
 * A close held for their word that they left, on its row or by a
 * line that was no yes, raises no row when its session tries it
 * again (../verbs/seal-asked.ts). A ruling of 17 December keeps
 * that from being the end of it: their typing stops nothing, and
 * nothing of theirs closes without their say. So the refusal has
 * the session
 * tell them a yes as their next line closes it, and that line, where
 * a yes, takes it with no row. And where the session tries the close
 * inside a run a line of theirs began, the row they left is back
 * as it was, with no bell, for their press: one a line lowered, and
 * one they answered Keep It Open, which comes back a start's count
 * past the one they answered (lib/guardian/wanted.ts).
 *
 * Each such line of theirs is written whole in the hypha's Journey,
 * where the hour's count reads it: the judge of a yes is widened
 * from what they typed and it did not read, on a count and never on
 * a guess.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { saidSeal } from "../../../lib/core/quest/said.ts";
import {
	awaitTheirYes,
	backForTheirPress,
	type HeldRow,
	leftByTheirLine,
	saysItChanged,
	typedYes,
	yesToOtherWords,
} from "../../../lib/guardian/wanted.ts";
import { appendJourneyEntry } from "../lifecycle.ts";
import type { QuestState } from "../state.ts";
import { type QuestResult, refuse } from "../verbs/shared.ts";

/** What the answer that keeps a quest open is called on its row. */
export const KEEP_IT_OPEN = "Keep It Open";

/** How a Journey opens its line for a returned row asked anew, which is counted. */
const ASKED_ANEW =
	"Asked anew on its returned row, changed since he kept it open";

/** A line of theirs as one line of a Journey, whole. */
const whole = (line: string) => line.replace(/\s+/gu, " ").trim();

/**
 * Write in the Journey of the hypha `state` has loaded that its
 * close goes on by the yes `line` names, where they typed it.
 */
export function closeOnTypedYes(state: QuestState, line: string): void {
	const typed = typedYes(line);
	if (typed === undefined) return;
	appendJourneyEntry(state, `Closed on his typed yes: ${whole(typed)}`);
}

/**
 * Put the row of the close `key` back for their press, where they
 * left it, by a line or on its row, and the session tries it inside
 * a run a line of theirs began: answers what the session is told then, or nothing
 * where no row came back. `yes` is what the row's yes is called,
 * and `asked` what the close asks now: a row they left on its row
 * comes back saying that, and that it changed, where it did.
 */
export function backRefused(
	state: QuestState,
	session: ExtensionContext,
	key: string,
	action: "conclude" | "retire",
	named: string,
	yes: string,
	asked: { readonly what: string; readonly row: HeldRow },
): QuestResult | undefined {
	const line = backForTheirPress(session, key, asked);
	if (line === undefined) return undefined;
	appendJourneyEntry(
		state,
		`Back for his press after his line: ${whole(line)}`,
	);
	const changed = saysItChanged(session, key);
	if (changed) askedAnew(state, session, key, asked.row.asks ?? asked.what);
	const how = changed
		? `saying what the ${saidSeal(action)} asks now and that it changed since they answered`
		: "as it was";
	return refuse(
		`The person wrote in this session, so the row that held this is back in their launcher ${how}, with no bell, for their press. Tell them in one plain line that the entry is back and what each press does: "${yes}" ${saidSeal(action)}${action === "retire" ? "es" : "s"} ${named} and "${KEEP_IT_OPEN}" leaves it open. Don't ask them to type anything, and don't ${saidSeal(action)} it again: you are told their answer at once.`,
	);
}

/**
 * Write in the Journey of the hypha `state` has loaded that the row
 * of its close `key`, back after they left it, was asked anew for
 * asking another thing, `asks`, where its row says so.
 */
export function askedAnew(
	state: QuestState,
	session: ExtensionContext,
	key: string,
	asks: string,
): void {
	if (!saysItChanged(session, key)) return;
	appendJourneyEntry(state, `${ASKED_ANEW}: ${whole(asks)}`);
}

/**
 * Let go their yes to the close `key` where they gave it on a row
 * that came back and showed another thing than `asks`, what the
 * close asks now, and write so in the Journey of the hypha `state`
 * has loaded: the close is then as they left it.
 */
export function yesForWhatItShowed(
	state: QuestState,
	session: ExtensionContext,
	key: string,
	asks: string,
): void {
	if (!yesToOtherWords(session, key, asks)) return;
	appendJourneyEntry(
		state,
		"His yes on its returned row was to other words than the close asks now: not taken",
	);
}

/**
 * What the close `key` is told where they left it: that they wrote,
 * or answered on its row, and that the hypha stays open. The first
 * time, it is told to say so to them and that a yes as their next
 * line closes it, and that line is awaited.
 */
export function leftRefused(
	state: QuestState,
	session: ExtensionContext,
	key: string,
	action: "conclude" | "retire",
	named: string,
): QuestResult {
	const byLine = leftByTheirLine(session, key);
	const awaited = awaitTheirYes(session, key);
	if (byLine && awaited?.said !== undefined) {
		appendJourneyEntry(state, `Typed, not a yes: ${whole(awaited.said)}`);
	}
	const once =
		action === "conclude"
			? " Once nothing of it is open it autolyses on no word of theirs."
			: "";
	const next = awaited
		? " Tell them in one plain line that it stays open and that a yes as their next line here closes it. If their next line says yes, make this same call again: that yes is their word for it."
		: "";
	return refuse(
		byLine
			? `The person wrote in this session after the row that held this rose, and their line was not read as a yes, so ${named} stays open and this call raises no row for it. If their line asked this session to clear that row, it is cleared already: call nothing more for it. Don't ${saidSeal(action)} it or ask them another way, and carry on with its work.${once}${next}`
			: `The person answered "${KEEP_IT_OPEN}" on the row that held this, so ${named} stays open: don't ${saidSeal(action)} it or ask them another way, and carry on with its work.${once}${next}`,
	);
}
