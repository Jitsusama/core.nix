/**
 * Which of a quest's changes on trunk have reached a machine the
 * person works at, which are merged and no more, and which nothing
 * here can tell.
 *
 * A trunk is one line of merges, each made after the one before, so a
 * machine built from a commit holds every merge made no later than
 * the newest point of trunk that commit holds, and none made after
 * it. That point's time is read once a commit from the change's host
 * (trunk-held.ts); here it is only compared. A merge is reached when
 * it was made no later than that point, and merged only when after.
 *
 * What is not known is never said as not reached. A change in a
 * repository no machine here is built from is not known: its merge
 * may be live by a road this record doesn't see, as a deploy is. So
 * is one whose host said no time it merged, unless it was read as
 * merged before the point was made, since it merged no later than it
 * was read so.
 *
 * A machine's system holding a merge is not every program on it
 * running it: a session runs the harness it started with until it
 * reloads. So a landing is held against a ground by what it moved
 * (grounds.ts): the system's, the code its machine's living sessions
 * run, or both, and it is reached once every one of them holds it.
 *
 * One thing reads too soon and is left. A change that was merged and
 * then undone by a later merge reads as reached once the machine
 * holds both.
 */

import { groundsOf } from "./grounds.ts";
import {
	landingsOf,
	type OnTrunk,
	type OwnChange,
	repositoryOf,
} from "./own-landed.ts";

/** The newest point of a repository's trunk that a machine holds on one ground. */
export interface TrunkHeld {
	/**
	 * The ground: the repository, as a change's URL names it
	 * (own-landed.ts), for what the machine's system holds, or the
	 * harness's code in it for what its living sessions run
	 * (grounds.ts).
	 */
	readonly repository: string;
	/** When that point of trunk was made, in milliseconds. */
	readonly made: number;
}

/** How far a landing is known to have come. */
export type Reach = "reached" | "merged-only" | "unknown";

/** One of a quest's changes on trunk, and how far it has come. */
export interface Landed extends OnTrunk {
	readonly reach: Reach;
}

/** The landings of a record, by how far each has come. */
export interface ReachCount {
	readonly reached: number;
	readonly mergedOnly: number;
	readonly unknown: number;
}

/**
 * The oldest point each repository's trunk is held at among `held`:
 * where several machines are built from one repository, a merge has
 * reached the person once the machine furthest behind holds it.
 */
function oldestHeld(held: readonly TrunkHeld[]): ReadonlyMap<string, number> {
	const oldest = new Map<string, number>();
	for (const { repository, made } of held) {
		if (!Number.isFinite(made)) continue;
		const before = oldest.get(repository);
		if (before === undefined || made < before) oldest.set(repository, made);
	}
	return oldest;
}

/** How far `landing` has come on one ground, by the point its trunk is held at there. */
function reachOn(landing: OnTrunk, made: number | undefined): Reach {
	if (made === undefined) return "unknown";
	if (landing.at <= made) return "reached";
	return landing.seen ? "unknown" : "merged-only";
}

/**
 * How far `landing` has come over every ground it is held against:
 * reached where each holds it, merged only where one is known not
 * to, and else not known.
 */
function reachOf(landing: OnTrunk, oldest: ReadonlyMap<string, number>): Reach {
	const { url, stands } = landing.change;
	const on = groundsOf(repositoryOf(url), stands?.moves).map((ground) =>
		reachOn(landing, oldest.get(ground)),
	);
	if (on.includes("merged-only")) return "merged-only";
	return on.includes("unknown") ? "unknown" : "reached";
}

/**
 * Each of `changes` kept as on trunk (own-landed.ts), with how far it
 * has come by what the machines hold of each ground's trunk, `held`.
 * With nothing held, every landing is not known.
 */
export function landingsReached(
	changes: readonly OwnChange[],
	held: readonly TrunkHeld[],
): Landed[] {
	const oldest = oldestHeld(held);
	return landingsOf(changes).map((landing) => ({
		...landing,
		reach: reachOf(landing, oldest),
	}));
}

/**
 * How many of `landed` reached trunk at or after `since`, where one is
 * given, by how far each has come. A `since` that is no time bounds
 * nothing, as the count of landings takes it (own-landed.ts).
 */
export function reachCounted(
	landed: readonly Landed[],
	since?: number,
): ReachCount {
	const from = Number.isFinite(since) ? since : undefined;
	const within = landed.filter((one) => from === undefined || one.at >= from);
	const count = (reach: Reach) =>
		within.filter((one) => one.reach === reach).length;
	return {
		reached: count("reached"),
		mergedOnly: count("merged-only"),
		unknown: count("unknown"),
	};
}
