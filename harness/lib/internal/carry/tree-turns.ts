/**
 * A machine's turns to make a tree, shared by every arrival on it.
 *
 * An arrival makes up to eight of its session's trees together, and
 * each arrival is a process of its own: a machine that four sessions
 * land on at once makes thirty-two, and nothing bounded the sum. What
 * paces carries does so where they leave, and for one pair of
 * machines at a time; several machines emptying onto one each count
 * for themselves. So the bound is kept here, where the trees are
 * made: a folder of turns in the login's runtime folder, one file
 * for each tree a machine makes at once, which an arrival takes
 * before it brings a tree, its fetch or clone and its checkout, and
 * gives back after.
 *
 * A turn is a courtesy to the machine's other sessions, never a
 * lock. A tree is always made: without a turn once it has waited
 * five minutes, once the arrival is told to stop, or where the
 * folder can't be written, each said once. A turn whose process is
 * gone is taken, as is one held longer than any tree takes to make,
 * since a process id is given out again.
 *
 * What it doesn't do: hold the count exactly. Two arrivals that find
 * the same turn left by a dead process may both take it, and one
 * that goes without a turn is counted by nobody. It bounds one
 * account's arrivals, since the runtime folder is a login's own.
 * And it paces nothing else an arrival does, as laying a scratch,
 * nor the work a session does once it starts.
 */

import { randomBytes } from "node:crypto";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join } from "node:path";
import { count } from "../../ui/count.ts";
import { errnoOf } from "../files/errno.ts";
import { runtimeDir, stateDir } from "../paths.ts";
import { isRecord } from "../record.ts";
import { messageOf } from "./message.ts";

/**
 * How many of a session's trees are made together in a worker
 * machine's shared trees. Each is one git checkout, which keeps about
 * one core busy: twelve made together on a machine of 48 cores each
 * took the 19 seconds one takes alone, and eight leave the machine's
 * other sessions theirs.
 */
export const TREES_AT_ONCE = 8;

/**
 * How long a turn is held before it counts as left behind. A tree is
 * made in seconds and its fetches are bounded in minutes, so one held
 * this long is most likely a process that died and whose id another
 * took; a clone that truly takes longer loses its turn and goes on.
 */
const HELD_MOST_MS = 30 * 60_000;

/** How long a tree waits for a turn before it is made without one. */
const WAITED_MOST_MS = 5 * 60_000;

/** How often the turns are looked at while waiting, at least. */
const LOOK_MS = 250;

/** Makes a tree by `work` in the machine's turn, answering as it does. */
export type TreeTurn = <T>(work: () => Promise<T>) => Promise<T>;

/** What a machine's turns are made from. */
export interface TurnsAsked {
	/** Where the turns lie: one file for each that is taken. */
	readonly folder: string;
	/** How many trees the machine makes at once. */
	readonly most: number;
	/** Time, as waiting spends it; a test gives a fake one. */
	readonly clock: { now(): number; sleep(ms: number): Promise<void> };
	/** Aborted once the arrival is told to stop: nothing waits past it. */
	readonly signal?: AbortSignal;
	/** Hears, once each, that trees wait and why one went without a turn. */
	readonly say: (line: string) => void;
}

/**
 * How many trees a machine of `cores` makes at once: half its cores,
 * and never fewer than one arrival makes together, so an arrival
 * alone on a machine is never held by its own trees.
 */
export function mostAtOnce(cores: number): number {
	return Math.max(TREES_AT_ONCE, Math.floor(cores / 2));
}

/** A turn this process took: its file, and what it wrote there. */
interface Taken {
	readonly path: string;
	readonly body: string;
}

/** Whether a process `pid` is there, this account's or another's. */
function runs(pid: number): boolean {
	try {
		process.kill(pid, 0);
		return true;
	} catch (error) {
		// One that may not be signalled is there, and another account's.
		return errnoOf(error) === "EPERM";
	}
}

/**
 * Whether the turn at `path` was left behind: its process is gone, or
 * it was taken longer ago than a tree takes. One given back since is
 * as good as left. One that doesn't read is held: it is being written.
 */
function leftBehind(path: string): boolean {
	let body: string;
	try {
		body = readFileSync(path, "utf8");
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return true;
		throw error;
	}
	let said: unknown;
	try {
		said = JSON.parse(body);
	} catch {
		return false;
	}
	if (!isRecord(said)) return false;
	const { pid, at } = said;
	if (typeof pid !== "number" || typeof at !== "number") return false;
	return Date.now() - at > HELD_MOST_MS || !runs(pid);
}

/** Writes `body` at `path` where nothing lies; whether it did. */
function put(path: string, body: string): boolean {
	try {
		writeFileSync(path, body, { flag: "wx", mode: 0o600 });
		return true;
	} catch (error) {
		if (errnoOf(error) === "EEXIST") return false;
		throw error;
	}
}

/**
 * A turn among `most` in `folder`, taken for this process, or nothing
 * where each is held. Throws where the folder can't be written.
 */
function take(folder: string, most: number): Taken | undefined {
	mkdirSync(folder, { recursive: true, mode: 0o700 });
	// The time is the wall's, since every arrival's process reads it.
	const body = JSON.stringify({
		pid: process.pid,
		at: Date.now(),
		mark: randomBytes(6).toString("hex"),
	});
	for (let turn = 0; turn < most; turn += 1) {
		const path = join(folder, `${turn}.turn`);
		if (put(path, body)) return { path, body };
		if (!leftBehind(path)) continue;
		rmSync(path, { force: true });
		if (put(path, body)) return { path, body };
	}
	return undefined;
}

/** Gives `taken` back, where it is still this process's own. */
function giveBack(taken: Taken): void {
	try {
		// Another arrival may have taken it as left behind: that one is its.
		if (readFileSync(taken.path, "utf8") === taken.body) {
			rmSync(taken.path, { force: true });
		}
	} catch {
		// A turn that can't be given back is taken as left behind, later.
	}
}

/**
 * The turns of a machine, as `asked` names them: a way to make each
 * tree once a turn is free, or without one once it has waited long
 * enough, the arrival is told to stop, or the turns can't be written.
 * Whatever the work answers or throws goes on, and its turn is given
 * back either way.
 */
export function treeTurns(asked: TurnsAsked): TreeTurn {
	const { folder, most, clock, signal } = asked;
	const said = new Set<string>();
	const sayOnce = (kind: string, line: string): void => {
		if (said.has(kind)) return;
		said.add(kind);
		asked.say(line);
	};
	const turn = async (): Promise<Taken | undefined> => {
		const began = clock.now();
		for (;;) {
			try {
				const taken = take(folder, most);
				if (taken !== undefined) return taken;
			} catch (error) {
				sayOnce(
					"unwritten",
					`couldn't take a turn to make a tree, so each is made without one: ${messageOf(error)}`,
				);
				return undefined;
			}
			if (signal?.aborted) return undefined;
			if (clock.now() - began >= WAITED_MOST_MS) {
				sayOnce(
					"waited",
					`a tree waited ${WAITED_MOST_MS / 60_000} minutes for its turn and is made without one.`,
				);
				return undefined;
			}
			sayOnce(
				"waits",
				`its trees wait their turn: this machine is making ${count(most, "tree")} at once, for the arrivals beside this one.`,
			);
			// Arrivals that began waiting together don't all look together.
			await clock.sleep(LOOK_MS + Math.floor(Math.random() * LOOK_MS));
		}
	};
	return async (work) => {
		const taken = await turn();
		try {
			return await work();
		} finally {
			if (taken !== undefined) giveBack(taken);
		}
	};
}

/**
 * This machine's own turns, for an arrival that reads time by `clock`
 * and is told to stop by `signal`: in the login's runtime folder,
 * which goes with the login as every turn in it does, or pi's state
 * where a machine has none. What it says goes where a person reads
 * the arrival, as `pi-carry`'s own lines do.
 */
export function machinesTurns(
	clock: TurnsAsked["clock"],
	signal?: AbortSignal,
): TreeTurn {
	return treeTurns({
		folder: join(runtimeDir() ?? stateDir("carry"), "pi-carry", "tree-turns"),
		most: mostAtOnce(availableParallelism()),
		clock,
		signal,
		say: (line) => process.stderr.write(`pi-carry: ${line}\n`),
	});
}
