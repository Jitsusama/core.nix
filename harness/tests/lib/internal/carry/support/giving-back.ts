/**
 * A machine a session was carried from with two trees and came back
 * to, having released one where it had gone, for the tests of what
 * its next carry from there lets go
 * (tests/lib/internal/carry/given-back.test.ts), through real git.
 */

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect } from "vitest";
import type { HeldTree } from "../../../../../lib/core/work/broker.ts";
import { createTreeMemory } from "../../../../../lib/core/work/memory.ts";
import { arrivedDir } from "../../../../../lib/internal/carry/arrived-by.ts";
import {
	type CarriedAway,
	carryAway,
} from "../../../../../lib/internal/carry/carry-away.ts";
import { noteArrival } from "../../../../../lib/internal/carry/given-back.ts";
import {
	doneFileOf,
	type Handover,
	readHandover,
} from "../../../../../lib/internal/carry/handover.ts";
import {
	type LeftBy,
	leftBy,
	leftDir,
} from "../../../../../lib/internal/carry/left-by.ts";
import { runsAgain } from "../../../../../lib/internal/carry/quest-here.ts";
import { releasedDir } from "../../../../../lib/internal/carry/released.ts";
import { stateDir } from "../../../../../lib/internal/paths.ts";
import { sessionRegistryDir } from "../../../../../lib/internal/quest/sessions/loaded.ts";
import { currentProcessIdentity } from "../../../../../lib/internal/quest/sessions/process-liveness.ts";
import { treeRecordDir } from "../../../../../lib/internal/work-records.ts";
import { git } from "../../../../support/git-fixture.ts";
import { exec, folder, removeAll } from "./machines.ts";
import { SESSION, worktreeIn } from "./settling.ts";

/** The folders a test's machines stand in, removed after it. */
const made: string[] = [];

/** Takes away each machine a test made and what it wrote in this one's state. */
export function clearGivenBack(): void {
	removeAll(made);
	for (const dir of [
		treeRecordDir(),
		releasedDir(),
		arrivedDir(),
		leftDir(),
		sessionRegistryDir(),
		stateDir("carry-settle"),
	]) {
		rmSync(dir, { recursive: true, force: true });
	}
}

export const HYPHA = "QEST-20261218-A";

/** The tree the session gave back, as a done file names it, and the one it kept. */
export const GIVEN = "~/trees/app-given";
export const KEPT = "~/trees/app-topic";
export const BOTH = [GIVEN, KEPT];

/** One machine's places: its home, the hypha's handover, and two trees. */
export interface Here {
	readonly home: string;
	/** This machine's handover folder for the hypha. */
	readonly from: string;
	/** The other machine's, where the done file the session came back by lies. */
	readonly others: string;
	/** The tree the session still holds. */
	readonly kept: string;
	/** The tree it released where it came back from. */
	readonly given: string;
}

/** Carries `trees` of the session away from `at`, which runs in `cwd`. */
export function carried(
	at: Here,
	trees: readonly string[] = [at.kept, at.given],
	cwd: string = at.home,
): Promise<CarriedAway> {
	return carryAway({
		exec,
		into: at.from,
		home: at.home,
		quest: HYPHA,
		session: { id: SESSION, cwd },
		trees,
	});
}

/** Has this machine's records name the session on the tree at `path`, and `owners` hold it. */
export function holds(
	path: string,
	owners: NonNullable<HeldTree["owners"]> = [],
): void {
	createTreeMemory(treeRecordDir()).remember({
		identity: { key: `held-${path.split("/").at(-1)}`, shareable: false },
		path,
		providerId: "git",
		sessions: [SESSION],
		...(owners.length === 0 ? {} : { owners: [...owners] }),
	});
}

/**
 * A machine the session was carried from with two trees, both of
 * which its records still name it on: what its first carry left.
 * `shaped` is done to the tree it will give back before that carry.
 */
export async function left(
	shaped: (given: string) => void = () => {},
): Promise<Here> {
	const home = folder(made, "home");
	const kept = await worktreeIn(made, home);
	const given = join(home, "trees", "app-given");
	await git(
		join(home, "src", "app"),
		"worktree",
		"add",
		"-q",
		"-b",
		"given",
		given,
	);
	shaped(given);
	const handover = join(folder(made, "scratch"), HYPHA, "handover");
	const at: Here = {
		home,
		from: join(handover, "kestrel"),
		others: join(handover, "osprey"),
		kept,
		given,
	};
	await carried(at);
	holds(kept);
	holds(given);
	return at;
}

/** Has the session's record here name a process this machine runs: this one. */
export function runsHere(): void {
	const own = currentProcessIdentity();
	if (own === undefined) throw new Error("this process can't be read");
	mkdirSync(sessionRegistryDir(), { recursive: true });
	writeFileSync(
		join(sessionRegistryDir(), `${SESSION}.json`),
		JSON.stringify({
			sessionId: SESSION,
			instanceId: "i-1",
			cwd: "/home/w",
			quest: HYPHA,
			openedAt: "2026-12-18T00:00:00.000Z",
			process: own,
		}),
	);
	expect(
		runsAgain(sessionRegistryDir(), SESSION),
		"a pi here runs the session, so this case tests something",
	).toBe(true);
}

/** The done file this machine's carry of the session wrote. */
export function own(at: Here): Handover {
	const done = readHandover(doneFileOf(at.from, SESSION));
	if (done === undefined) throw new Error("the carry wrote no done file");
	return done;
}

/** A time `ms` after the one `done` says it was written. */
export const after = (done: Handover, ms: number): string =>
	new Date(Date.parse(String(done.at)) + ms).toISOString();

/** The done file of the other machine's the session comes back by, `over` laid over it. */
export function cameBy(at: Here, over: Partial<Handover> = {}): Handover {
	const mine = own(at);
	return {
		...mine,
		trees: mine.trees.filter(({ path }) => path !== GIVEN),
		released: [{ path: GIVEN, carry: String(mine.at) }],
		at: after(mine, 60_000),
		...over,
	};
}

/**
 * Has the session come back by a done file of the other machine's
 * that brought the tree it kept and says it released the other, of
 * this machine's own carry, and its arrival here write down what it
 * took and was told; `over` laid over what that done file says.
 */
export function cameBack(at: Here, over: Partial<Handover> = {}): void {
	noteArrival({
		handover: cameBy(at, over),
		home: at.home,
		took: [{ at: at.kept, named: KEPT }],
	});
}

/** What this machine wrote down of its last carry of the session. */
export function notedHere(): LeftBy {
	const noted = leftBy(SESSION);
	if (noted === undefined) throw new Error("the carry wrote nothing down");
	return noted;
}

/** The trees `carry`'s done file names. */
export const named = (carry: CarriedAway): string[] =>
	carry.handover.trees.map(({ path }) => path).sort();

/** The lines this machine's record of its settles holds. */
export const recordedHere = (): Record<string, unknown>[] => {
	try {
		return readFileSync(join(stateDir("carry-settle"), "shed.jsonl"), "utf8")
			.split("\n")
			.filter((line) => line !== "")
			.map((line) => JSON.parse(line));
	} catch {
		// No settle wrote any.
		return [];
	}
};
