/**
 * Ending the owner rows whose process is gone, from the one place that
 * can see it.
 *
 * A fence's pi counts its pids in a namespace of its own, so the row
 * it leaves on a tree's record names a process no other fence can see:
 * to a session started anew in another fence that row reads «unknown»
 * for good, never gone. Such a session was refused the worktree as
 * another's, and a release left it standing. On one cloud machine on
 * 16 December, 50 of 60 rows named a process that had gone, on 47
 * records whose trees stood.
 *
 * The sweep that runs outside every fence, in the machine's own pid
 * namespace, sees every process. So it writes what it saw on the row
 * itself, as `ended` (`SeenEnded`, process-ticks.ts), and a reader in
 * a fence then takes the row's word where it can't tell of itself. The
 * row stays: a record whose rows are dropped names nobody, and a tree
 * that names nobody is judged by no ended rule again, so the work an
 * ended session left in one would never be put aside.
 *
 * Only a reading that says «gone» of a row of this boot, by its start
 * in ticks, from a listing that saw every process and is later than
 * the record, writes an end, and no reader but the machine's own
 * namespace writes one: none in a fence, none where there is no pid
 * namespace, as on a Mac. A record is a file a fenced command can
 * write, so the sweep never takes an end's word over the process: one
 * on a row it sees running is taken off, and said.
 *
 * Nothing here takes a tree or forgets a record: one whose tree is
 * gone from disk is passed over, and only a session's listing drops
 * it, on its provider's word that the tree is gone. The sweep reads a
 * row gone with its own eyes, with an end written or not, so the
 * rules that judge a tree are the ones that judged it before.
 *
 * A record's lock is told by a pid, which a fence reads in its own
 * table: a session there reads this sweep's lock as left by a process
 * gone, and takes it over. So nothing is awaited between reading a
 * record under its lock and writing it: each row was judged before,
 * and the judgement is written only on a row the record still holds
 * as it was judged. What is left of that is said in
 * extensions/work-integration/README.md.
 */

import { statSync, utimesSync } from "node:fs";
import { MACHINES_OWN } from "../../internal/process/pid-namespace.ts";
import {
	askedOnceWithTicks,
	isSeenEnded,
	type SpacedOwner,
	type TickFacts,
	tickedStanding,
	tickFacts,
} from "../../internal/process-ticks.ts";
import { isLockHeld, withFileLock } from "../internal/file-lock.ts";
import { isOwner } from "../process/index.ts";
import type { HeldTree } from "./broker.ts";
import type { TreeMemory } from "./memory.ts";
import { recordFile } from "./tree-record-file.ts";

/** One row a pass wrote of, and the tree whose record holds it. */
export interface RowSaid {
	readonly path: string;
	readonly pid: number;
	readonly startedAt: number;
	readonly pidSpace?: string;
}

/** A record a pass couldn't judge or rewrite. */
export interface RecordUnwritten {
	readonly path: string;
	readonly why: string;
	/** The ends there it was to take off, their process seen running. */
	readonly running: number;
	/** Set where its lock was held past the wait: the pass stopped there. */
	readonly held?: true;
}

/** What one pass over the records did. */
export interface RowsEnded {
	/** The rows it wrote an end on, each once: an ended row is left. */
	readonly ended: readonly RowSaid[];
	/** The rows whose end it took off, their process seen running. */
	readonly wrongly: readonly RowSaid[];
	/** The records it couldn't judge or rewrite, each with why. */
	readonly unwritten: readonly RecordUnwritten[];
}

/** What a pass reads the machine and the clock through. */
export interface RowsEndedBy {
	readonly facts?: TickFacts;
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
	/**
	 * Told each row as its record is written, so a pass stopped midway
	 * has said what it wrote.
	 */
	readonly said?: (what: "ended" | "wrongly", row: RowSaid) => void;
}

/** What is to become of one row. */
type Verdict = "end" | "unend" | "leave";

/** What is to become of a record's rows, by each row as it was read. */
type Verdicts = ReadonlyMap<string, "end" | "unend">;

/** The process a row names, without its conversation or its end. */
function processOf(row: SpacedOwner): SpacedOwner {
	const { session: _, host: __, ended: ___, ...process } = row;
	return process;
}

/**
 * Whether a row can be ended at all: one of this boot, named by its
 * start in ticks, which a listing of the processes below can speak
 * for. A row counted in the machine's own namespace is ended by its
 * table alone, with no listing read, so it is left as it is.
 */
function endable(process: SpacedOwner, facts: TickFacts): boolean {
	return (
		facts.nested !== undefined &&
		process.pidSpace !== MACHINES_OWN &&
		Number.isSafeInteger(process.startTicks) &&
		process.bootId !== undefined &&
		process.bootId === facts.bootId?.()
	);
}

/** What the machine's own namespace, reading the process, makes of `row`. */
async function verdictOn(row: unknown, facts: TickFacts): Promise<Verdict> {
	if (!isOwner(row)) return "leave";
	const process = processOf(row);
	if (isSeenEnded((row as SpacedOwner).ended)) {
		return (await tickedStanding(process, facts)) === "running"
			? "unend"
			: "leave";
	}
	if (!endable(process, facts)) return "leave";
	return (await tickedStanding(process, facts)) === "gone" ? "end" : "leave";
}

/** Each of `owners` that is to change, judged by its process. */
async function judged(
	owners: readonly unknown[],
	facts: TickFacts,
): Promise<Verdicts> {
	const verdicts = new Map<string, "end" | "unend">();
	for (const row of owners) {
		const verdict = await verdictOn(row, facts);
		if (verdict !== "leave") verdicts.set(JSON.stringify(row), verdict);
	}
	return verdicts;
}

/**
 * Write `verdicts` on the record of `tree` as the memory reads it now,
 * ended `at`, and give each row changed. Awaits nothing, and is run
 * under the record's lock. A row a session wrote or rewrote since it
 * was judged has no verdict and stays as it is; a record that went or
 * that a removal marked is left whole. The file keeps its time, which
 * a sweep reads as when the tree was last asked for.
 */
function written(
	file: string,
	tree: HeldTree,
	verdicts: Verdicts,
	memory: Pick<TreeMemory, "recall" | "remember">,
	at: number,
): (readonly ["ended" | "wrongly", SpacedOwner])[] {
	const now = memory
		.recall()
		.find(
			(one) => one.identity.key === tree.identity.key && one.path === tree.path,
		);
	if (now?.going !== undefined || !Array.isArray(now?.owners)) return [];
	const changed: (readonly ["ended" | "wrongly", SpacedOwner])[] = [];
	const owners = now.owners.map((row) => {
		const verdict = verdicts.get(JSON.stringify(row));
		if (verdict === undefined) return row;
		const { ended: _, ...plain } = row as SpacedOwner;
		changed.push([verdict === "end" ? "ended" : "wrongly", plain]);
		return verdict === "end"
			? { ...plain, ended: { at, from: MACHINES_OWN } }
			: plain;
	});
	if (changed.length === 0) return [];
	const { atime, mtime } = statSync(file);
	memory.remember({ ...now, owners });
	try {
		utimesSync(file, atime, mtime);
	} catch {
		// The tree then reads as just asked for, which only keeps it.
	}
	return changed;
}

/**
 * Write an end on each row of the records in `dir` whose process the
 * machine's own pid namespace sees gone, and take off an end on a row
 * it sees running; from any other reader, nothing. Each record is
 * rewritten under its own lock, where a session taking the tree up
 * writes its row. A record a removal has marked is its remover's and
 * is left. A record whose lock is held past the wait ends the pass:
 * those after it wait for a run after this one, so a pass waits on
 * one lock at most.
 */
export async function endRowsSeenGone(
	dir: string,
	memory: Pick<TreeMemory, "recall" | "remember">,
	by: RowsEndedBy = {},
): Promise<RowsEnded> {
	const ended: RowSaid[] = [];
	const wrongly: RowSaid[] = [];
	const unwritten: RecordUnwritten[] = [];
	const facts = askedOnceWithTicks(by.facts ?? tickFacts);
	if (facts.pidSpace?.() !== MACHINES_OWN) return { ended, wrongly, unwritten };
	const now = by.now ?? Date.now;
	const saidOf = (path: string, row: SpacedOwner): RowSaid => ({
		path,
		pid: row.pid,
		startedAt: row.startedAt,
		...(row.pidSpace === undefined ? {} : { pidSpace: row.pidSpace }),
	});
	for (const tree of memory.recall()) {
		if (tree.going !== undefined || !Array.isArray(tree.owners)) continue;
		let running = 0;
		try {
			// Judged with no lock: most records hold no row to change.
			const verdicts = await judged(tree.owners, facts);
			if (verdicts.size === 0) continue;
			running = [...verdicts.values()].filter((one) => one === "unend").length;
			const file = recordFile(dir, tree.identity.key);
			await withFileLock(file, async () => {
				for (const [what, row] of written(
					file,
					tree,
					verdicts,
					memory,
					now(),
				)) {
					const one = saidOf(tree.path, row);
					(what === "ended" ? ended : wrongly).push(one);
					by.said?.(what, one);
				}
			});
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			const held = isLockHeld(error);
			unwritten.push({
				path: tree.path,
				why,
				running,
				...(held ? { held: true as const } : {}),
			});
			if (held) break;
		}
	}
	return { ended, wrongly, unwritten };
}
