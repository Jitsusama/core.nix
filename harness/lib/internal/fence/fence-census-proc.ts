/**
 * What the fence's census (`fence-census.ts`) reads from the machine,
 * unjudged: each process under /proc as its folder shows it, who
 * started whom, and what stands at a path under a command's root. A
 * read that fails says nothing rather than throwing, since a process
 * ends while it is read and another account's can't be, so the census
 * says what it could not read.
 */

import { readdirSync, readFileSync, readlinkSync, statSync } from "node:fs";
import { join } from "node:path";
import { ticksOfStat } from "../process-ticks.ts";

/** One process, as the census reads it from its folder under /proc. */
export interface Process {
	readonly pid: number;
	readonly parent: number;
	readonly name: string;
	readonly startTicks?: number;
	/** Its controlling terminal's device, 0 where it has none. */
	readonly tty?: number;
	/** Its NoNewPrivs flag, or nothing where its status can't be read. */
	readonly noNewPrivs?: boolean;
	/** Its mount namespace, or nothing where the link can't be read. */
	readonly mounts?: string;
	/** The program it runs, or nothing where the link can't be read. */
	readonly exe?: string;
	/** Its environment, or nothing where it can't be read. */
	readonly env?: NodeJS.ProcessEnv;
	readonly argv: readonly string[];
}

/** A folder's entries, sorted, or nothing when it can't be read. */
export function entriesOf(folder: string): string[] | undefined {
	try {
		return readdirSync(folder).sort();
	} catch {
		// Absent, or not ours to read: the caller says which matters.
		return undefined;
	}
}

/**
 * What is at `path`: a file holding something, or anything else there
 * (an empty file, the null device the fence binds over a file, a
 * folder); nothing when nothing is.
 */
export function kindOf(path: string): "full" | "there" | undefined {
	try {
		const stat = statSync(path);
		return stat.isFile() && stat.size > 0 ? "full" : "there";
	} catch {
		// Nothing there, which is what the fence leaves.
		return undefined;
	}
}

/**
 * Every process `proc` holds, by pid in order, one that ends while read
 * left out; nothing where there is no `proc` to read, as on macOS.
 */
export function processesIn(proc: string): Map<number, Process> | undefined {
	const processes = new Map<number, Process>();
	let names: string[] = [];
	try {
		names = readdirSync(proc);
	} catch {
		// Said to the caller, which fails rather than finding no session.
		return undefined;
	}
	const pids = names
		.filter((name) => /^\d+$/.test(name))
		.map(Number)
		.sort((a, b) => a - b);
	for (const pid of pids) {
		const read = processAt(join(proc, String(pid)), pid);
		if (read !== undefined) processes.set(read.pid, read);
	}
	return processes;
}

/** One process's folder, read; nothing when it ended before it was read. */
function processAt(folder: string, pid: number): Process | undefined {
	const stat = readText(join(folder, "stat"));
	if (stat === undefined) return undefined;
	const fields = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
	const parent = Number(fields[1]);
	// stat's seventh field, after the state, parent, group and session.
	const tty = Number(fields[4]);
	const status = readText(join(folder, "status")) ?? "";
	const flag = /^NoNewPrivs:\s*(\d)/m.exec(status)?.[1];
	const mounts = readLink(join(folder, "ns/mnt"));
	const exe = readLink(join(folder, "exe"));
	const startTicks = ticksOfStat(stat);
	return {
		pid,
		parent,
		name: stat.slice(stat.indexOf("(") + 1, stat.lastIndexOf(")")),
		...(startTicks === undefined ? {} : { startTicks }),
		...(Number.isInteger(tty) ? { tty } : {}),
		...(flag === undefined ? {} : { noNewPrivs: flag === "1" }),
		...(mounts === undefined ? {} : { mounts }),
		...(exe === undefined ? {} : { exe }),
		...environment(readText(join(folder, "environ"))),
		argv: (readText(join(folder, "cmdline")) ?? "")
			.split("\0")
			.filter((word) => word.length > 0),
	};
}

/** Each process's children, by its pid. */
export function childrenOf(
	processes: ReadonlyMap<number, Process>,
): Map<number, Process[]> {
	const children = new Map<number, Process[]>();
	for (const each of processes.values()) {
		const siblings = children.get(each.parent) ?? [];
		siblings.push(each);
		children.set(each.parent, siblings);
	}
	return children;
}

/** An environ file's variables, as a process's environment, if it was read. */
function environment(environ: string | undefined): {
	readonly env?: NodeJS.ProcessEnv;
} {
	if (environ === undefined) return {};
	const env: NodeJS.ProcessEnv = {};
	for (const entry of environ.split("\0")) {
		const equals = entry.indexOf("=");
		if (equals > 0) env[entry.slice(0, equals)] = entry.slice(equals + 1);
	}
	return { env };
}

/** A file's text, or nothing when it can't be read. */
export function readText(path: string): string | undefined {
	try {
		return readFileSync(path, "utf8");
	} catch {
		// Gone, or another account's: the census says what it can't read.
		return undefined;
	}
}

/** Where a link points, or nothing when it can't be read. */
function readLink(path: string): string | undefined {
	try {
		return readlinkSync(path);
	} catch {
		// A process that isn't dumpable keeps its namespaces to itself.
		return undefined;
	}
}
