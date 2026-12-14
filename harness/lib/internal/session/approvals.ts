/**
 * The person's word, from away, that takes back an approval a session
 * said as a landing (landings.ts).
 *
 * The row that shows them an approval offers one act, to withdraw it.
 * It reaches the session that posted the review as an answer whose
 * want names the landing by when it was said, `approval:AT`. The
 * mesh hears that answer and holds no review tools, so it asks here,
 * on pi's bus, and the review tools, which hold the change's host,
 * dismiss the review and say the landing again with how that went.
 * Only an approval this session said, and that still stands, is asked
 * for: an answer naming any other does nothing.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { type Approval, isLanding, type Landing } from "./landings.ts";

/** How an answer's want opens where it takes an approval back. */
export const APPROVAL_WANT = "approval:";

/** The value such an answer gives. */
export const WITHDRAW = "withdraw";

/** Said on the bus, with its landing, when an approval is to be taken back. */
const APPROVAL_WITHDRAW = "session:approval-withdraw:v1";

/** Why the person's list says an answer took no approval back. */
export const APPROVAL_GONE =
	"this session holds no approval said then that still stands, so nothing was taken back";

/** What the window says of an answer that took no approval back. */
export const APPROVAL_UNTAKEN = `An answer from outside this window came to take back an approval: ${APPROVAL_GONE}.`;

/** A landing that is an approval. */
export type Approved = Landing & { readonly approval: Approval };

/** Whether `landing` is an approval nobody took back. */
function stands(landing: Landing): landing is Approved {
	return landing.approval !== undefined && !landing.approval.withdrawn;
}

/**
 * The approval among `landings` that the want `want` names, by when it
 * was said, where it still stands.
 */
export function approvalNamed(
	landings: readonly Landing[],
	want: string,
): Approved | undefined {
	const at = want.slice(APPROVAL_WANT.length);
	return landings.filter(stands).find((one) => one.at === at);
}

/** Ask on `bus` for the approval `landing` to be taken back. */
export function askWithdrawn(
	bus: Pick<EventBus, "emit">,
	landing: Approved,
): void {
	try {
		bus.emit(APPROVAL_WITHDRAW, landing);
	} catch {
		// A bus nobody can say on, after a reload: the approval stands,
		// and its row still opens the change.
	}
}

/** Hear each approval asked to be taken back. Returns a disposer. */
export function onWithdrawAsked(
	bus: EventBus,
	listener: (landing: Approved) => void,
): () => void {
	return bus.on(APPROVAL_WITHDRAW, (data) => {
		if (isLanding(data) && stands(data)) listener(data);
	});
}
