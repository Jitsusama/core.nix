/**
 * The asks a session holds for its person's word and says no more
 * while it is parked, said on the bus so its presence can name them.
 *
 * A row that holds an act for the person's word is an ask of its
 * session (lib/guardian/wanted.ts), and a parked session's process is
 * gone, so its row is lowered as it parks. The person's daemon lets an
 * ask go as soon as a presence is heard without it, so until
 * 16 December a park took the row off their list with no key of
 * theirs, and their answer had nothing to reach: a session was kept
 * awake half a day for each row instead. So a session says here which
 * asks it holds and no longer says, each by the id its want went by
 * and the count of its raising, the two a reader knows an ask by: its
 * presence names them from the record before the ask leaves it until
 * the record that says the ask again, and the daemon keeps the row on
 * their list through the park. Their pick wakes the session as any
 * answer does, and the session raises its rows before the answer is
 * taken ({@link HELD_ASKS_DUE}).
 *
 * Each saying names its session, as a strip does (strip.ts): a mesh
 * that hears one takes it only for the session it speaks for.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { isRecord } from "../record.ts";
import { isRaising, wantId } from "./wants.ts";

/** Said on the bus with the asks a session holds and says no more. */
export const HELD_ASKS = "session:held-asks:v1";

/**
 * Asked on the bus, naming a session, before an answer from away is
 * given to an approval of its: whoever keeps its held rows raises
 * those that rest, before `emit` returns, so an answer that woke the
 * session finds its row whichever of them started first.
 */
export const HELD_ASKS_DUE = "session:held-asks-due:v1";

/** The most held asks one saying or one presence names. */
export const MOST_HELD_ASKS = 50;

/** How the id of every ask held on a row opens: an approval's. */
const OPENS = wantId("approval", "");

/** One ask held and no longer said, as a reader of presences knows it. */
export interface HeldAsk {
	/** The id its want went by, as `wanting` said it: `approval@` and its start. */
	readonly want: string;
	/** Which raising of that want it was. */
	readonly raised: number;
}

/** One saying: whose asks they are, and which rest unsaid; none says none does. */
export interface HeldAsksSaid {
	readonly session: string;
	readonly held: readonly HeldAsk[];
}

/** The id an approval begun at `since` goes by, or nothing where that is no time. */
export function heldWant(since: string): string | undefined {
	const began = Date.parse(since);
	if (!Number.isFinite(began)) return undefined;
	return wantId("approval", new Date(began).toISOString());
}

/**
 * The held asks `value` names, each once, in its order: nothing that
 * is not an approval's id as a want says one, or names no raising, and
 * no more than {@link MOST_HELD_ASKS}.
 */
export function heldAsksFrom(value: unknown): HeldAsk[] {
	if (!Array.isArray(value)) return [];
	const held: HeldAsk[] = [];
	for (const one of value) {
		if (held.length === MOST_HELD_ASKS) break;
		if (!isRecord(one)) continue;
		const { want, raised } = one;
		if (typeof want !== "string" || !want.startsWith(OPENS)) continue;
		if (heldWant(want.slice(OPENS.length)) !== want) continue;
		if (!isRaising(raised)) continue;
		if (held.some((had) => had.want === want && had.raised === raised)) {
			continue;
		}
		held.push({ want, raised });
	}
	return held;
}

/** Say which asks `session` holds and says no more, as it stands now. */
export function sayHeldAsks(
	bus: Pick<EventBus, "emit"> | undefined,
	session: string,
	held: readonly HeldAsk[],
): void {
	const said: HeldAsksSaid = { session, held: heldAsksFrom(held) };
	bus?.emit(HELD_ASKS, said);
}

/** Hear which asks each session holds each time it is said. Returns a disposer. */
export function onHeldAsks(
	bus: Pick<EventBus, "on">,
	listener: (said: HeldAsksSaid) => void,
): () => void {
	return bus.on(HELD_ASKS, (data) => {
		if (!isRecord(data) || typeof data.session !== "string") return;
		if (!Array.isArray(data.held)) return;
		listener({ session: data.session, held: heldAsksFrom(data.held) });
	});
}

/** Have the rows `session` holds raised now, where any rests. */
export function raiseHeldAsks(
	bus: Pick<EventBus, "emit"> | undefined,
	session: string,
): void {
	bus?.emit(HELD_ASKS_DUE, { session });
}

/** Hear each session whose held rows are due. Returns a disposer. */
export function onHeldAsksDue(
	bus: Pick<EventBus, "on">,
	listener: (session: string) => void,
): () => void {
	return bus.on(HELD_ASKS_DUE, (data) => {
		if (isRecord(data) && typeof data.session === "string") {
			listener(data.session);
		}
	});
}
