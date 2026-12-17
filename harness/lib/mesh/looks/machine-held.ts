/**
 * What one machine the person works at holds of each ground a landing
 * is held against (grounds.ts): the points of trunk its system's
 * commit holds, and, for the harness's code, the newest point any
 * commit its living sessions run holds.
 *
 * Every reader of reach builds this the same way, so it is built
 * here: the missions count, a session's own reading, the seal and the
 * widget that asks ahead of a reading. One of them asks the host of
 * what is not kept yet and the rest read what is kept
 * (trunk-held.ts).
 *
 * A change to the harness is live on a machine once any living
 * session there runs it, so the code's point in a repository is the
 * newest among the commits those sessions run. Three things can be
 * kept of such a commit in a repository, and each says something
 * else:
 *
 * - a point: the harness is built from that repository, and holds its
 *   trunk as far as that point;
 * - that the repository holds no such commit, of every commit run:
 *   the harness is not built from it, so a change there is held
 *   against the system whatever folder it moved, and the code's
 *   ground stands where the system's does;
 * - nothing yet: not known, which is left out of the deciding and
 *   named, never read as either.
 *
 * Where no living session on the machine says a commit, it has no
 * point on the code's ground at all, and a landing held there is not
 * known on it. That is said of the machine (`noCodeSaid`), since it
 * ends by itself once a session lives there, where a repository no
 * machine builds from never does: the seal holds on the first and
 * lets the second by (undelivered.ts).
 */

import type { BuiltFrom } from "../built-from.ts";
import { codeGround } from "./grounds.ts";
import type { TrunkHeld } from "./reach.ts";
import type { CodeHeld, MachineHeld } from "./reach-read.ts";
import {
	keptOfCommit,
	type RunGh,
	type Trunk,
	trunkHeldBy,
	unansweredOf,
} from "./trunk-held.ts";

/** A machine's points, the grounds with no answer, and the code behind each code point. */
type Held = Pick<MachineHeld, "held" | "unanswered"> & {
	readonly running: readonly CodeHeld[];
};

/**
 * What the code `built`'s living sessions run holds of `trunk`, on
 * the code's ground, beside what its `system` holds of it.
 */
function codeOf(
	dir: string,
	built: BuiltFrom,
	trunk: Trunk,
	system: Pick<MachineHeld, "held" | "unanswered">,
): Held {
	const { repository } = trunk;
	const ground = codeGround(repository);
	const none: Held = { held: [], unanswered: [], running: [] };
	const run = built.code ?? [];
	if (run.length === 0) return none;
	const waiting = run.some(
		(one) => unansweredOf(dir, one.commit, [trunk]).length > 0,
	);
	const newest = run
		.flatMap((one) =>
			keptOfCommit(dir, one.commit)
				.held.filter((point) => point.repository === repository)
				.map((point) => ({ ...one, made: point.made })),
		)
		.sort((a, b) => b.made - a.made)[0];
	const unanswered = waiting ? [ground] : [];
	if (newest !== undefined) {
		const { commit, loaded, made } = newest;
		return {
			held: [{ repository: ground, made }],
			unanswered,
			running: [{ repository, commit, loaded, made }],
		};
	}
	if (waiting) return { ...none, unanswered };
	// No commit run is one of this repository's: the harness is not
	// built from it, and its changes are the system's to hold.
	return {
		held: system.held
			.filter((point) => point.repository === repository)
			.map((point) => ({ repository: ground, made: point.made })),
		unanswered: system.unanswered.includes(repository) ? [ground] : [],
		running: [],
	};
}

/**
 * What `built` holds of each ground of `trunks`, as `dir` keeps it,
 * with no host asked.
 */
export function machineKept(
	dir: string,
	built: BuiltFrom,
	trunks: readonly Trunk[],
): MachineHeld {
	const system = {
		held: keptOfCommit(dir, built.commit).held,
		unanswered: unansweredOf(dir, built.commit, trunks),
	};
	const once = new Map(trunks.map((one) => [one.repository, one]));
	const code = [...once.values()].map((trunk) =>
		codeOf(dir, built, trunk, system),
	);
	const held: TrunkHeld[] = [
		...system.held,
		...code.flatMap((one) => one.held),
	];
	const running = code.flatMap((one) => one.running);
	return {
		machine: built.machine,
		held,
		unanswered: [
			...system.unanswered,
			...code.flatMap((one) => one.unanswered),
		],
		...(running.length > 0 ? { running } : {}),
		...((built.code ?? []).length === 0 ? { noCodeSaid: true as const } : {}),
	};
}

/**
 * What `built` holds of each ground of `trunks`, asking the host
 * through `gh` of what `dir` doesn't keep yet, for its system's
 * commit and for each commit its living sessions run, and keeping
 * what it says. A host that can't be asked now leaves what was kept.
 */
export async function machineAsked(
	dir: string,
	built: BuiltFrom,
	trunks: readonly Trunk[],
	gh: RunGh,
	now: number,
): Promise<MachineHeld> {
	const commits = [
		built.commit,
		...(built.code ?? []).map((one) => one.commit),
	];
	await Promise.all(
		commits.map((commit) => trunkHeldBy(dir, commit, trunks, gh, now)),
	);
	return machineKept(dir, built, trunks);
}
