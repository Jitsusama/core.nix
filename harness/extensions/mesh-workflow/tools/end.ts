/**
 * mesh_end: a session ending itself, and its process.
 *
 * On a session's own address it ends that session, which is asked
 * nothing: what it owes the work it leaves first is in end-self.ts.
 *
 * On any other address it ends nothing. Until 16 December a session
 * marked an orchestrator ended the sessions under its mark on its
 * machine, each sent a pivot first asking for its necromass line. No
 * session orders another's end now: whether one ends is its own to
 * decide, so a session that should is asked, by its address, to end
 * itself, and one whose quest is concluded or retired does so unasked
 * (quest-workflow's ends-with-quest.ts).
 */

import { Type } from "@sinclair/typebox";
import { endSession } from "../../../lib/core/session/index.ts";
import {
	type Ending,
	endConversation,
} from "../../../lib/core/session/owner.ts";
import { tickedStanding } from "../../../lib/internal/process-ticks.ts";
import { endsForGood } from "../../../lib/internal/session/ended-for-good.ts";
import { newestLineUnanswered } from "../../../lib/internal/session/line-unanswered.ts";
import { personWroteIn } from "../../../lib/internal/session/person-behind.ts";
import { OWN_END_OTHERWISE, selfEndTarget } from "../../../lib/mesh/end.ts";
import { groupNamed } from "../../../lib/mesh/group.ts";
import { closeThroughHost, hostedHere } from "../../../lib/mesh/host-close.ts";
import { holdTold } from "../../../lib/mesh/typed-say.ts";
import { endingOf } from "./end-own.ts";
import {
	carriedOn,
	type OwnEnding,
	type OwnEndParams,
	ownEnd,
} from "./end-self.ts";
import { typedSayOf } from "./end-typed.ts";
import { type Answer, answer, type EndProcess, type Local } from "./local.ts";

/**
 * Runs what is given once this session's turn has ended, never inside
 * it: a conversation closed from its own tool call would have its host
 * wait on a turn that waits on the close.
 */
export type AfterTurn = (run: () => Promise<unknown>) => void;

/** What mesh_end is given. */
export type EndParams = { readonly peer: string } & OwnEndParams;

/**
 * What a session's own end needs of its pi context: its close, its
 * log, and whether words wait to be read or a line is being typed to
 * it.
 */
export type OwnContext = Ending & {
	readonly sessionManager: { getEntries?(): readonly unknown[] };
	hasPendingMessages?(): boolean;
	readonly hasUI?: boolean;
	readonly ui?: { getEditorText?(): string };
};

export async function end(
	at: Local,
	params: EndParams,
	afterTurn: AfterTurn,
	ctx?: OwnContext,
): Promise<Answer> {
	const home = groupNamed(params.peer);
	const address = home?.startsWith("@") ? home.slice(1) : params.peer.trim();
	if (!isSelf(at, address)) return answer(notItsOwn(address));
	return endSelf(at, address, params, afterTurn, ctx);
}

/** How a session that ended itself ended, as the line of what it left says it. */
const ENDED_ITSELF = "it ended itself with mesh_end";

/** What is said of a session's log that can't be read. */
const LOG_UNREAD =
	"this session's log could not be read, which may hold words of theirs";

/**
 * What the log of the session `ctx` runs says of the person having
 * written in it, as a clause, read as the seal of a hypha reads it
 * (quest-workflow's verbs/seal-asked.ts): that they wrote a line of
 * their own there, one a page said among them, or nothing where they
 * wrote none. A log that can't
 * be read may hold their words and is said as that: the doubt falls
 * to the row laid for their say, never to an end without it.
 */
function wroteIn(ctx: OwnContext | undefined): string | undefined {
	try {
		const log = ctx?.sessionManager.getEntries?.();
		if (log === undefined) return LOG_UNREAD;
		return personWroteIn(log) ? "the person wrote in this session" : undefined;
	} catch {
		return LOG_UNREAD;
	}
}

/**
 * That the newest line the person typed in the session of `ctx` has no
 * finished reply, as a clause, which alone holds the end of work a
 * cell asked for (lib/mesh/whose-work.ts); nothing where it has one,
 * where they typed none, and where the log can't be read: a maybe is
 * no reason to ask them over a cell's work.
 */
function unansweredIn(ctx: OwnContext | undefined): string | undefined {
	try {
		const log = ctx?.sessionManager.getEntries?.();
		return log !== undefined && newestLineUnanswered(log)
			? "the newest line the person typed in this session has no finished reply"
			: undefined;
	} catch {
		// Unread, it holds nothing of a cell's work back.
		return undefined;
	}
}

/** What a session is told when it asks to end any session but itself. */
function notItsOwn(address: string): string {
	return `Nothing ended: a session ends only itself, and ${address} is not this session. Where ${address} should end, ask it by a question to its address to end itself, which mesh_end on its own address does; it ends itself too once its hypha is concluded or retired.`;
}

/** Whether `address` names the session calling. */
function isSelf(at: Local, address: string): boolean {
	return at.presences
		.all()
		.some(
			(one) =>
				one.session === at.peer.session && one.addresses.includes(address),
		);
}

/**
 * End this session itself, once this turn is over and what it owes
 * the work it leaves is done (end-self.ts): a conversation in a host
 * through its host's close, and a pi of its own by quitting as it does
 * once its quest has ended, never by a signal. It asks itself for no
 * necromass line: the turn it is in writes one, as the answer says.
 */
async function endSelf(
	at: Local,
	address: string,
	params: OwnEndParams,
	afterTurn: AfterTurn,
	ctx: OwnContext | undefined,
): Promise<Answer> {
	const target = selfEndTarget(at.peer.session, address, at.presences.all());
	if ("refused" in target) return answer(`Nothing ended: ${target.refused}.`);
	const plain = target.owner.session === undefined;
	if (plain && !ctx && !at.endProcess) {
		return answer(
			`Nothing ended: this pi gave the call nothing to quit by, so ${OWN_END_OTHERWISE}.`,
		);
	}
	// Filled once its record is read, which the close then writes to.
	const ending: { own?: OwnEnding } = {};
	const stays = (why: string) => {
		if (ending.own) carriedOn(ending.own, why);
	};
	const close = (by: string) =>
		afterTurn(async () => {
			// Words that came while it was ending are read, not closed on:
			// on 9 December two sessions the person had windows on quit by
			// themselves and he could not tell which they were.
			if (ctx?.hasPendingMessages?.()) {
				return stays("words came to it before its turn was over");
			}
			if (ctx?.hasUI && ctx.ui?.getEditorText?.().trim()) {
				return stays("a line was being typed to it");
			}
			// What it leaves on its machine goes only with an end for good,
			// noted before the close that its shutdown follows.
			const back = endsForGood(target.session, ENDED_ITSELF);
			try {
				if (plain && ctx && !at.endProcess) return endConversation(ctx, by);
				const how = await (at.endProcess ?? endByOwner)(target.owner, by);
				// A host's close that answers anything but ended throws
				// nothing, and a record saying it went would be wrong.
				if (how !== "ended") {
					back();
					stays("its close is not known to have landed");
				}
				return how;
			} catch (error) {
				back();
				stays("its close failed");
				throw error;
			}
		});
	const unanswered = unansweredIn(ctx);
	ending.own = await endingOf(at, {
		wrote: wroteIn(ctx),
		...(unanswered === undefined ? {} : { unanswered }),
		// Their typed yes is awaited only where a window stands to type it in.
		...(ctx?.hasUI
			? { typed: (since: string) => holdTold(typedSayOf(ctx), since) }
			: {}),
		close,
		// A no-op in the close's place takes it back.
		stay: () => afterTurn(async () => undefined),
	});
	return answer(await ownEnd(ending.own, params));
}

/** mesh_end's words and what it takes, as tools.ts registers them. */
export const END_TOOL = {
	description:
		"End this session by its own address. Any session ends itself with its work unfinished, as when its flow reading says nothing flows to it: nothing is signalled and it closes once the turn ends, but first the person has their say from one row where the work was theirs and is undelivered, and what it holds goes as one question to the cells live on its mission, or to the network as a need where there are none; it ends once one answers, so call it again then. A session whose hypha is autolysed or regressed ends itself without this. On another's address it ends nothing: a session ends only itself, so ask that session by its address to end itself.",
	parameters: Type.Object({
		peer: Type.String({
			description:
				"This session's own address, such as 5GV2AH: a session ends only itself",
		}),
		learnt: Type.Optional(
			Type.Array(Type.String(), {
				description:
					"Ending itself: what it learnt that no record says, a sentence each, five at most",
			}),
		),
		undone: Type.Optional(
			Type.Array(Type.String(), {
				description:
					"Ending itself: what it leaves undone and where each stands (branch, change, plan item), a sentence each, five at most",
			}),
		),
		undelivered: Type.Optional(
			Type.String({
				description:
					"Ending itself, only when asked for it: what the person asked for that is not delivered and what ending leaves, in plain words they can read cold, with no ids, paths or code",
			}),
		),
		carryOn: Type.Optional(
			Type.Boolean({
				description:
					"Ending itself: true when a cell answered its remains saying it should carry on, or the person did; it forgets the remains it put and ends nothing",
			}),
		),
	}),
};

/**
 * Close this session's own hosted conversation, here or through its
 * host's control socket; a pi of its own quits and never comes here.
 * Nothing is closed unless the owner's recorded process identity
 * still matches.
 */
const endByOwner: EndProcess = async (owner, by) => {
	const standing = await tickedStanding(owner);
	if (standing === "gone") return "gone";
	if (standing === "unknown") return "unsure";
	if (owner.session !== undefined && !hostedHere(owner))
		return closeThroughHost(owner, by);
	try {
		await endSession(owner, `closed, asked by ${by}`);
		return "ended";
	} catch {
		// A failed local close is not known to have landed, and a hosted
		// owner must never be mistaken for a process safe to signal.
		return owner.session ? "unsure" : "gone";
	}
};
