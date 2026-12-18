/**
 * Whether a reply that asks its person something has first settled
 * what was its own to settle, and what to tell it when nobody knows.
 *
 * Joel, 28 November 2026: "fuck asking me meaningless qusitions you
 * should be able to answer. we have a mycelium, use it to figure that
 * out"; 11 December: "i turst you to make a correct decision based on
 * data and careful thought. do that and you need no permission"; 14
 * December: "i have no clue, why are you asking me, figure it out."
 * From 9 to 16 December the sessions of his own machine put 172 asks
 * to him, 152 of them by a `Needs you:` line. By their own words 89
 * were a go for a step, a choice between ways or neither, which are
 * the kinds a session's own judgement most often settles; 18 the
 * session took back itself before he said a word, and 16 he could
 * not read. The rules a session reads already said which asks are
 * his. They are read once, as the session starts, and the ask is
 * written hours later with its own work in mind.
 *
 * So the first `Needs you:` line of an ask is not put to them: the
 * run is sent back once, with the line, what is theirs alone and
 * where a session looks before it asks (its records, the skills, the
 * network). The run that answers is never sent back, so an ask that
 * is theirs reaches them one run later, as that run writes it, and
 * no decision of theirs is made without them. A reply that says an
 * ask already standing is left alone, since it was weighed when it
 * was first said, and so is one that ends `Blocked:`, which says a
 * want of its own.
 *
 * Every ask is sent back, whatever it asks for. A reading of the
 * line for the kind of decision would guess, and of the 20 asks a
 * session could have settled that week 12 read, by their words, as
 * kinds that are his. One run on a warm cache is what a guess-free
 * rule costs an ask that was his all along.
 *
 * A reply that ended on an ask with another reply after it, before
 * the session settled, is weighed the same way and once: its line is
 * sent back saying it was a reply before the last that asked, and
 * where it was itself the answer to a send-back it goes on to them,
 * as of when that reply ended. Each such ask is said in the
 * session's log as it is judged ({@link EARLIER_ASK_ENTRY}), since
 * until 17 December 2026 nothing read one and no list showed the
 * loss. None is said in a session nobody reads, for a run stopped
 * while its person is away, or while a run that only named a job is
 * sent back (job-wait.ts), whose answer is judged with it. A reply
 * that ended `Blocked:` so is said in the same entry and is never
 * sent back: it is no ask to weigh.
 *
 * An ask written while its person is away is not weighed here: the
 * absence sends its run back (keep-going.ts) in words that name it,
 * and it is listed once the session rests on it, or told to a
 * session nobody reads. Where the absence ends first it is weighed
 * here after all, as an earlier reply's ask. The same entry says
 * each.
 *
 * Where an approval of the session's already stands on their list,
 * the send-back says so first, and since when. On 17 December 2026
 * a guarded call stood as an approval on his list and the session's
 * next reply asked only that he let that call through: sent back,
 * it said the line again, and one act reached him as a second row
 * and a second bell. A line that asks only that call is no second
 * ask, so its reply ends unmarked and says it waits on the approval;
 * one that asks something else is weighed as any ask is. The
 * session decides which it is, and where it is unsure it asks:
 * nothing silences a second ask by rule (VV0WMB, the same day).
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { rehearsed } from "../../lib/internal/session/rehearsal.ts";

/** The log entry that says an ask was sent back before it reached its person. */
export const SETTLE_FIRST_ENTRY = "away-settle-first";

/**
 * Say in the log through `pi` that the ask `asked` was sent back
 * before it reached its person: its line, and that its session was
 * started as a rehearsal where it was (`rehearsal: true`).
 */
export function sentBackSaid(
	pi: Pick<ExtensionAPI, "appendEntry">,
	asked: string | undefined,
): void {
	pi.appendEntry(SETTLE_FIRST_ENTRY, rehearsed({ asked }));
}

/** The most of an ask's line that is said back to its session. */
const MAX_ASKED = 400;

/** What the check remembers between runs. */
export interface SettleFirstMemory {
	/** Whether a run was sent back and the run answering it is under way. */
	sentBack: boolean;
}

/** Nothing sent back yet. */
export function freshSettleFirst(): SettleFirstMemory {
	return { sentBack: false };
}

/**
 * The log entry that says a settling held an earlier reply ended on
 * an ask while its last reply said nothing of it: its data is a
 * {@link CarriedAsk}, with `rehearsal: true` beside it where its
 * session was started as a rehearsal.
 */
export const EARLIER_ASK_ENTRY = "away-ask-carried";

/** An earlier reply's ask, and what became of it as its session settled. */
export interface CarriedAsk {
	/** The ask's line, or a `Blocked:` line whole, with its mark. */
	readonly asked: string;
	/** When the reply that asked ended, as an ISO time. */
	readonly endedAt: string;
	/**
	 * What was done with it: `raised` to its person, as of when its
	 * reply ended, by itself or under a look of that reply's that
	 * asks it; `stood` already on that line, so nothing was said
	 * anew; `sent-back` to be weighed as a first ask is; named in the
	 * send-back of the absence that judges a run while its person is
	 * `away`, to be raised once the session rests on it; or `told` to
	 * a session nobody reads, which can list nothing. One kept
	 * through an absence that ended before its session rested says
	 * so, for the count of asks made as they return:
	 * `weighed-at-return` for `sent-back`, `at-return` for `raised`,
	 * and `asked-at-return` where the run that answered the
	 * send-back ended on an ask, with that ask's line and end.
	 */
	readonly did:
		| "raised"
		| "stood"
		| "sent-back"
		| "away"
		| "told"
		| "weighed-at-return"
		| "asked-at-return"
		| "at-return";
}

/**
 * What the log says of an earlier reply's ask, by its `fate`: one
 * `judged` was raised, or stood already on its line. One `absent`,
 * kept through an absence that has ended, says it was their return's.
 */
export function carriedAsk(
	ask: { asked: string; endedAt: number; stood: boolean; absent?: true },
	fate: "judged" | "sent-back" | "away" | "told" | "asked-at-return",
): CarriedAsk {
	const raised = ask.absent ? "at-return" : "raised";
	const judged = ask.stood ? "stood" : raised;
	const back = ask.absent ? "weighed-at-return" : "sent-back";
	const said = fate === "sent-back" ? back : fate;
	return {
		asked: ask.asked,
		endedAt: new Date(ask.endedAt).toISOString(),
		did: said === "judged" ? judged : said,
	};
}

/**
 * Which reply asked, as a send-back opens: the last, or an earlier
 * one, said so that it is not read as the one just before the last.
 */
export function replyThatAsked(earlier: boolean): string {
	return earlier ? "An earlier reply of yours" : "Your last reply";
}

/** An ask's line, as much of it as is said back to its session. */
function clipped(asked: string): string {
	return asked.length > MAX_ASKED ? `${asked.slice(0, MAX_ASKED)}…` : asked;
}

/**
 * What an absence's send-back says of the ask a reply ended on, which
 * the absence lists nowhere (keep-going.ts); `earlier` where a reply
 * before the last asked it.
 */
export function absentAskText(asked: string, earlier: boolean): string {
	return `${replyThatAsked(earlier)} asks the person: "${clipped(asked)}". It has reached nobody: they are away, and until they are back only a last line starting \`Blocked:\` lists what needs them.`;
}

/**
 * What opens the note of a session that is sent back no more and
 * rests on the ask `asked`: its person reads it as the body of the
 * notice that the session is resting.
 */
export function restsAskingText(asked: string): string {
	return `This session rests with a question for the person: "${clipped(asked)}".`;
}

/** What a session nobody reads is told of an ask no list can hold. */
export function unreadAskText(asked: string): string {
	return `Your ask "${clipped(asked)}" reached nobody: no person reads this session.`;
}

/** An approval of a session's that stands on its person's list. */
export interface StandingApproval {
	/** What it asks their yes for, as its row says it. */
	readonly what: string;
	/** When it was first asked, in ms, where that is known. */
	readonly since?: number;
}

/** The second an approval was first asked, as a send-back says it. */
const secondOf = (since: number): string =>
	new Date(since).toISOString().replace(/\.\d{3}Z$/, "Z");

/** An approval among several, as a send-back names it. */
function approvalSaid({ what, since }: StandingApproval): string {
	const named = `"${clipped(what)}"`;
	return since === undefined ? named : `${named}, since ${secondOf(since)}`;
}

/** The only approval standing, as a send-back names it. */
function oneApprovalSaid({ what, since }: StandingApproval): string {
	const when = since === undefined ? "" : `, since ${secondOf(since)}`;
	return `An approval of yours already stands on their list${when}: "${clipped(what)}".`;
}

/**
 * What a send-back says of the approvals `stands` before it weighs
 * the ask, or nothing where none stands.
 */
function approvalsText(stands: readonly StandingApproval[]): string[] {
	const [first] = stands;
	if (first === undefined) return [];
	const one = stands.length === 1;
	const stand = one
		? oneApprovalSaid(first)
		: `${stands.length} approvals of yours already stand on their list: ${stands.map(approvalSaid).join("; ")}.`;
	const call = one ? "that call" : "one of those calls";
	return [
		`${stand} If your line asks only that they let ${call} through, it is not a second ask: end your reply unmarked, and say in it that you wait on that approval. If it asks something else, it is weighed as any ask is, below: said again, it is listed and rings. Where you are unsure whether it is new, say it again.`,
	];
}

/**
 * What a first ask is sent back with, `earlier` where a reply before
 * the last asked it, and the approvals of its session that `stand`
 * on their list said first.
 */
export function settleFirstText(
	asked: string,
	earlier = false,
	stand: readonly StandingApproval[] = [],
): string {
	const line = clipped(asked);
	return [
		`${replyThatAsked(earlier)} asks the person: "${line}". It has not reached them yet. First settle what is yours to settle.`,
		...approvalsText(stand),
		"Theirs alone are a release to production, spending, anything in their name, a step nothing undoes, and taste that no rule, skill or earlier word of theirs settles. Everything else is yours: look for the answer in your records, the skills and the repository's guide, put what you can't find to the network (mesh_send to need), then choose, act, and tell them after what you did and what undoes it.",
		"If it is theirs, end again on the `Needs you:` line and the lines under it, saying in them which of those it is. It reaches them as you write it then.",
	].join("\n");
}

/**
 * Decide what follows a run that ended asking `asked`, a line nothing
 * says to its person yet, or `undefined` where it asked nothing new:
 * the words to send it back with, as `words` says them of its line
 * and of whether an `earlier` reply than the last asked it, or
 * nothing where it goes on to them. Updates `memory`.
 */
export function beforeAsking(
	asked: string | undefined,
	memory: SettleFirstMemory,
	words: (asked: string, earlier: boolean) => string = settleFirstText,
	earlier = false,
): string | undefined {
	if (memory.sentBack) {
		memory.sentBack = false;
		return undefined;
	}
	if (asked === undefined) return undefined;
	memory.sentBack = true;
	return words(asked, earlier);
}
