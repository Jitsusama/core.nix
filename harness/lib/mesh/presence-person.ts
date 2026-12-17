/**
 * The person's word a presence holds: whether they said, in this
 * session, that they left or are back, and since when.
 *
 * A machine's word about its person is a file on that machine, which
 * no other machine reads. A presence crosses machines, so a seat the
 * person spoke in says the word here, and the machine they sit at
 * reads it from the seat's presence. It is a dated state and no
 * event: said once, it stands until they say otherwise there, through
 * a start, so a reader that comes late still reads it and one that
 * reads it twice learns nothing new.
 *
 * A presence is read by every peer and is whatever its session's
 * machine wrote, so the word is held to its shape as it is said and
 * again as it is read: a side that is one of two and a time with its
 * zone said as UTC. It holds no goal: what a seat was left to do is
 * that seat's own, and words read from a presence must never become
 * what the sessions of another machine are told to do.
 *
 * Beside the word it holds when the person last wrote in the session,
 * as a time to the second and never what they wrote, so a list of
 * sessions on another machine can say which they were in last. It
 * moves only as they write: a reload, a park or a roll of the log
 * leaves it. It says a line that reads as theirs reached the session,
 * as `driven` does, and not that their hands were at this machine.
 */

import type { SeatWord } from "../internal/away/from-seats.ts";
import { isRecord } from "../internal/record.ts";
import type { PersonWord } from "../internal/session/person-word.ts";
import { zonedTimeOf } from "./zoned-time.ts";

/** What a presence says of its person's writing in the session. */
export interface Spoke {
	/**
	 * Whether its log holds words a person wrote, or the log it rolled
	 * over from did, so a person drives it
	 * (lib/internal/session/driven.ts); missing from a peer whose harness
	 * doesn't say.
	 */
	readonly driven?: boolean;
	/**
	 * When its person last wrote in it; missing while no time is known,
	 * as where its harness says none or its log dates no line of theirs.
	 */
	readonly spoken_at?: string;
}

/** What a session's own peer holds of it: whether, and when where known. */
export type Spoken = Spoke & { readonly driven: boolean };

/** What a session carries on with of it, from the presence `before` it. */
export function spokeKept(
	before: Spoke | undefined,
	now: number = Date.now(),
): Spoken {
	const kept = Date.parse(spokenSaid(before?.spoken_at).spoken_at ?? "");
	return { driven: before?.driven === true, ...spokenSaid(saidAt(kept, now)) };
}

/**
 * `spoke` once a person has written in the session, at `at` where its
 * caller knows when. A time no later than the one held moves nothing,
 * and `spoke` itself comes back where nothing moved, so its caller
 * need say nothing anew. A time held ahead of `now` is held to it
 * first, as at a start: one said before the clock was set back would
 * else stand over every line they wrote until the clock passed it.
 */
export function spokeNow(
	spoke: Spoken,
	at?: number,
	now: number = Date.now(),
): Spoken {
	const said = spokenSaid(saidAt(at, now)).spoken_at;
	const held = spokeKept(spoke, now).spoken_at;
	const later = said !== undefined && (held === undefined || said > held);
	const spoken = later ? said : held;
	if (spoke.driven && spoken === spoke.spoken_at) return spoke;
	return {
		driven: true,
		...(spoken === undefined ? {} : { spoken_at: spoken }),
	};
}

/**
 * The instant `at` as a presence says it, or nothing where it is none:
 * to the whole second, which orders a list and tells no more, and
 * never ahead of `now`. A time moves later alone, so one a fast clock
 * gave would else stand until the clock passed it.
 */
function saidAt(at: number | undefined, now: number): string | undefined {
	const whole = Math.floor(Math.min(at ?? Number.NaN, now) / 1000) * 1000;
	return Math.abs(whole) <= 8.64e15 ? new Date(whole).toISOString() : undefined;
}

/** The time a presence says its person last wrote, held to its shape. */
export function spokenSaid(value: unknown): { spoken_at?: string } {
	const at = zonedTimeOf(value);
	return at === undefined ? {} : { spoken_at: at };
}

/** The word a presence says for `said`, or nothing when it is none. */
export function personToSay(said: unknown): PersonWord | undefined {
	if (!isRecord(said)) return undefined;
	const { mark } = said;
	if (mark !== "away" && mark !== "here") return undefined;
	const since = zonedTimeOf(said.since);
	return since === undefined ? undefined : { mark, since };
}

/** The word a presence read from disk says, held to its shape. */
export function personSaid(value: unknown): { person?: PersonWord } {
	const person = personToSay(value);
	return person ? { person } : {};
}

/**
 * What a presence read from disk says of its person, each held to its
 * shape: their word, whether they wrote in the session, and when.
 */
export function saidOfPerson(one: Record<string, unknown>): Spoke & {
	person?: PersonWord;
} {
	return {
		...personSaid(one.person),
		...(typeof one.driven === "boolean" ? { driven: one.driven } : {}),
		...spokenSaid(one.spoken_at),
	};
}

/** What of a presence says where its session lives and what was said. */
interface SeatPresence {
	readonly session: string;
	readonly machine?: string;
	readonly relayedFrom?: string;
	readonly person?: PersonWord;
}

/**
 * The seats on other machines that say the person's word: each
 * presence a node wrote here that holds one, by the machine it lives
 * on. This machine's own sessions are none of them, since what the
 * person says in one is written as the machine's word at once.
 */
export function seatsSaying(presences: readonly SeatPresence[]): SeatWord[] {
	return presences.flatMap((one) => {
		const machine = one.relayedFrom ?? one.machine;
		return machine !== undefined && one.person !== undefined
			? [{ session: one.session, machine, person: one.person }]
			: [];
	});
}
