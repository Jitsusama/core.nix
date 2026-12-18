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
 * lies beside the done file as a parked session's does, written by
 * the cache's own writer so the file's time says when its entry was
 * last refreshed, which is what a neighbour reads to know it is due.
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
 * ({@link restSaid}); a run that starts while a tree packs is ended
 * for the carry, which breaks its rest. The second read is why the two words are read
 * through the carry it is given rather than handed it as values:
 * carry-away.ts gathers a done file's words in one place, and a word
 * that came while a tree packed must not be slept through.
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
 *   be two keys: the landing lays no carry for it, so one that then
 *   rests past the hour wakes to a cold cache.
 */

import { statSync, utimesSync } from "node:fs";
import { mkdir, mkdtemp, rename } from "node:fs/promises";
import { join } from "node:path";
import { nodeMachine, type OrderedCarry } from "../../mesh/steer-who.ts";
import {
	type WarmingCarry,
	warmingCarryFile,
	writeWarmingCarryOff,
} from "../cache/warming-carry.ts";
import { removeTreeOff } from "../files/remove-tree.ts";
import { landsParkedSaid } from "./arrival-takes.ts";
import {
	type ParkedCarried,
	type ParkedSaid,
	stagingOfPack,
	warmAlong,
} from "./parked-along.ts";
import { handoverMade } from "./stage.ts";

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

/** What a session leaving at rest laid for its done file to say. */
export interface RestLaid {
	/** The two words, said only where it rests still. */
	readonly said: Required<ParkedCarried>;
	/** Whether it rests still, asked once, as its done file's words are gathered. */
	readonly still: () => boolean;
}

/** What a carry is given of its session's rest. */
export interface RestFrom {
	/**
	 * Lays what a park keeps for a session leaving `quest`'s handover at
	 * rest, before its log is staged; nothing where it doesn't rest.
	 * Only an ordered carry gives one.
	 */
	readonly rests?: (quest: string) => Promise<RestLaid | undefined>;
}

/**
 * `carrying` as its carry is given it, with what `laid` says of its
 * rest read as its done file's words are gathered and not before:
 * both words where it rests still, and neither where it doesn't.
 * With nothing laid it is `carrying` as it came.
 */
export function restSaid<C extends object>(
	laid: RestLaid | undefined,
	carrying: C,
): C & ParkedCarried {
	if (laid === undefined) return carrying;
	let rests: boolean | undefined;
	const still = (): boolean => {
		rests ??= laid.still();
		return rests;
	};
	return Object.defineProperties(
		{ ...carrying },
		{
			landsParked: {
				enumerable: true,
				get: () => (still() ? laid.said.landsParked : undefined),
			},
			parked: {
				enumerable: true,
				get: () => (still() ? laid.said.parked : undefined),
			},
		},
	);
}

/**
 * Lays `carry`, a session's warming as taken from its pi
 * (../cache/taken-carry.ts), beside the done file in the handover
 * `into`: written by the cache's own writer, so it is gzipped and its
 * owner's alone, dated here when its entry was last refreshed
 * whatever budget it names, and placed whole by one rename. Answers
 * what the done file says of it.
 */
export async function warmLaid(
	into: string,
	carry: WarmingCarry,
): Promise<Pick<ParkedSaid, "warm" | "warmBytes">> {
	handoverMade(into);
	const staging = stagingOfPack(into);
	await mkdir(staging, { recursive: true, mode: 0o700 });
	const folder = await mkdtemp(join(staging, "warm-"));
	const written = warmingCarryFile(folder, carry.sessionId);
	try {
		await writeWarmingCarryOff(folder, carry);
		const refreshed = new Date(carry.refreshedAt);
		utimesSync(written, refreshed, refreshed);
		const warmBytes = statSync(written).size;
		const warm = warmAlong(carry.sessionId);
		await rename(written, join(into, warm));
		return { warm, warmBytes };
	} finally {
		// The writer's own staging lies in it, and the carry where it failed.
		await removeTreeOff(folder).catch(() => {
			// Left in the scratch's tmp: whether it was laid is what is said.
		});
	}
}
