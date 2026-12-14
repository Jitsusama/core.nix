/**
 * The approvals a session posted, as its own log keeps them, and the
 * person's word from away that takes one back.
 *
 * An approving review only the person behind a session lets go is
 * said as a landing (landings.ts), and the row that shows it offers
 * one act, to withdraw it. A landing is listed for a day, five at
 * most, and the person may read the row later than that, in a session
 * started again since. So the session writes each approval into its
 * own log, and each try at taking one back, and the log is what says
 * which approvals it posted and which still stand. A roll keeps both
 * entries in its fresh log and leaves the person's lines from before
 * its kept part behind, so it carries which tries they have spoken
 * since ({@link FREED_CARRY}).
 *
 * The act reaches the session as an answer whose want names the
 * approval by when it was said, `approval:AT`. The mesh hears that
 * answer and holds no review tools, so it asks here, on pi's bus, and
 * the review tools, which hold the change's host, dismiss the review,
 * write the try into the log and say the landing again with how it
 * went. An ask nothing hears says so, so no answer is marked taken
 * that nothing took.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";
import { type Approval, isLanding, type Landing } from "./landings.ts";
import { personSpokeAfter } from "./person-behind.ts";
import { rolledFrom } from "./rollover.ts";

/** How an answer's want opens where it takes an approval back. */
export const APPROVAL_WANT = "approval:";

/** The value such an answer gives. */
export const WITHDRAW = "withdraw";

/** Said on the bus, with the approval, when one is to be taken back. */
const APPROVAL_WITHDRAW = "session:approval-withdraw:v1";

/** The log's entry of an approval posted: its landing as first said. */
export const APPROVED_ENTRY = "review-approved";

/**
 * The log's entry of a try at taking an approval back: `approval`,
 * the time the approval was said at, then when and how the try went.
 */
export const WITHDRAWN_ENTRY = "review-withdrawn";

/**
 * What a roll carries under its name: each try that dismissed a review
 * and that the person wrote a line of their own after, by the approval
 * it took back and when.
 */
export const FREED_CARRY = "approvals-freed";

/** How a try that dismissed the review says it went. */
export const DISMISSED = "dismissed";

/** Why the person's list says an answer named no approval to take back. */
export const APPROVAL_GONE =
	"this session holds no approval said then that still stands, so nothing was taken back";

/** Why it says an answer was heard by nothing that could take one back. */
export const APPROVAL_UNHEARD =
	"this session's review tools aren't there to take an approval back, so it stands";

/** What the window says of an answer that took no approval back, for `why`. */
export const approvalUntaken = (why: string): string =>
	`An answer from outside this window came to take back an approval: ${why}.`;

/** A landing that is an approval. */
export type Approved = Landing & { readonly approval: Approval };

function isApproved(data: unknown): data is Approved {
	return isLanding(data) && data.approval !== undefined;
}

/** What the log `entries` keeps under `type`, each with its place there. */
function keptIn(
	entries: readonly unknown[],
	type: string,
): { data: unknown; place: number }[] {
	return entries.flatMap((entry, place) =>
		isRecord(entry) && entry.type === "custom" && entry.customType === type
			? [{ data: entry.data, place }]
			: [],
	);
}

/** Each approval the log `entries` says its session posted, oldest first. */
function postedIn(entries: readonly unknown[]): Approved[] {
	return keptIn(entries, APPROVED_ENTRY)
		.map((one) => one.data)
		.filter(isApproved);
}

/** Each try in the log `entries` that dismissed a review, oldest first. */
function dismissedIn(
	entries: readonly unknown[],
): { approval: string; at: string; place: number }[] {
	return keptIn(entries, WITHDRAWN_ENTRY).flatMap(({ data, place }) =>
		isRecord(data) &&
		typeof data.approval === "string" &&
		typeof data.at === "string" &&
		data.how === DISMISSED
			? [{ approval: data.approval, at: data.at, place }]
			: [],
	);
}

/** A try that dismissed a review, as {@link dismissedIn} reads one. */
type Dismissed = ReturnType<typeof dismissedIn>[number];

/** How a roll names `one`: by the approval it took back and when. */
const named = (one: Dismissed): string => `${one.approval} ${one.at}`;

/**
 * Whether the person wrote a line of their own after the try `one`:
 * in the log `entries`, or in one it rolled from, by that roll's word.
 */
function spokeSince(entries: readonly unknown[], one: Dismissed): boolean {
	const carried = rolledFrom(entries)?.carried[FREED_CARRY];
	return (
		(Array.isArray(carried) && carried.includes(named(one))) ||
		personSpokeAfter(entries, one.place + 1)
	);
}

/**
 * What a roll of the log `entries` carries under {@link FREED_CARRY};
 * nothing where the person has spoken since no try.
 */
export function freedIn(entries: readonly unknown[]): string[] | undefined {
	const freed = dismissedIn(entries)
		.filter((one) => spokeSince(entries, one))
		.map(named);
	return freed.length > 0 ? freed : undefined;
}

/**
 * The approval the want `want` names, by when it was said, where the
 * log `entries` says its session posted it and no try dismissed it.
 * One whose host refused the try stands, and can be asked again.
 */
export function approvalNamed(
	entries: readonly unknown[],
	want: string,
): Approved | undefined {
	const at = want.slice(APPROVAL_WANT.length);
	if (dismissedIn(entries).some((one) => one.approval === at)) return undefined;
	return postedIn(entries).find((one) => one.at === at);
}

/**
 * When the person last took back an approval of `change` that the log
 * `entries` says its session posted, where they wrote no line of
 * their own there since: until they do, it is not theirs to give
 * again.
 */
export function takenBackOf(
	entries: readonly unknown[],
	change: string,
): string | undefined {
	const said = new Set(
		postedIn(entries)
			.filter((one) => one.approval.change === change)
			.map((one) => one.at),
	);
	const last = dismissedIn(entries)
		.filter((one) => said.has(one.approval))
		.at(-1);
	if (last === undefined || spokeSince(entries, last)) return undefined;
	return last.at;
}

/**
 * Ask on `bus` for `approved` to be taken back. Answers whether
 * anything heard the ask.
 */
export function askWithdrawn(
	bus: Pick<EventBus, "emit">,
	approved: Approved,
): boolean {
	const ask = { approved, heard: false };
	try {
		bus.emit(APPROVAL_WITHDRAW, ask);
	} catch {
		// A bus nobody can say on, after a reload: nothing heard it.
		return false;
	}
	return ask.heard;
}

/**
 * Hear each approval asked to be taken back, marking the ask heard.
 * Returns a disposer.
 */
export function onWithdrawAsked(
	bus: EventBus,
	listener: (approved: Approved) => void,
): () => void {
	return bus.on(APPROVAL_WITHDRAW, (data) => {
		if (!isRecord(data) || !isApproved(data.approved)) return;
		data.heard = true;
		listener(data.approved);
	});
}
