/**
 * What an ordered carry that stands asks of its session's own
 * background commands (order-stands.ts).
 *
 * An order stands because something held the session, most often a
 * background command of its own, which a carry would lose. On 17
 * December a machine was emptied of 27 sessions, and every second past
 * the first 445 but one session's was a session refusing for such a
 * command: one began four more after it was first ordered and refused
 * fifteen times, and each waited up to a minute past its command's
 * end for the next asking.
 *
 * So while an order stands, a bash call that asks for the background
 * and would claim heavy work is answered with why and runs nothing: it
 * would hold the session where it is leaving. One that only waits is
 * let by, since it claims nothing and a carry stops and names it. And
 * the order is looked at the moment the session's last such command
 * ends, not at the looks' next tick: only then, since a look counts
 * as a tick of the rests an order takes between takings up, which the
 * heavy calls of a run under way would spend in seconds.
 *
 * Known wrong: a call begun in the foreground that outlasts its minute
 * is still handed to the background and still claims. Refusing every
 * call would leave a session that is not yet carried unable to work.
 * And an order still being taken up for the first time bars nothing,
 * since none stands until it was refused once. An order the session
 * asked of itself by its hypha's address is said as that address's,
 * since what stands says only where to and by whom.
 */

import { sessionAddress } from "../../../lib/mesh/address.ts";
import { type HeavyCalls, waitsHere } from "../leases/heavy-calls.ts";
import { opening, wordsOf } from "../ordered-carry.ts";
import type { OrderStanding, OrderStands } from "./order-stands.ts";

/**
 * Why a bash call with `input` is not begun while `stands`, an order
 * kept for the session `session`, or nothing where it may run: no
 * order stands, it doesn't ask for the background, or its command
 * only waits as this machine reads one. The sentence names the
 * machines first and until when the order stands, so no session is
 * barred without an end, then the cause, and ends on what the session
 * can do instead. A command the person types runs as no tool call, so
 * nothing here is asked of it.
 */
export function barredByOrder(
	stands: OrderStands | undefined,
	session: string | undefined,
	input: object,
): string | undefined {
	if (stands === undefined) return undefined;
	if (!("background" in input && input.background === true)) return undefined;
	if (!("command" in input && typeof input.command === "string")) {
		return undefined;
	}
	if (waitsHere(input.command)) return undefined;
	const { a } = wordsOf(
		{ to: stands.to, by: stands.by, why: "" },
		session && sessionAddress(session),
	);
	return `${opening(a)} stands for this session until ${stands.until.toISOString()}, and it goes once nothing holds it here. A new background command would hold it, so this one was not started. Run it in the foreground where it is short, or start it once this session has landed on ${stands.to}.`;
}

/**
 * What looks at an order that stands once no call of the session
 * among `calls` holds heavy work: called as a background command's
 * release has reached the board, where a look reads what the session
 * holds. A look that finds it still held does nothing, and the looks'
 * clock asks again. `ordering` is asked each time: a mesh made in
 * part keeps none.
 */
export function lookOnceFree(
	ordering: () => Pick<OrderStanding, "stands" | "look"> | undefined,
	calls: Pick<HeavyCalls, "held">,
): () => void {
	return () => {
		const kept = ordering();
		if (kept?.stands() === undefined || calls.held().length > 0) return;
		// It throws nothing (order-stands.ts).
		void kept.look();
	};
}
