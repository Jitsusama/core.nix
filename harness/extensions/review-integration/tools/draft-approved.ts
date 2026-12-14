/**
 * An approving review that only the person behind the session lets
 * go, said as a landing and taken back on their word.
 *
 * Such a review goes with no word of theirs typed for it
 * (`../posting.ts`), and it is the one post that lets another's
 * change merge. So it is said where they read what their sessions
 * landed (`lib/internal/session/landings.ts`), with what a row needs
 * to show it and the review's id. Their word there to withdraw it,
 * which the mesh hands on over pi's bus
 * (`lib/internal/session/approvals.ts`), dismisses the review at its
 * host and says the landing again with how that went. A comment, a
 * request for changes and a remark say nothing: none lets a change
 * merge. An approval the list lets go says nothing either, since the
 * person named that author for it.
 */

import type { EventBus, ExtensionAPI } from "@earendil-works/pi-coding-agent";
import type { OpOutcome } from "../../../lib/core/review/index.ts";
import {
	type Approved,
	onWithdrawAsked,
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

/** How a landing says its review was dismissed. */
const DISMISSED = "dismissed";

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
 * lets it go; nothing for any other.
 */
export function approving(
	posting: PostingHere & { may: true },
	verdict: string | undefined,
	label: string,
	branch: readonly unknown[],
): Approving | undefined {
	if (verdict !== "approve" || posting.behind === undefined) return undefined;
	const line =
		posting.behind.by === "line" ? personsNewestLine(branch) : undefined;
	return {
		label,
		change: posting.page ?? label,
		...(posting.author === undefined ? {} : { author: posting.author }),
		...(line === undefined ? {} : { on: cutWhole(oneLine(line), LINE_MOST) }),
	};
}

/**
 * Say on `bus` the approval `said`, where a review landed among
 * `outcomes`: a publish whose review failed approved nothing.
 */
export function sayApproved(
	bus: Pick<EventBus, "emit">,
	said: Approving | undefined,
	outcomes: readonly OpOutcome[],
): void {
	const review = outcomes.find((one) => one.ok && one.op.kind === "review");
	if (said === undefined || review === undefined) return;
	const { label, ...approval } = said;
	const id = review.posted?.id;
	sayLanded(bus, {
		ref: label.slice(label.lastIndexOf("/") + 1),
		what: `Approved ${label}`,
		approval: { ...approval, ...(id === undefined ? {} : { review: id }) },
	});
}

/** Dismiss the review `landing` approved with, answering how it went. */
async function withdraw(pi: ExtensionAPI, landing: Approved): Promise<string> {
	const { review, change } = landing.approval;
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
 * Take back each approval the person asks to, once, until the session
 * shuts down: the review is dismissed and its landing said again, at
 * the time it was first said, with how that went.
 */
export function watchWithdrawals(pi: ExtensionAPI): void {
	// An answer sent twice while the first is at the host asks twice.
	const taking = new Set<string>();
	onWithdrawAsked(pi.events, (landing) => {
		if (taking.has(landing.at)) return;
		taking.add(landing.at);
		void withdraw(pi, landing).then((how) => {
			sayLanded(
				pi.events,
				{
					ref: landing.ref,
					what: landing.what,
					approval: {
						...landing.approval,
						withdrawn: { at: new Date().toISOString(), how },
					},
				},
				Date.parse(landing.at),
			);
		});
	});
}
