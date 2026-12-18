/**
 * A live session at rest, moved by its node, says so as it packs
 * itself, so the machine it lands on parks it and starts no pi.
 *
 * A session a pi runs carries its own work when its node orders it
 * (extensions/mesh-workflow/ordered-carry.ts), and the machine it
 * lands on started a pi for it whatever it had been doing. Where it
 * had been doing nothing, that pi's boot and the turn its start took
 * bought nothing: $0.12 to $0.39 a landing and 2.5 s, on legs clocked
 * on 18 December 2026. A parked session packed where it lies lands
 * parked (pack-parked.ts); this is the same landing for one awake,
 * which only the session can ask for, since only it knows it rests.
 *
 * It says so with the two words a parked pack's done file says
 * (parked-along.ts): `landsParked: true`, and under `parked` what a
 * park keeps. An awake pi has no marker, so it says the addresses it
 * answers to, the instant it packed, and the model flags it was
 * started with, which only a pi can say; and no wake, idle limit or
 * timed wake, since a pi's start drops its will. Its warming's carry
 * is placed beside the done file as a parked session's is, written
 * by the cache's own writer so the file's time says when its entry
 * was last refreshed, which is what a neighbour reads to know it is
 * due.
 *
 * At rest is all of ({@link sawAtRest}): its node chose the carry,
 * never the session and never its person; the machine it goes to
 * says its arrival lands a session parked; it was idle when the
 * order was taken and no run was ended, waited out or started for
 * it; no command of its own is out, a wait, a fleet or a round
 * included, and the carry left nothing for the landing to say, nor
 * an earlier refusal a turn it still owes. The rest only its mesh
 * state can read (the extension's peer/leaves-at-rest.ts): no word
 * waits and it holds no sense, whose firing nothing shows reaching a
 * parked session where it lands. Anything else says nothing, and it
 * lands awake as before.
 *
 * The words can only choose between two landings its node would give
 * it anyway. Who ordered the carry is the node's own record, never
 * the done file's; a landing that takes no parked arrival starts it
 * awake whatever the done file says.
 *
 * All of it is read twice: before anything is laid, and again as
 * the done file's words are gathered, which is after its trees, log
 * and scratch are staged and before anything is placed
 * ({@link restStaged}); a run that starts while a tree packs is
 * ended for the carry, which breaks its rest. A carry stages a park
 * first of all it stages and reads what the staging says last
 * (carry-away.ts), so what is staged here answers both words, and
 * the file to place, through that second read and not as values: a
 * word that came while a tree packed must not be slept through.
 *
 * Known wrongs:
 *
 * - a session that says it rests with a turn it meant to go on with
 *   stalls where it lands until a word comes, and nothing sees that;
 * - a word that comes between the last read and the pi's close is
 *   its node's to bring on, as any word sent in a move is;
 * - what the carry itself wrote into the conversation (a tree that
 *   stays, a check that isn't kept) is read at its first wake;
 * - parked, it is never woken at the end of its mission's stretch,
 *   since it names no time for that;
 * - a session on its machine's default budget says no budget's
 *   name, since a default has none, and two machines' defaults may
 *   be two keys: the landing lays its carry only where its node says
 *   one machine made both and a live session there draws on that
 *   machine's default and looks (parked-warm.ts), so moved between
 *   any other pair and resting past the hour it wakes to a cold
 *   cache.
 */

import { mkdtempSync, readFileSync, utimesSync } from "node:fs";
import { join } from "node:path";
import { nodeMachine, type OrderedCarry } from "../../mesh/steer-who.ts";
import {
	type WarmingCarry,
	warmingCarryFile,
	writeWarmingCarry,
} from "../cache/warming-carry.ts";
import { tidyTree } from "../files/remove-tree.ts";
import { landsParkedSaid } from "./arrival-takes.ts";
import { SHARE_TAKES } from "./log-copy.ts";
import {
	type ParkedCarried,
	type ParkedHandover,
	type ParkedSaid,
	type ParkStaged,
	stagedAs,
	warmAlong,
} from "./parked-along.ts";

/** What an order's taking came to, as far as its session's rest goes. */
interface TakenSoFar {
	/** It ended a run to go, or was put back by a seat that had. */
	readonly ended: boolean;
	/** A run was ended since it was taken. */
	readonly ran: boolean;
}

/**
 * Whether `ordered` sees its session at rest from its taking until
 * now: its node chose it for a machine that lands a session parked,
 * the session `rested` (idle at the order's taking and at each look
 * since), nothing in `taken` says a run was ended for it, and nothing
 * of its own is `out`: no background job, no end left for the
 * landing to say in a turn, and no turn owed to a refusal before it.
 */
export function sawAtRest(
	ordered: Pick<OrderedCarry, "by" | "itself" | "takes">,
	rested: boolean,
	taken: TakenSoFar,
	out: boolean,
): boolean {
	const byItsNode =
		nodeMachine(ordered.by) !== undefined && ordered.itself !== true;
	const unbroken = rested && !taken.ended && !taken.ran;
	return byItsNode && landsParkedSaid(ordered.takes) && unbroken && !out;
}

/** A session's rest as it leaves, for its carry to stage and say. */
export interface Resting {
	/** What its park keeps, but for its warming. */
	readonly parked: Omit<ParkedSaid, "warm" | "warmBytes">;
	/** Its warming as taken from its pi, where it held one. */
	readonly warming?: WarmingCarry | undefined;
	/** Whether it rests still, asked once, as its done file's words are gathered. */
	readonly still: () => boolean;
}

/** Stages a session's rest in its carry's staging folder, as a park is staged. */
export type RestLaid = NonNullable<ParkedCarried["park"]>;

/** What a carry is given of its session's rest. */
export interface RestFrom {
	/**
	 * Lays what a park keeps for a session leaving `quest`'s handover at
	 * rest, before anything is staged; nothing where it doesn't rest.
	 * Only an ordered carry gives one.
	 */
	readonly rests?: (quest: string) => RestLaid | undefined;
}

/**
 * `carrying` as its carry is given it, staging what `laid` lays of
 * its session's rest as a parked session's park is staged
 * (parked-along.ts). With nothing laid it is `carrying` as it came.
 */
export function restSaid<C extends object>(
	laid: RestLaid | undefined,
	carrying: C,
): C & ParkedCarried {
	return laid === undefined ? carrying : { ...carrying, park: laid };
}

/** What a carry stages and says of a session that doesn't rest: nothing. */
export const NOTHING_STAGED: ParkStaged = {
	said: {} as Required<ParkedHandover>,
	placed: [],
};

/**
 * Stages `resting` in the carry's staging folder `folder`: its
 * warming's carry, to be placed with the done file, and what the
 * done file says of its rest. A carry stages a park first of all and
 * reads what it says last, as the done file's words are gathered, so
 * both words and the file to place are read through to `still` then
 * and not before: both words and the file where it rests still,
 * nothing of either where it doesn't, the staged carry going with
 * the staging folder. Throws where its warming can't be staged, or
 * is more than `largest`, which the share wouldn't take.
 */
export function restStaged(
	resting: Resting,
	folder: string,
	largest: number = SHARE_TAKES,
): ParkStaged {
	const warm =
		resting.warming === undefined
			? undefined
			: warmStaged(folder, resting.warming, largest);
	let rests: boolean | undefined;
	const still = (): boolean => {
		rests ??= resting.still();
		return rests;
	};
	const said = Object.defineProperties(
		{},
		{
			landsParked: {
				enumerable: true,
				get: () => (still() ? true : undefined),
			},
			parked: {
				enumerable: true,
				get: () => (still() ? { ...resting.parked, ...warm } : undefined),
			},
		},
	) as Required<ParkedHandover>;
	return {
		said,
		get placed() {
			return still() && warm !== undefined ? [warm.warm] : [];
		},
	};
}

/**
 * Stages `carry`, a session's warming as taken from its pi
 * (../cache/taken-carry.ts), in the staging folder `folder` under the
 * name a parked landing reads: written by the cache's own writer, so
 * it is gzipped as a landing reads one, then staged as a park's files
 * are, read by whoever reads the done file beside it, and dated when
 * its entry was last refreshed whatever budget it names. Answers what
 * the done file says of it.
 */
function warmStaged(
	folder: string,
	carry: WarmingCarry,
	largest: number,
): Required<Pick<ParkedSaid, "warm" | "warmBytes">> {
	const written = mkdtempSync(join(folder, "warm-"));
	try {
		writeWarmingCarry(written, carry);
		const held = readFileSync(warmingCarryFile(written, carry.sessionId));
		const warmBytes = held.length;
		if (warmBytes > largest) {
			throw new Error(
				`its cache carry is ${warmBytes} bytes, more than the share takes (${largest})`,
			);
		}
		const warm = warmAlong(carry.sessionId);
		stagedAs(folder, warm, held);
		const refreshed = new Date(carry.refreshedAt);
		utimesSync(join(folder, warm), refreshed, refreshed);
		return { warm, warmBytes };
	} finally {
		// The writer's own staging lies in it, and the carry as it wrote it.
		tidyTree(written);
	}
}
