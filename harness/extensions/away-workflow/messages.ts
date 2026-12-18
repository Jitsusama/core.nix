/**
 * What away mode says, in one place so the wording can be read whole.
 *
 * Everything here is said by the harness as itself, never in the
 * person's voice, and refers to them as "the user".
 */

import { type StandingAsk, titleSaid } from "../../lib/guardian/unanswered.ts";
import type { HeldAct, TakenBack } from "../../lib/guardian/wanted.ts";
import type { HeldCall, Return } from "../../lib/internal/away/state.ts";
import type { LandingWithdrawSaid } from "../../lib/internal/session/landing-withdrawn.ts";

/**
 * What the model is told of a held call it asked to take back: that it
 * waits on the person no longer, or, where none went by the number,
 * which are still held and which panels are `asked` of them now.
 */
export function takenBackSaid(
	id: number,
	taken: HeldCall | undefined,
	held: readonly HeldCall[],
	asked: readonly StandingAsk[] = [],
): string {
	if (!taken) {
		const still =
			held.length > 0 ? `Held: ${callsSaid(held)}.` : "Nothing is held.";
		return `⊘ No held call goes by #${id}. ${still}${panelsSaid(asked)}`;
	}
	return `Took back #${taken.id} (${titleSaid(taken.title)}): it waits on the user no longer, and the call was not made. They are still told of it when they are back.`;
}

/**
 * The approval panels standing in the session, each by its place and
 * its title, and how one is taken back; nothing where none stands.
 */
const panelsSaid = (asked: readonly StandingAsk[]): string =>
	asked.length > 0
		? ` Asked of them on a panel now, each taken back by its title or by its number here where no held call goes by it: ${asked.map((one, at) => `#${at + 1} (${titleSaid(one.title)})`).join(", ")}.`
		: "";

/**
 * What the model is told of an approval panel standing in its session
 * that it took back: the panel is down, its row gone and its call
 * refused.
 */
export function panelTakenBackSaid(taken: StandingAsk): string {
	return `Took back the panel that asked the user (${titleSaid(taken.title)}): it is down and its row leaves their list, so nothing asks them for it. The call that asked was refused and not made. If it is wanted again, make the call again and they are asked anew.`;
}

/** The held calls of an absence, each by its number, as a list says them. */
const callsSaid = (held: readonly HeldCall[]): string =>
	held.map((one) => `#${one.id} (${titleSaid(one.title)})`).join(", ");

/**
 * What the model is told of an act held for the person's word that it
 * asked to take back by `name`: that its row is gone and the act
 * stays undone and unasked; that they left it, where they did, and
 * nothing changed; or, where none went by the name, what is `held`,
 * which `calls` an absence holds, since those go by number, and
 * which panels are `asked` of them now. One whose file still holds
 * it is said so: a start would raise it again.
 */
export function actTakenBackSaid(
	name: string,
	taken: TakenBack | undefined,
	held: readonly HeldAct[],
	calls: readonly HeldCall[],
	asked: readonly StandingAsk[] = [],
): string {
	if (!taken) {
		const acts = held.filter((one) => !one.left);
		const still =
			acts.length > 0
				? `Held for their word: ${acts.map((one) => `"${one.key}" (${one.what})`).join(", ")}.`
				: "Nothing is held for their word.";
		const numbered =
			calls.length > 0
				? ` Calls held while they are away go by number: ${callsSaid(calls)}.`
				: "";
		return `⊘ Nothing this session holds for the user's word goes by "${name}", and nothing was changed. ${still}${numbered}${panelsSaid(asked)}`;
	}
	if (taken.left) {
		return `⊘ The user left ${taken.what} undone on its row: no row stands, nothing asks them and nothing was changed. Don't try it again or ask them another way.`;
	}
	const gone = taken.kept
		? "so nothing asks the user for it, but this session's file of rows could not be rewritten, so a start of the session may raise it again: take it back again then"
		: "so nothing asks the user for it, and no start of this session raises it again";
	return `Took back "${taken.key}" (${taken.what}): its row is gone, ${gone}. It was not done and nothing was closed: it stays undone and unasked. If it is wanted again, make the call again and they are asked anew.`;
}

/** How a `withdraw` opens that names a landing: its ref follows. */
export const LANDING_NAME = "landing:";

/**
 * What the model is told of a landing it asked back by `ref`, given
 * what its session's peer `said`: that it is taken back and what that
 * means; that it was before; that it is the person's record, and
 * stays; or, where the session said none by that ref, what it can
 * take back, since another session's is out of its reach. Nothing
 * said means nobody keeps its landings yet.
 */
export function landingTakenBackSaid(
	ref: string,
	said: LandingWithdrawSaid | undefined,
): string {
	if (said === undefined) {
		return "⊘ No landing of this session's is in reach: nothing that keeps its presence answered, as before its peer on the mesh is made. Nothing was changed.";
	}
	const { took } = said;
	if (took.how === "none") {
		const holds =
			said.holds.length > 0
				? `It can take back: ${said.holds.map((one) => `"${LANDING_NAME}${one.ref}" (${one.what})`).join(", ")}.`
				: "It holds no landing it can take back.";
		return `⊘ No landing this session said goes by "${ref}", and nothing was changed. Only its own landings are in reach: another session's is that session's to take back. ${holds}`;
	}
	const named = `landing "${took.landing.ref}" (${took.landing.what})`;
	if (took.how === "theirs") {
		const record = took.landing.approval
			? "a review this session approved"
			: "what this session posted on a change";
		return `⊘ The ${named} is the user's record of ${record} in their name, which no session takes back: it stays as it is, and nothing was changed.`;
	}
	if (took.how === "already") {
		return `The ${named} was taken back already, at ${took.mark.withdrawn}: nothing was changed.`;
	}
	return `Took back the ${named}: this session's presence says it withdrawn from now on, so it leaves the user's list of what landed wherever their machine reads that. Nothing is marked read, nothing is undone or closed and the user is asked nothing: what landed stays landed, and the landing stays in this session's record. Nothing puts it back on their list; if it lands again it is said anew.`;
}

/** What the model is told when a take-back is asked beside something else. */
export const TAKE_BACK_ALONE =
	"⊘ withdraw takes back one thing held and does nothing else: call away with withdraw alone, then again for the rest. Nothing was changed.";

/** Said on a room where the person's leave is said for their own machine. */
const SAID_HOME =
	"It says so for the user's own machine to take up within about a minute, which the other sessions follow.";

/** What the model is told when an absence starts. */
export function awayNow(
	goal: string | undefined,
	already: boolean,
	alone = false,
	crossed = false,
): string {
	const alones = crossed
		? `Away mode is on in this session. ${SAID_HOME}`
		: "Away mode is on, in this session alone: the others here follow the user's own machine.";
	const on = alone
		? alones
		: "Away mode is on, for every session on this machine.";
	const was = crossed
		? `Away mode was already on. ${SAID_HOME}`
		: "Away mode was already on.";
	return [
		already ? was : on,
		goal ? `Goal: ${goal}` : "",
		"Until the user is back, nothing waits on them: a blocking approval is held for their return instead of opening a panel (nothing is sent), and ask takes your recommendation.",
		"Keep working towards the goal. End a run only with a last line starting `Done:` when it is met, `Blocked:` naming what needs the user, or `Waiting:` naming the peer, job, merge or machine everything left waits on when nothing needs the user (a time only as the bound of such a wait, or one the user passed in), once nothing within your reach is left; any other ending is sent back to you.",
		"While a `Blocked:` of yours stands on their list, a reply to a peer or to background work may end unmarked: it leaves the block standing and is not sent back.",
		"Make reversible choices yourself and say what you chose. Do not look for a way round a held gate. A line the user types ends away mode in this session alone; when they say they are back, call away with back set.",
	]
		.filter(Boolean)
		.join("\n");
}

/**
 * How the person came back: in this session alone, by saying so to the
 * whole machine, or in another window; or `unsaid`, where they never
 * left and the session went away by itself; or `home`, where a call
 * nobody's line began sent a room's seat away and their own machine
 * says they are here.
 */
export type ReturnHow =
	| "alone"
	| "everywhere"
	| "elsewhere"
	| "unsaid"
	| "home";

const OPENINGS: Record<ReturnHow, (since: string) => string> = {
	alone: (since) =>
		`The user is back in this session; away mode has ended here (it began ${since}). Every other session stays away until they run /away off or say they are back, when you call away with back. Deal with what they said first.`,
	everywhere: (since) =>
		`The user is back; away mode has ended (it began ${since}). Deal with what they said first.`,
	elsewhere: (since) =>
		`The user is back at the machine (they said so in another window); away mode has ended here too (it began ${since}).`,
	unsaid: (since) =>
		`Away mode has ended here (it began ${since}): this session went away by itself as it started, because of the machine it runs on, and the user never said they left. What needs them is asked of them again.`,
	home: (since) =>
		`Away mode has ended here (it began ${since}): a call began it in a run no line of the user's began or joined, and their own machine says they are here. They typed nothing in this session. What needs them is asked of them again.`,
};

/** What the model is told when it passes on that the person is back. */
export const BACK_EVERYWHERE =
	"Away mode has ended on every session on this machine. Deal with what the user said first.";

/** Said when this session's word reached no other: no window, or no write. */
export const BACK_HERE_ONLY =
	"Away mode has ended in this session, but the others on this machine couldn't be told. Deal with what the user said first.";

/** Said on a room, whose seats hear of it from the person's own machine. */
export const BACK_THIS_SEAT =
	"Away mode has ended in this session, and the user's own machine is told they are back, which it takes up within about a minute where they left it; each other session follows that machine. Deal with what the user said first.";

/** Said on a room where no line or command of theirs was behind the word. */
export const BACK_SEAT_ALONE =
	"Away mode has ended in this session. No other was told: each session on this machine follows the user's own machine. Deal with what the user said first.";

/**
 * Said on a room where the model passes on a return the person never
 * typed there, of an absence a call began in a run no line of theirs
 * was in, and their own machine marks them here. That mark says only
 * that they never said there that they left, which is enough to end
 * an absence nobody said, and not one of their own.
 */
export const BACK_AS_HOME =
	"Away mode has ended in this session: a call began it in a run no line of the user's began or joined, they typed nothing here since, and their own machine says they are here, which this session agrees with. No other was told: each session on this machine follows the user's own machine.";

/**
 * Said on a room where the model passes on a return to a seat that is
 * not away and that the person hasn't typed in since it came back.
 */
export const BACK_SEAT_NOT_AWAY =
	"This session is not away, so nothing was ended and no other was told: each session on this machine follows the user's own machine.";

/**
 * Said on a room where the model passes on a return the person never
 * typed there, of an absence a call began in a run no line of theirs
 * was in, and their own machine doesn't mark them here, with what the
 * seat's node said of the mark: `away`, null where it holds none,
 * undefined where it gave no word that reads, asked or not. The
 * absence is kept since a call held for them would else wait on
 * someone who is not there. It invites no second call: the model
 * says they are back when they say so, and not to learn the mark.
 */
export function backUntypedOnRoom(home: "away" | null | undefined): string {
	let why = "this machine's node gave no word of what their own machine says";
	if (home === "away") why = "their own machine says they left";
	if (home === null) {
		why = "this machine's node holds no word from the user's own machine";
	}
	return `Away mode stays on: the user has typed nothing in this session since they left, and ${why}, so their return can't be taken from here. It ends with a line they type here or /away off, or by itself once their own machine says, after this, that they are here.`;
}

/**
 * Said when the model passes on a return the person never typed here:
 * a line it read elsewhere is no one's word that they are back.
 */
export const BACK_UNTYPED =
	"Away mode stays on: the user has typed nothing in this session since they left, so their return can't be taken from here. Only a line they type, or /away off, ends it.";

/**
 * Said when the machine's word can't be read: it may hold an absence
 * begun after any line typed here, which saying they are back would end.
 */
export function backUnread(path: string): string {
	return `The machine's away word at ${path} can't be read, so whether any session is still away can't be told, and none was told the user is back. A line the user types ends away mode in the session it is typed in. /away off tries to rewrite the word; if it can't, what is at that path has to be removed, then /away off run again, or the others stay away.`;
}

/** Said in the void when a bare /away can't tell whether the machine is away. */
export function voidUnread(path: string): string {
	return `The machine's away word at ${path} can't be read, so whether the others are away can't be told, and nothing was changed. To end the absence, run /away off; if it can't rewrite the word, remove what is at that path and run /away off again. To leave instead, do the same, then run /away.`;
}

/** Said in the void, which stays at hand while the rest of the machine is away. */
export const VOID_AWAY =
	"Every other session on this machine is now away. This one, the void, stays at hand to talk, and away mode never holds anything here.";

/** Said in the void when its word reached no other session. */
export const VOID_UNTOLD =
	"Away mode is not on: the other sessions on this machine couldn't be told. This one, the void, stays at hand either way.";

/**
 * What the model is told once the person is back: what was held and
 * what was decided for them. Undefined when nothing waited.
 *
 * `elsewhere` is for a session that learns of the return because the
 * person said they are back in another window: they said nothing here,
 * so there is nothing of theirs to deal with first.
 */
export function returnMessage(
	back: Return,
	how: ReturnHow = "everywhere",
): string | undefined {
	const nothingWaited = back.held.length === 0 && back.decided.length === 0;
	// Here alone, the model must know the rest of the machine is still away.
	if (nothingWaited && how !== "alone") return undefined;
	const lines = [OPENINGS[how](back.since)];
	if (back.held.length > 0) {
		lines.push(
			"",
			"Held while they were away, and not sent:",
			...back.held.map((call) => `- #${call.id} ${call.title} (${call.guard})`),
			"Nothing here is approved. If one is still wanted, make the call again and they will be asked in its own panel.",
		);
	}
	if (back.decided.length > 0) {
		lines.push(
			"",
			"Decided without them:",
			...back.decided.map(
				(d) =>
					`- ${d.question} → ${d.answer} (${d.by === "recommendation" ? "your recommendation" : "your call"})`,
			),
			"Tell them about any of these that they would want to revisit.",
		);
	}
	return lines.join("\n");
}

/**
 * Departures said in the first person and in the present, so a pasted
 * log saying "while I was sleeping" does not read as one.
 */
const DEPARTURES = [
	/\bi(?:'m| am)\s+(?:going|heading|off)\s+(?:to\s+)?(?:bed|sleep|out|offline|away|home)\b/i,
	/\b(?:going|heading|off)\s+to\s+(?:bed|sleep)\b/i,
	/\bi(?:'ll| will)\s+be\s+(?:away|out|gone|offline|afk|back)\b/i,
	/\bwhile\s+i(?:'m| am)\s+(?:away|out|gone|asleep|sleeping|offline)\b/i,
	/\b(?:work|keep\s+(?:going|working))\s+(?:unattended|overnight)\b/i,
	/\b(?:afk|brb)\b/i,
];

/** Whether a typed message reads like the person saying they are leaving. */
export function readsLikeDeparture(text: string): boolean {
	return DEPARTURES.some((pattern) => pattern.test(text));
}

/**
 * The hint added to a turn whose message reads like a departure. The
 * harness does not decide; the model reads the message in context.
 */
export const DEPARTURE_HINT =
	"Harness note: the user's message may say they are leaving. If they are saying so now, call away with their goal in their words before carrying on. If they are quoting, pasting or describing something, ignore this note.";
