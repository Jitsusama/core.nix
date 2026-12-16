/**
 * What tells a tree is in use on this machine beyond its record's
 * owners: the sessions on the mesh, those their records say nobody
 * closed, the folders sessions and processes stand in, the machine's
 * boot and the node's word. The sweep, tidy and a release all read a
 * tree's use through these, so a rule for what counts as use is made
 * here once and holds for those three. A quest's sealing reads the
 * session records itself and keeps its own day for a parked one
 * (`extensions/quest-workflow/verbs/tree-stood-in.ts`).
 */

import { readdir, readlink } from "node:fs/promises";
import { join } from "node:path";
import {
	busyAmong,
	LOST_HOLDS_FOR_MS,
	presentNow,
	sessionFolders,
} from "../../lib/core/work/busy-among.ts";
import type { UseSigns } from "../../lib/core/work/in-use.ts";
import { SWEEP_NUMBERS } from "../../lib/core/work/sweep-numbers.ts";
import {
	type Booted,
	machineBooted,
} from "../../lib/internal/machine/booted.ts";
import { everyRealmsDir } from "../../lib/internal/paths.ts";
import { sealedReader } from "../../lib/internal/quest/discovery/sealed.ts";
import { sessionsNobodyClosed } from "../../lib/internal/quest/sessions/loaded.ts";
import type { Presence } from "../../lib/mesh/presence.ts";
import { endedHereSign } from "./ended-here.ts";
import { nodeSigns } from "./node-stands.ts";

/**
 * The parked sessions whose folder counted for nothing in a run, by
 * session, each with the rule that left it out: one the mesh or a
 * host's roster still shows is not among them, as its folder counts
 * through that.
 */
export type ParkedPassed = Map<string, "aged" | "sealed">;

/** How many of the sessions left out a run's line names. */
const PARKED_NAMED = 5;

/**
 * What a run's line says of the parked sessions whose folders kept
 * nothing: how many days a park keeps one, how many were past it or on
 * a finished quest, and the first few by id, so whoever finds a tree
 * gone can tell whose folder stopped keeping it. Nothing where there
 * were none.
 */
export function parkedSaid(passed: ParkedPassed): Record<string, unknown> {
	if (passed.size === 0) return {};
	const whys = [...passed.values()];
	return {
		parkedFolders: {
			heldDays: SWEEP_NUMBERS.parkedFolderDays,
			aged: whys.filter((why) => why === "aged").length,
			sealed: whys.filter((why) => why === "sealed").length,
			sessions: [...passed.keys()].sort().slice(0, PARKED_NAMED),
		},
	};
}

/**
 * What tells a tree is in use on this machine beyond its record's
 * owners, for whatever takes trees whose owners have ended. Given
 * `parkedPassed`, it is filled with each parked session whose folder
 * the run left out.
 */
export function useSigns(
	booted: Booted = machineBooted,
	parkedPassed?: ParkedPassed,
): UseSigns {
	// One census for both signs, since each asks every presence again,
	// and one reading of every process's folder for the sweep.
	let present: Promise<readonly Presence[]> | undefined;
	let standing: Promise<string[]> | undefined;
	const onTheMesh = () => {
		present ??= presentNow();
		return present;
	};
	// One reading of each realm's quests for the run, as of the census:
	// the sweep asks the folders again for every tree it is about to
	// take, and each reading signs a realm's whole quest tree.
	const sealed = sealedReader();
	return {
		liveSessions: () => liveSessions(onTheMesh, booted),
		sessionFolders: () =>
			sessionFolders(onTheMesh, {
				sealed,
				passed: (session, why) => parkedPassed?.set(session, why),
			}),
		standingIn: () => {
			standing ??= standingIn();
			return standing;
		},
		busyAmong: (paths) => busyAmong(paths, sealed),
		...bootedAt(),
		...nodeSigns(),
		...endedHereSign(() => liveSessions(onTheMesh, booted)),
	};
}

/**
 * The sessions that still hold their trees, by session id: those on
 * the mesh now, those nobody closed, which restore brings back, and
 * those parked before the machine `booted`, which a wake brings back.
 */
async function liveSessions(
	onTheMesh: () => Promise<readonly Presence[]>,
	booted: Booted,
): Promise<ReadonlySet<string>> {
	const [present, unclosed] = await Promise.all([
		onTheMesh(),
		// A session the machine's shutdown or a closed window took away is
		// one restore brings back, and it comes back to the trees it had;
		// so does one a boot found parked, once it is woken.
		Promise.all(
			everyRealmsDir("state", "quest-workflow").map((dir) =>
				sessionsNobodyClosed(
					join(dir, "sessions"),
					Date.now() - LOST_HOLDS_FOR_MS,
					booted,
				),
			),
		),
	]);
	return new Set([
		...present.map((one) => one.session),
		...unclosed.flatMap((ids) => [...ids]),
	]);
}

/**
 * The working folder of every process the kernel lists, which on a
 * machine without `/proc` is none. Each is read off the event loop,
 * which reading a thousand at once in one step held for 469 ms in a
 * shared host (OSPHT4, 14 November 2026).
 */
async function standingIn(): Promise<string[]> {
	let pids: string[];
	try {
		pids = (await readdir("/proc")).filter((name) => /^\d+$/.test(name));
	} catch {
		// No /proc, as on macOS: the other guards still stand.
		return [];
	}
	const folders = await Promise.all(
		pids.map((pid) =>
			readlink(join("/proc", pid, "cwd")).catch(
				// Ended since the listing, or another user's: nothing to read.
				() => undefined,
			),
		),
	);
	return folders.filter((folder) => folder !== undefined);
}

/**
 * What a run's line says of the boot it judged by: when the machine
 * says it began, or null where it says none, as a Mac whose sysctl
 * gives no answer. A run with none keeps every park marker and every
 * parked session's trees, so the line is where that shows.
 */
export function bootedSaid(
	booted: Booted = machineBooted,
): Record<string, unknown> {
	const at = booted();
	return { booted: at === undefined ? null : new Date(at).toISOString() };
}

/** When this boot began, where the machine will say. */
function bootedAt(): { bootedAt?: number } {
	const at = machineBooted();
	return at === undefined ? {} : { bootedAt: at };
}
