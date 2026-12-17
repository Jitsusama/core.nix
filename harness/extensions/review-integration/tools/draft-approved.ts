/**
 * An approving review that only the person behind the session lets
 * go, said as a landing, kept in the session's log and taken back on
 * their word.
 *
 * Such a review goes with no word of theirs typed for it
 * (`../posting.ts`), and it is the one post that lets another's
 * change merge. So it is said where they read what their sessions
 * landed (`lib/internal/session/landings.ts`), with what a row needs
 * to show it and the review's id, and written into the session's own
 * log, which says what it posted long after a landing is listed no
 * more. Their word there to withdraw it, which the mesh hands on over
 * pi's bus (`lib/internal/session/approvals.ts`), dismisses the
 * review at its host, writes that into the log and says the landing
 * again with how it went. A comment, a request for changes and a
 * remark say nothing: none lets a change merge. An approval the list
 * lets go says nothing either, since the person named that author
 * for it.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { OpOutcome } from "../../../lib/core/review/index.ts";
import {
	APPROVED_ENTRY,
	type Approved,
	DISMISSED,
	onWithdrawAsked,
	WITHDRAWN_ENTRY,
} from "../../../lib/internal/session/approvals.ts";
import { sayLanded } from "../../../lib/internal/session/landings.ts";
import { personsNewestLine } from "../../../lib/internal/session/person-behind.ts";
import { cutWhole, oneLine } from "../../../lib/mesh/one-line.ts";
import { reviewEngine } from "../engine.ts";
import type { PostingHere } from "../posting.ts";
import { hostedChange, messageOf } from "./shared.ts";

/** The most of the person's line an approval carries, its cut's dots apart. */
const LINE_MOST = 197;

/** The most of a host's refusal a landing carries. */
const REFUSAL_MOST = 200;

/** What a dismissal says on the change's own page. */
const WHY = "Withdrawn by the reviewer.";

/** How a landing says a review with no id was left standing. */
const NO_ID =
	"its host gave the review no id, so it can't be taken back from here";

/** What an approval is said with, read as the gate lets it go. */
export interface Approving {
	/** The change, by its label. */
	readonly label: string;
	/** Its page, or its label where its host gave none. */
	readonly change: string;
	readonly author?: string;
	/** The person's newest line in the session, cut short. */
	readonly on?: string;
}

/**
 * What a review of the change `label` is said with once it lands,
 * where its verdict approves and only the person behind the session
 * lets it go, or what they arranged with its author at their node,
 * since no line of theirs was typed for it; nothing for any other.
 */
export function approving(
	posting: PostingHere & { may: true },
	verdict: string | undefined,
	label: string,
	branch: readonly unknown[],
): Approving | undefined {
	const theirs = posting.behind !== undefined || posting.bidden !== undefined;
	if (verdict !== "approve" || !theirs) return undefined;
	// None in a session only its node vouches for, whose log holds none.
	const line = personsNewestLine(branch);
	return {
		label,
		change: posting.page ?? label,
		...(posting.author === undefined ? {} : { author: posting.author }),
		...(line === undefined ? {} : { on: cutWhole(oneLine(line), LINE_MOST) }),
	};
}

/** What an approval is said through: pi's bus, and the session's log. */
export type Says = Pick<ExtensionAPI, "events" | "appendEntry">;

/** Write `data` into the session's log under `type`. */
function keep(pi: Says, type: string, data: unknown): void {
	try {
		pi.appendEntry(type, data);
	} catch {
		// A runtime a reload replaced has no log to write to: the landing
		// said beside it still shows what happened.
	}
}

/**
 * Say the approval `said` on pi's bus and into the session's log,
 * where an approving review landed among `outcomes`: a publish whose
 * review failed, or went as a comment, approved nothing. Its ref
 * names the review, so it stands beside a merge of the same change
 * and beside an earlier approval of it. Answers the time it is named
 * by, later than `after`, since two said in one turn would otherwise
 * share a name; `after` itself where nothing was said.
 */
export function sayApproved(
	pi: Says,
	said: Approving | undefined,
	outcomes: readonly OpOutcome[],
	after = 0,
): number {
	const review = outcomes.find(
		(one) => one.ok && one.op.kind === "review" && one.op.verdict === "approve",
	);
	if (said === undefined || review === undefined) return after;
	const { label, ...approval } = said;
	const id = review.posted?.id;
	const at = Math.max(Date.now(), after + 1);
	const landing = sayLanded(
		pi.events,
		{
			ref: `${label.slice(label.lastIndexOf("/") + 1)} review${id === undefined ? "" : ` ${id}`}`,
			what: `Approved ${label}`,
			approval: { ...approval, ...(id === undefined ? {} : { review: id }) },
		},
		at,
	);
	keep(pi, APPROVED_ENTRY, landing);
	return at;
}

/** Dismiss the review `approved` went as, answering how it went. */
async function withdraw(pi: ExtensionAPI, approved: Approved): Promise<string> {
	const { review, change } = approved.approval;
	if (review === undefined) return NO_ID;
	try {
		const { engine } = await reviewEngine(pi);
		// By its page alone: the folder the session works in has no say
		// in which host a change it already approved lives at.
		const bound = await engine.resolve(change);
		const ref = hostedChange(bound);
		const conversation = bound.provider.conversation;
		if (ref === undefined || conversation?.dismissReview === undefined) {
			return `the ${bound.provider.id} provider has no way to take a review back`;
		}
		await conversation.dismissReview(ref, review, WHY);
		return DISMISSED;
	} catch (error) {
		// The host's own words, so a refusal reads as what it is.
		return cutWhole(oneLine(messageOf(error)), REFUSAL_MOST);
	}
}

/**
 * Take back each approval the person asks to, until the session shuts
 * down: the review is dismissed, the try written into the session's
 * log, and its landing said again, at the time it was first said,
 * with how that went. A try its host refused leaves the approval
 * standing, to be asked again.
 */
export function watchWithdrawals(pi: ExtensionAPI): void {
	// Their word sent twice while the first is at the host asks it once.
	const taking = new Set<string>();
	const unheard = onWithdrawAsked(pi.events, (approved) => {
		if (taking.has(approved.at)) return;
		taking.add(approved.at);
		void withdraw(pi, approved).then((how) => {
			taking.delete(approved.at);
			const withdrawn = { at: new Date().toISOString(), how };
			keep(pi, WITHDRAWN_ENTRY, { approval: approved.at, ...withdrawn });
			sayLanded(
				pi.events,
				{
					ref: approved.ref,
					what: approved.what,
					approval: { ...approved.approval, withdrawn },
				},
				Date.parse(approved.at),
			);
		});
	});
	// pi's bus outlives a reload, so a load that ends stops hearing: the
	// next one hears alone, and one review is dismissed once.
	pi.on("session_shutdown", unheard);
}
