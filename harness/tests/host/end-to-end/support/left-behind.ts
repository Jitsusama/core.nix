/**
 * The processes a run of the host's tests left behind: still running
 * once every case has ended, no longer under the run, and started by it,
 * as an environment naming one of the run's own folders says.
 *
 * On 17 December 2026 a run machine waiting to stop stood 57 minutes
 * after its gate wrote rc 0, held by one process: the take-up a /host
 * case's plain pi had started, detached, waiting out its hour on a move
 * the case had taken back, its folder deleted under it. A machine's
 * stop counts a worker's process as a run in hand, rightly, so each one
 * left keeps cores counted and a machine paid for. Nothing named it:
 * the cases passed, and the run's teardown removes folders, not
 * processes.
 *
 * Every folder a run's cases write is under its temp folder or its
 * short one (tests/setup/temp-root.ts), and a sealed host's HOME, XDG
 * folders and TMPDIR are too (seal.ts), so what a case started carries
 * one of them in its environment, as does what that started. The
 * runner's own processes do as well, and are not left: they end with
 * it. Read from /proc, so a Mac, which has none, reads nothing left;
 * only a Linux run clears a merge.
 */

import { readdirSync, readFileSync } from "node:fs";
import { basename } from "node:path";

/** A process as /proc shows it. */
export interface Running {
	readonly pid: number;
	readonly parent: number;
	/** Its command line, its words apart by a space. */
	readonly command: string;
	/** Its environment, each entry NAME=value. */
	readonly environ: readonly string[];
}

/** A run's temp folder and its short one, as the setup's mkdtemp names them. */
const RUN_FOLDER = /^(vitest-run-|vs-)[A-Za-z0-9]{6}$/;

/**
 * The run's own folders among `named`, each only where its name is one
 * the setup makes: a temp folder given back to the machine's own by then
 * would name every process on it.
 */
export function runFolders(named: readonly (string | undefined)[]): string[] {
	return named.filter(
		(one): one is string => one !== undefined && RUN_FOLDER.test(basename(one)),
	);
}

/** Every process /proc shows whose environment this account may read. */
export function processesHere(proc = "/proc"): Running[] {
	let names: string[];
	try {
		names = readdirSync(proc);
	} catch {
		// No /proc, as on a Mac: nothing to read.
		return [];
	}
	return names.flatMap((name) => {
		const pid = Number(name);
		if (!Number.isInteger(pid)) return [];
		try {
			const environ = readFileSync(`${proc}/${name}/environ`, "utf8");
			// Its fields after the command's name, which may hold spaces.
			const stat = readFileSync(`${proc}/${name}/stat`, "utf8");
			const parent = Number(stat.slice(stat.lastIndexOf(") ")).split(" ")[2]);
			const command = readFileSync(`${proc}/${name}/cmdline`, "utf8")
				.replaceAll("\0", " ")
				.trim();
			return [{ pid, parent, command, environ: environ.split("\0") }];
		} catch {
			// Gone since it was listed, or another account's.
			return [];
		}
	});
}

/**
 * Those of `processes` a run left: each whose environment names a
 * folder that is one of `folders` or under one, but for `runner` and
 * whatever descends from it.
 */
export function leftBy(
	processes: readonly Running[],
	folders: readonly string[],
	runner: number,
): Running[] {
	const parents = new Map(processes.map((one) => [one.pid, one.parent]));
	const underRunner = (pid: number): boolean => {
		const walked = new Set<number>();
		for (
			let at: number | undefined = pid;
			at !== undefined && !walked.has(at);
			at = parents.get(at)
		) {
			if (at === runner) return true;
			walked.add(at);
		}
		return false;
	};
	const names = (entry: string) => {
		const value = entry.slice(entry.indexOf("=") + 1);
		return folders.some(
			(folder) => value === folder || value.startsWith(`${folder}/`),
		);
	};
	return processes.filter(
		(one) => one.environ.some(names) && !underRunner(one.pid),
	);
}

/** How much of a command line a line keeps. */
const COMMAND_KEPT = 300;

/** The block that names what a run left, a process a line, with its HOME. */
export function saidLeft(left: readonly Running[]): string {
	const lines = left.map((one) => {
		const home = one.environ.find((entry) => entry.startsWith("HOME="));
		return `  ${one.pid} (parent ${one.parent}, ${home ?? "no HOME"}): ${one.command.slice(0, COMMAND_KEPT)}`;
	});
	return `pnpm test:host left ${left.length} process(es) of its own running, each still there once every case had ended:\n${lines.join("\n")}`;
}

/** How long what a killed host started may take to end, and how often it is looked at. */
const LEFT_GRACE_MS = 10_000;
const LEFT_LOOK_MS = 250;

/**
 * What the run of `runner` left under `folders`, looked at until none
 * is left or the grace has passed, since what a killed host started
 * ends a moment after it. With no folder to look by it refuses, saying
 * why, where processes show, rather than read as nothing left.
 */
export async function leftAfter(
	folders: readonly string[],
	runner: number,
	read: () => Running[] = processesHere,
): Promise<Running[]> {
	if (folders.length === 0) {
		// No /proc, as on a Mac: nothing could be read with folders either.
		if (read().length === 0) return [];
		throw new Error("its setup names no folder of its own here");
	}
	const until = Date.now() + LEFT_GRACE_MS;
	for (;;) {
		const left = leftBy(read(), folders, runner);
		if (left.length === 0 || Date.now() >= until) return left;
		// A real pause: nothing says when a process the run doesn't hold ends.
		await new Promise((look) => setTimeout(look, LEFT_LOOK_MS));
	}
}
