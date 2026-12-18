/**
 * A session's warming taken from the pi that holds it, by a carry
 * that lands the session parked.
 *
 * A pi writes its warming's carry as it shuts down (warming-carry.ts),
 * for whatever warms it on while no pi runs it. A session that leaves
 * this machine at rest lands parked on another with no pi started
 * (../carry/rest-said.ts), so its carry has to cross with it, beside
 * its done file, before the pi here shuts down. Written at the
 * shutdown as well, one cache entry would be warmed from two
 * machines, and nothing on the machine left would ever retire its
 * copy: a parked session's is retired by its hold's last program, and
 * an awake one has no hold.
 *
 * So the carry is taken, not copied: the pi's warming ends as it does
 * at a shutdown, and what it would have written is handed over. No
 * warm can then fall between the taking and the close, and the
 * shutdown that follows holds nothing to write. A carry that fails
 * gives the warming back, to go on from the warms it had, unless
 * something real came since, which holds a request of its own.
 *
 * The ask goes on the session's bus and is answered as it is emitted,
 * since the warming's state is its extension's alone
 * (extensions/compaction-workflow/warm.ts). With nothing listening,
 * or no hour's entry held, it answers nothing and no carry crosses.
 */

import { isRecord } from "../record.ts";
import type { WarmingCarry } from "./warming-carry.ts";

/** Asked on a session's bus: its warming, taken from the pi that holds it. */
export const WARM_TAKE_ASK = "compaction:warm-take:v1";

/** A session's warming as taken from its pi. */
export interface TakenWarming {
	/** The carry its shutdown would have written. */
	readonly carry: WarmingCarry;
	/** Gives the warming back to the pi, where nothing real came since. */
	readonly giveBack: () => void;
}

/** What {@link WARM_TAKE_ASK} carries: filled in by whatever holds the warming. */
export interface WarmTakeAsk {
	readonly session: string;
	taken?: TakenWarming;
}

/** Whether `data` reads as a {@link WarmTakeAsk}. */
export function isWarmTakeAsk(data: unknown): data is WarmTakeAsk {
	return isRecord(data) && typeof data.session === "string";
}

/** The part of pi's bus a taking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/**
 * Takes the warming of `session` from whatever on `bus` holds it;
 * nothing where none does, or it holds no carry to hand over.
 */
export function takeWarming(
	bus: Bus | undefined,
	session: string,
): TakenWarming | undefined {
	const ask: WarmTakeAsk = { session };
	bus?.emit(WARM_TAKE_ASK, ask);
	return ask.taken;
}
