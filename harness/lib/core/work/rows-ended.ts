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
 * Nothing here takes a tree or forgets a record. The sweep reads a
 * row gone with its own eyes, with an end written or not, so the
 * rules that judge a tree are the ones that judged it before.
 */

import { readFileSync, statSync, utimesSync } from "node:fs";
import { MACHINES_OWN } from "../../internal/process/pid-namespace.ts";
import {
	askedOnceWithTicks,
	isSeenEnded,
	type SpacedOwner,
	type TickFacts,
	tickedStanding,
	tickFacts,
} from "../../internal/process-ticks.ts";
import { withFileLock } from "../internal/file-lock.ts";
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

/** What one pass over the records did. */
export interface RowsEnded {
	/** The rows it wrote an end on, each once: an ended row is left. */
	readonly ended: readonly RowSaid[];
	/** The rows whose end it took off, their process seen running. */
	readonly wrongly: readonly RowSaid[];
	/** The records it couldn't rewrite, each with why. */
	readonly unwritten: readonly string[];
}

/** What a pass reads the machine and the clock through. */
export interface RowsEndedBy {
	readonly facts?: TickFacts;
	/** The time now, in milliseconds since the epoch. */
	readonly now?: () => number;
}

/** What is to become of one row. */
type Verdict = "end" | "unend" | "leave";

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

/** A record's rows as a pass leaves them, and which it changed. */
interface Judged {
	readonly owners: readonly unknown[];
	readonly ended: readonly SpacedOwner[];
	readonly wrongly: readonly SpacedOwner[];
}

/** Each of `owners` judged, ended `at` where its process was seen gone. */
async function judged(
	owners: readonly unknown[],
	facts: TickFacts,
	at: number,
): Promise<Judged> {
	const next: unknown[] = [];
	const ended: SpacedOwner[] = [];
	const wrongly: SpacedOwner[] = [];
	for (const row of owners) {
		const verdict = await verdictOn(row, facts);
		if (verdict === "leave") {
			next.push(row);
			continue;
		}
		const { ended: _, ...plain } = row as SpacedOwner;
		(verdict === "end" ? ended : wrongly).push(plain);
		next.push(
			verdict === "end"
				? { ...plain, ended: { at, from: MACHINES_OWN } }
				: plain,
		);
	}
	return { owners: next, ended, wrongly };
}

/**
 * The record `file` holds, where it is still `tree`'s, unmarked by a
 * removal: one a session rewrote since the pass listed it is judged
 * as it stands now, and one that went or was marked is left.
 */
function recordStill(
	file: string,
	tree: HeldTree,
): (HeldTree & { owners: readonly unknown[] }) | undefined {
	let written: HeldTree;
	try {
		written = JSON.parse(readFileSync(file, "utf8"));
	} catch {
		// Gone since the listing, or half written: nothing to end a row on.
		return undefined;
	}
	const owners: unknown = written?.owners;
	return written?.path === tree.path &&
		written.identity?.key === tree.identity.key &&
		written.going === undefined &&
		Array.isArray(owners)
		? { ...written, owners }
		: undefined;
}

/**
 * Write an end on each row of the records in `dir` whose process the
 * machine's own pid namespace sees gone, and take off an end on a row
 * it sees running; from any other reader, nothing. Each record is
 * rewritten under its own lock, where a session taking the tree up
 * writes its row, and keeps its file's time, which a sweep reads as
 * when the tree was last asked for. A record a removal has marked is
 * its remover's and is left.
 */
export async function endRowsSeenGone(
	dir: string,
	memory: Pick<TreeMemory, "recall" | "remember">,
	by: RowsEndedBy = {},
): Promise<RowsEnded> {
	const ended: RowSaid[] = [];
	const wrongly: RowSaid[] = [];
	const unwritten: string[] = [];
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
		// Judged with no lock first: most records hold no row to change.
		const first = await judged(tree.owners, facts, now());
		if (first.ended.length + first.wrongly.length === 0) continue;
		const file = recordFile(dir, tree.identity.key);
		try {
			await withFileLock(file, async () => {
				const written = recordStill(file, tree);
				if (written === undefined) return;
				const next = await judged(written.owners, facts, now());
				if (next.ended.length + next.wrongly.length === 0) return;
				const { atime, mtime } = statSync(file);
				memory.remember({ ...written, owners: next.owners } as HeldTree);
				utimesSync(file, atime, mtime);
				for (const row of next.ended) ended.push(saidOf(tree.path, row));
				for (const row of next.wrongly) wrongly.push(saidOf(tree.path, row));
			});
		} catch (error) {
			const why = error instanceof Error ? error.message : String(error);
			unwritten.push(`${tree.path}: ${why}`);
		}
	}
	return { ended, wrongly, unwritten };
}
