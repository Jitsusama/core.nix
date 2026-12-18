/**
 * How long the files of a carry are given to cross to the machine they
 * are for, as both ends count it: the arrival that waits for them, and
 * the machine they left, which says until then that the session's
 * arrival may still be under way.
 *
 * Both count by the bytes still to come, at the slowest a file is taken
 * to cross. Each end once counted by the clock as well, twenty minutes
 * on the machine a session left and four hours where it arrives, sized
 * while a carry's file was held to 64 MiB: by the one rate on record a
 * file of 150 MiB crosses in half an hour, past the first, and at the
 * slowest one of 512 MiB crosses in eight and a half, past the second.
 * So a longer log gets a longer wait, and a share that stopped is
 * waited on as long as one that is slow: a file lands whole or not at
 * all, so nothing tells the two apart.
 *
 * The archive of a hypha's scratch is waited for so only while the
 * session's file or a tree's is still to come. Once those are whole
 * it is given {@link SCRATCH_ALONE_WAIT_MS} and the arrival comes on
 * without it, told its size: a session runs without its scratch, a
 * share that holds a file back says so nowhere, and an arrival once
 * waited hours on an archive that never came. One that comes later
 * is laid by `pi-carry lays`, which the session's pi asks as a run
 * of it begins and as that run goes on to another turn
 * (scratch-late.ts), so the minute is all it is given however slowly
 * the other files came. On 17 December 2026 a session whose 28.6 MB
 * log took 25 minutes to cross from a paced machine started some 13
 * minutes after that log landed, held on a 449 MB archive that the
 * log's pace had given seven hours. What the minute costs: a session
 * begins without its notes and labs, told so, until the turn after
 * the archive lands, and one that takes no turn stands without them.
 *
 * The bundle of a tree's other local branches is spared too, and for
 * the same cause: a tree stands without them, told which didn't come
 * (arrive-branches.ts), and a bundle that never came would otherwise
 * cost the session its arrival. Nothing takes one that comes later;
 * its tree's line says where it lands. So where one is among what an
 * arrival lacks it is given the minute, or twice what the bytes
 * lacked would take at the pace the other files were seen to come at
 * where that is longer: a share sends several files at once, so the
 * pace of a log that came says how far the rest has got. An arrival
 * that saw no other file come since it read the done file has no
 * pace to read, as one begun after they crossed or one whose done
 * file stopped reading and read again, and gives the minute alone.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { archiveStands, holdsNoFile, type Stands } from "./archive-stands.ts";
import { ARRIVAL_WAIT_MS } from "./carried-join.ts";
import {
	doneFileOf,
	type Handover,
	handoverOf,
	readHandover,
	sizeIn,
	treeFiles,
} from "./handover.ts";
import { ARCHIVE_ABSENT, archiveNamedIn } from "./scratch-laid.ts";
import { takenBefore } from "./scratch-taken.ts";

const MIB = 1024 * 1024;

/**
 * How long the files a done file names are given from when the last of
 * them came, before the bytes still to come are counted in.
 */
const STILL_WAIT_MS = 5 * 60_000;

/**
 * The slowest a file is taken to cross, a MiB a minute, as the time a
 * byte still to come is given. On 7 December a room took a hub's 31 MB
 * session file at under 5 MB a minute, another record crossing beside
 * it, and its arrival gave up at ten minutes with the file on its way.
 */
const SLOWEST_MS_A_BYTE = 60_000 / MIB;

/**
 * The longest an arrival waits for files that could all have crossed
 * in less: ones that keep coming, each a little before its time is up.
 */
const LONGEST_WAIT_MS = 4 * 60 * 60_000;

/**
 * The most bytes one shared folder holds, which is the most a carry's
 * files can be: a done file lies where a fenced command writes, and
 * its sizes are its own word.
 */
const MOST_SHARED_BYTES = 4096 * MIB;

/**
 * How long the archive of a scratch is given once it is all an
 * arrival lacks, from when the last other file came, and the least
 * the bundle of a tree's other branches is. On 16 December a 148 MiB
 * archive lay where it was going 4.3 seconds after its done file was
 * written.
 */
const SCRATCH_ALONE_WAIT_MS = 60_000;

/**
 * How many times over the bundle of a tree's other branches is given
 * what the bytes lacked would take at the pace the other files were
 * seen to come at: a share sends files side by side, each at a part
 * of its link.
 */
const PACE_TIMES = 2;

/**
 * How long `bytes` are given to cross, at the slowest: no longer than
 * the most a shared folder holds would be, whatever is claimed.
 */
export function crossingTakes(bytes: number): number {
	return Math.min(bytes, MOST_SHARED_BYTES) * SLOWEST_MS_A_BYTE;
}

/** Each file `handover` names beside it for its session and its trees. */
function ownIn(handover: Handover): string[] {
	return [
		...(handover.sessionFile === undefined ? [] : [handover.sessionFile]),
		...handover.trees.flatMap(treeFiles),
	];
}

/**
 * Each file `handover` names beside it: its session's, its trees',
 * and the archive of its quest's scratch.
 */
export function namedIn(handover: Handover): string[] {
	const archive = archiveNamedIn(handover);
	return [...ownIn(handover), ...(archive === undefined ? [] : [archive])];
}

/**
 * Each file `handover` names that isn't in `from`, its handover
 * folder, by name. The archive of its scratch is one of them while
 * no file stands under its name at the size its done file gives it
 * that its own packing wrote
 * (archive-stands.ts), but for one that holds nothing by its done
 * file, and one an earlier arrival's record says was laid whole and
 * then taken away (scratch-taken.ts): an arrival waits for neither,
 * no more than for a file that is there. A name its done file gives
 * its log or a tree too is looked for as theirs is.
 */
export function lackingIn(handover: Handover, from: string): string[] {
	const archive = archiveNamedIn(handover);
	const own = ownIn(handover);
	const lacking = own.filter((name) => !existsSync(join(from, name)));
	if (archive === undefined) return lacking;
	if (own.includes(archive)) {
		return existsSync(join(from, archive)) ? lacking : [...lacking, archive];
	}
	const spared =
		holdsNoFile(handover) || takenBefore(handover, from) !== undefined;
	const stands = archiveStands(handover, from, archive) === "stands";
	return spared || stands ? lacking : [...lacking, archive];
}

/**
 * What an arrival by `handover` comes without, where it comes
 * without all it still lacks of the files `lacking`: `archive` where
 * that is the archive of its hypha's scratch alone, which is laid
 * where it lands later, and `others`, with the bytes its done file
 * gives them, where the bundle of a tree's other local branches is
 * among it, which nothing takes later. A name its done file gives
 * its log or a tree too is neither: a done file is a fenced
 * command's to write, and that file is one the session stops for.
 * False where it lacks nothing or any other file. A session comes
 * whole without those two, told so, where its log and trees would
 * stop it, so they alone are waited for by {@link waitsUntil}'s
 * shorter rules.
 */
export function comesWithout(
	handover: Handover,
	lacking: readonly string[],
): Spared | false {
	const archive = archiveNamedIn(handover);
	const bundles = new Set(handover.trees.map((tree) => tree.others?.bundle));
	bundles.delete(undefined);
	const stops = new Set([
		handover.sessionFile,
		...handover.trees.flatMap((tree) => [tree.bundle, tree.patch]),
	]);
	const spared = (name: string) =>
		(name === archive || bundles.has(name)) && !stops.has(name);
	if (lacking.length === 0 || !lacking.every(spared)) return false;
	const others = lacking.filter((name) => bundles.has(name));
	if (others.length === 0) return "archive";
	return { others: owedFor(handover, others) ?? 0 };
}

/**
 * The bytes `handover` says the files `names` hold, or nothing where
 * it sizes none of them.
 */
export function owedFor(
	handover: Handover,
	names: readonly string[],
): number | undefined {
	const sizes = names.flatMap((name) => {
		const size = sizeIn(handover, name);
		return size === undefined ? [] : [size];
	});
	return sizes.length === 0
		? undefined
		: sizes.reduce((sum, size) => sum + size, 0);
}

/**
 * What an arrival comes without ({@link comesWithout}): the archive
 * of its scratch alone, or the bundles of its trees' other branches,
 * of that many bytes by its done file.
 */
export type Spared = "archive" | { readonly others: number };

/** Where an arrival's wait for the files its done file names stands. */
export interface Waited {
	/** When it began to wait, in epoch milliseconds. */
	readonly start: number;
	/** When its done file was last read anew, its start where not said. */
	readonly known?: number;
	/** When its done file was first read, or a file it names last came. */
	readonly came: number;
	/** The least it waits from its start, unless it comes without all it lacks. */
	readonly least: number;
	/** The bytes still to come, none where its done file sizes none. */
	readonly owed: number;
	/** The most bytes it lacked at any look so far. */
	readonly most: number;
	/** What it comes without, where that is all it lacks ({@link comesWithout}). */
	readonly alone?: Spared | false;
}

/**
 * When an arrival gives up on the files its done file names, and
 * whether that is the longest it waits rather than the time the bytes
 * still to come were given. The longest is {@link LONGEST_WAIT_MS}, or
 * the time all it lacked at first was given where that is longer: a
 * file as large as a share takes is given its whole crossing, and
 * files that keep coming are waited on no longer than that. Where
 * the archive of its scratch is all it lacks, it gives up on that a
 * minute after the last other file came, whatever their pace. Where
 * a tree's other branches are among all it lacks, later only where
 * it saw other files come, by twice what their bundles' bytes take
 * at that pace, and never later than those are given at the
 * slowest: an archive lacked beside them buys them no longer, since
 * its own wait is the minute it has once they are in.
 */
export function waitsUntil(waited: Waited): {
	readonly until: number;
	readonly longest: boolean;
} {
	const { start, came, least, owed, most } = waited;
	if (waited.alone === "archive") {
		return { until: came + SCRATCH_ALONE_WAIT_MS, longest: false };
	}
	if (waited.alone) {
		const seen = most - owed;
		const took = came - (waited.known ?? start);
		const { others } = waited.alone;
		const paced = seen > 0 ? (PACE_TIMES * others * took) / seen : 0;
		const given = Math.min(crossingTakes(others), paced);
		return {
			until: came + Math.max(SCRATCH_ALONE_WAIT_MS, given),
			longest: false,
		};
	}
	const lacking = Math.max(
		start + least,
		came + STILL_WAIT_MS + crossingTakes(owed),
	);
	const cap =
		start + Math.max(LONGEST_WAIT_MS, STILL_WAIT_MS + crossingTakes(most));
	return { until: Math.min(cap, lacking), longest: cap < lacking };
}

/**
 * Why the archive `name` of `handover` wasn't laid where it isn't
 * beside its done file as the arrival lays it: the size its done
 * file gives it, which is the leaving session's word, so the session
 * knows what it lacks, and what lays one that lands later
 * (scratch-late.ts): the program is named and not the session's pi,
 * which asks it only where it runs a harness that knows to. Where a
 * file of `other` bytes holds its name, or `another` packing's of
 * its size (archive-stands.ts), that is said too, so whoever reads
 * it knows the file there was left alone.
 */
export function absentSaid(
	handover: Handover,
	name: string,
	stands?: Stands,
): string {
	const bytes = sizeIn(handover, name);
	const size =
		bytes === undefined
			? "of a size its done file doesn't say"
			: `${bytes < MIB ? `${bytes} bytes` : `${(bytes / MIB).toFixed(1)} MiB`} by its done file`;
	const lands = "lands later `pi-carry lays` lays it";
	const left = "and was left as it lies, and where the archive";
	if (stands === "another") {
		return `${ARCHIVE_ABSENT}, ${size}: the file under its name is another packing's, by the stamp its first entry carries, ${left} ${lands}`;
	}
	return typeof stands === "object"
		? `${ARCHIVE_ABSENT}, ${size}: the file under its name holds ${stands.other} bytes ${left} ${lands}`
		: `${ARCHIVE_ABSENT}, ${size}, and where it ${lands}`;
}

/**
 * The bytes the newest carry of `session` from `here` sent, by the
 * done file it left in a handover of one of `quests`, or nothing where
 * none of them sizes a file: an older harness's, or one set aside.
 */
export function sentFrom(
	workspaces: string,
	here: string,
	session: string,
	quests: readonly string[],
): number | undefined {
	const sent = quests.flatMap((quest) => {
		const handover = readHandover(
			doneFileOf(handoverOf(workspaces, quest, here), session),
		);
		const bytes =
			handover === undefined ? undefined : owedFor(handover, namedIn(handover));
		return bytes === undefined ? [] : [bytes];
	});
	return sent.length === 0 ? undefined : Math.max(...sent);
}

/**
 * How long the machine `here` follows the arrival of a `session` it
 * carried for `quests`: {@link ARRIVAL_WAIT_MS}, and the time what the
 * carry sent is given to cross, so the wait here ends no sooner than
 * the one where it arrives. Until then a start here is told its
 * arrival may still be under way; after it, only that nothing says
 * where it runs, which reads as leave to open it here beside a copy
 * still on its way. The cost is a carry that died saying nothing being
 * followed that much longer.
 */
export function followedFor(
	workspaces: string,
	here: string,
	session: string,
	quests: readonly string[],
): number {
	const sent = sentFrom(workspaces, here, session, quests);
	return ARRIVAL_WAIT_MS + crossingTakes(sent ?? 0);
}
