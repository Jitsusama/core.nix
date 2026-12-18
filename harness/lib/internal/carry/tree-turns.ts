/**
 * A machine's turns to make a tree, shared by every arrival on it.
 *
 * An arrival makes eight of its session's trees together, or as
 * many as it cuts from a checkout beside one another where that is
 * more, and each arrival is a process of its own: a machine that
 * four sessions land on at once makes thirty-two, and nothing
 * bounded the sum. What
 * paces carries does so where they leave, and for one pair of
 * machines at a time; several machines emptying onto one each count
 * for themselves. So the bound is kept here, where the trees are
 * made: a folder of turns in pi's state, one file for each tree a
 * machine makes at once, which an arrival takes before it brings a
 * tree, its fetch or clone and its checkout, and gives back after.
 *
 * A turn is made whole under another name and linked into place,
 * which only one taker can do, as a reload's turn is
 * (../reload/turn.ts). It names who holds it: the process, the pid
 * namespace that process is counted in, the boot, and when. It is
 * free again once it is given back, once its process is gone, once
 * the machine has booted since, or once it is older than any tree
 * takes to bring. A pid names a process only among those counted with
 * it (../process/pid-namespace.ts), so a turn taken in another
 * namespace than the one asking is never asked after by its pid: it
 * is held until it is given back or grows old.
 *
 * A turn is a courtesy to the machine's other sessions, never a
 * lock. A tree is always made: without a turn once its arrival's
 * trees have waited five minutes, once the arrival is told to stop,
 * where the folder can't be written, or where anything about taking
 * one throws. The wait and the folder are each said once; a stop says
 * nothing, since the arrival ends.
 *
 * What it doesn't do: hold the count exactly. Two arrivals that find
 * the same turn left behind in the same instant may both take it, and
 * a tree brought without a turn is counted by nobody. It bounds the
 * arrivals that share a state folder, so one account's, and a room's
 * where each room keeps its own. A tree made by another road than an
 * arrival takes no turn. And it paces nothing else an arrival does,
 * as laying a scratch, nor the work a session does once it starts.
 */

import { randomBytes } from "node:crypto";
import {
	linkSync,
	mkdirSync,
	readFileSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { availableParallelism } from "node:os";
import { join } from "node:path";
import { count } from "../../ui/count.ts";
import { currentBootToken } from "../boot-token.ts";
import { errnoOf } from "../files/errno.ts";
import { stateDir } from "../paths.ts";
import { pidNamespaceHere } from "../process/pid-namespace.ts";
import { isRecord } from "../record.ts";
import { CATCHING_UP } from "./catching-up.ts";
import { messageOf } from "./message.ts";

/**
 * How many of a session's trees are made together in a worker
 * machine's shared trees. Each is one git checkout, which keeps
 * about one core busy: twelve made together on a machine of 48 cores
 * each took the 19 seconds one takes alone, and eight leave the
 * machine's other sessions theirs. Those cut as worktrees of one
 * checkout go as many as half the machine's cores, where that is
 * more, and share those cores between them (cut-beside.ts,
 * settle-tree.ts's `manyHands`): an arrival that cuts more than
 * eight so makes as many trees together as it cuts, its shared
 * trees still eight of them at the most, and the machine's turns
 * still bound the sum. Such an arrival holds every turn the machine
 * has for the seconds its trees take, and another's trees wait
 * theirs out as they would behind three arrivals of eight.
 */
export const TREES_AT_ONCE = 8;

/**
 * How long a turn is held before it counts as left behind: the hour a
 * tree has to reach origin all told and a quarter beside it for its
 * checkout, so no tree an arrival still brings loses its turn. What
 * it costs: a turn whose holder can't be asked after, or whose pid
 * another process took, is held that long, which costs an arrival
 * its five minutes only where every turn is so held.
 */
export const HELD_MOST_MS = (CATCHING_UP + 15 * 60) * 1000;

/**
 * How long an arrival's trees wait for turns, from when the first of
 * them waits: after it, each still to bring takes a turn where one is
 * free and goes without where none is.
 */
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
	/** Hears, once each, that trees wait and why they go without a turn. */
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

/** Where this machine keeps its turns, one folder for every arrival. */
export function turnsFolder(): string {
	return join(stateDir("carry"), "tree-turns");
}

/** Who holds a turn, as its file says. */
interface Holder {
	readonly pid: number;
	/** The pid namespace its pid is counted in, where one was read. */
	readonly ns?: string;
	/** The boot it was taken under, where one was read. */
	readonly boot?: string;
	/** When it was taken, by the wall's clock. */
	readonly at: number;
}

/**
 * What a turn's file says for a process `pid` taking it at `at`, here
 * and under this boot. The mark tells two turns of one process apart.
 */
export function turnOf(pid: number, at: number): string {
	return JSON.stringify({
		pid,
		ns: pidNamespaceHere(),
		boot: currentBootToken(),
		at,
		mark: randomBytes(6).toString("hex"),
	});
}

/** The holder `body` names, or nothing where it names none. */
function holderIn(body: string): Holder | undefined {
	let said: unknown;
	try {
		said = JSON.parse(body);
	} catch {
		// No turn's own words: nobody holds it.
		return undefined;
	}
	if (!isRecord(said)) return undefined;
	const { pid, ns, boot, at } = said;
	if (typeof pid !== "number" || typeof at !== "number") return undefined;
	return {
		pid,
		at,
		...(typeof ns === "string" ? { ns } : {}),
		...(typeof boot === "string" ? { boot } : {}),
	};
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
 * Whether a pid counted in the namespace `ns` names its process to
 * this one: where both are counted in the same, or on a machine that
 * keeps no such namespaces.
 */
function countedHere(ns: string | undefined): boolean {
	const here = pidNamespaceHere();
	return ns === here && (here !== undefined || process.platform !== "linux");
}

/**
 * How the turn at `path` stands at `now`: free, held, or left behind,
 * which is one that names no holder, one too old or dated too far
 * ahead, one of an earlier boot, and one whose process is gone where
 * its pid can be asked after here. Throws where it can't be read.
 */
function standing(path: string, now: number): "free" | "held" | "left" {
	let body: string;
	try {
		body = readFileSync(path, "utf8");
	} catch (error) {
		if (errnoOf(error) === "ENOENT") return "free";
		throw error;
	}
	const holder = holderIn(body);
	// A turn is linked whole, so one that names nobody is not half written.
	if (holder === undefined) return "left";
	// Either side of now, so a clock set back holds nobody for good.
	if (Math.abs(now - holder.at) > HELD_MOST_MS) return "left";
	const boot = currentBootToken();
	if (holder.boot !== undefined && boot !== undefined && holder.boot !== boot) {
		return "left";
	}
	if (!countedHere(holder.ns)) return "held";
	return runs(holder.pid) ? "held" : "left";
}

/** Removes `path`, where it is there. */
function removed(path: string): void {
	try {
		unlinkSync(path);
	} catch (error) {
		if (errnoOf(error) !== "ENOENT") throw error;
	}
}

/** A turn this process took: its file, and what it wrote there. */
interface Taken {
	readonly path: string;
	readonly body: string;
}

/**
 * A turn among `most` in `folder`, taken for this process, or nothing
 * where each is held. Throws where the folder can't be read or
 * written.
 */
function take(folder: string, most: number): Taken | undefined {
	mkdirSync(folder, { recursive: true, mode: 0o700 });
	// The time is the wall's, since every arrival's process reads it.
	const now = Date.now();
	const places = Array.from({ length: most }, (_, turn) => {
		const path = join(folder, `${turn}.turn`);
		return { path, stands: standing(path, now) };
	});
	// Looked at before anything is written: a tree that waits writes
	// nothing each time it looks.
	if (places.every((place) => place.stands === "held")) return undefined;
	const body = turnOf(process.pid, now);
	const mine = join(
		folder,
		`${process.pid}-${randomBytes(6).toString("hex")}.taking`,
	);
	writeFileSync(mine, body, { mode: 0o600 });
	try {
		for (const { path, stands } of places) {
			if (stands === "held") continue;
			// Only one read as left behind is cleared: one read as free is
			// left alone, so no taker clears the turn another just took.
			if (stands === "left") removed(path);
			try {
				linkSync(mine, path);
				return { path, body };
			} catch (error) {
				// Another arrival got this one; anything else is a folder
				// that can't keep turns.
				if (errnoOf(error) !== "EEXIST") throw error;
			}
		}
		return undefined;
	} finally {
		try {
			removed(mine);
		} catch {
			// Left under its own name, which no arrival reads as a turn.
		}
	}
}

/** Gives `taken` back, where it is still this process's own. */
function giveBack(taken: Taken): void {
	try {
		// Another arrival may have taken it as left behind: that one is its.
		if (readFileSync(taken.path, "utf8") === taken.body) removed(taken.path);
	} catch {
		// A turn that can't be given back is taken as left behind, later.
	}
}

/**
 * The turns of a machine, as `asked` names them: a way to make each
 * tree once a turn is free, or without one once the arrival's trees
 * have waited long enough, the arrival is told to stop, or a turn
 * can't be taken. Whatever the work answers or throws goes on, and
 * its turn is given back either way.
 */
export function treeTurns(asked: TurnsAsked): TreeTurn {
	const { folder, most, clock, signal } = asked;
	const said = new Set<string>();
	const sayOnce = (kind: string, line: string): void => {
		if (said.has(kind)) return;
		said.add(kind);
		asked.say(line);
	};
	// One wait for the whole arrival, from when its first tree waits: a
	// session waits on every tree of it, not on each by itself.
	let waitsUntil: number | undefined;
	const turn = async (): Promise<Taken | undefined> => {
		for (;;) {
			try {
				const taken = take(folder, most);
				if (taken !== undefined) return taken;
			} catch (error) {
				sayOnce(
					"unwritten",
					`couldn't take a turn to make a tree in ${folder}, so each is made without one: ${messageOf(error)}`,
				);
				return undefined;
			}
			if (signal?.aborted) return undefined;
			waitsUntil ??= clock.now() + WAITED_MOST_MS;
			if (clock.now() >= waitsUntil) {
				sayOnce(
					"waited",
					`its trees waited ${WAITED_MOST_MS / 60_000} minutes for a turn, so each still to make is made without one where none is free.`,
				);
				return undefined;
			}
			sayOnce(
				"waits",
				`its trees wait their turn: each of this machine's ${count(most, "turn")} to make a tree is taken, as ${folder} holds them.`,
			);
			// Arrivals that began waiting together don't all look together.
			await clock.sleep(LOOK_MS + Math.floor(Math.random() * LOOK_MS));
		}
	};
	return async (work) => {
		let taken: Taken | undefined;
		try {
			taken = await turn();
		} catch {
			// Whatever was thrown in saying or in waiting, the tree is made.
		}
		try {
			return await work();
		} finally {
			if (taken !== undefined) giveBack(taken);
		}
	};
}

/**
 * This machine's own turns, for an arrival that reads time by `clock`
 * and is told to stop by `signal`: in pi's state, one folder whatever
 * runtime folder an arrival's environment names or leaves unnamed.
 * What it says goes where a person reads the arrival, as `pi-carry`'s
 * own lines do.
 */
export function machinesTurns(
	clock: TurnsAsked["clock"],
	signal?: AbortSignal,
): TreeTurn {
	return treeTurns({
		folder: turnsFolder(),
		most: mostAtOnce(availableParallelism()),
		clock,
		signal,
		say: (line) => process.stderr.write(`pi-carry: ${line}\n`),
	});
}
