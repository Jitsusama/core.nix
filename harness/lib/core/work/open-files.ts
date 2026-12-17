/**
 * What lsof lists of this account's processes' files, for the sweep's
 * reading of which trees are in use on a machine with no `/proc`, as
 * macOS has none.
 */

import { execFile } from "node:child_process";
import { realpathSync } from "node:fs";
import { promisify } from "node:util";

/** Runs a program off the event loop and reads its output whole. */
export type RunProgram = (
	file: string,
	args: readonly string[],
	options: {
		encoding: "utf8";
		maxBuffer: number;
		timeout: number;
		killSignal: NodeJS.Signals;
	},
) => Promise<{ stdout: string; stderr: string }>;

/** Where macOS keeps lsof, which a sweep's fixed PATH may not name. */
const LSOF = "/usr/sbin/lsof";

/**
 * How long lsof may list for. It runs under a tree's record lock while a
 * take judges that tree, where an asking session waits ten seconds before
 * it gives up and takes a lock thirty seconds old as stale; a Mac's 594
 * processes listed in about 2.5 s on 24 November.
 */
export const LSOF_LIMIT_MS = 5 * 1000;

/** The most lsof may write, far past the 66,418 lines a busy Mac gave. */
const LSOF_OUTPUT_MOST = 256 * 1024 * 1024;

/** Who is asking: the account whose processes are listed, and its own. */
export interface Lister {
	uid: number | undefined;
	pid: number;
	/**
	 * The asking process's working folder as this process spells a real
	 * path, where it stands in one that resolves.
	 */
	cwd?: string | undefined;
}

/** This process's working folder by its real path, or nothing where it has none. */
function realCwd(): string | undefined {
	try {
		return realpathSync(process.cwd());
	} catch {
		// Its folder is gone, as a tree taken from under it: no spelling
		// to compare, and the listing is judged without one.
		return undefined;
	}
}

/**
 * The working folder a listing names for the process `self`, its
 * `fcwd` field's name, or nothing where the listing names none.
 */
function listedCwd(lines: readonly string[], self: string): string | undefined {
	const from = lines.indexOf(self);
	for (let at = from + 1; from >= 0 && at < lines.length; at++) {
		const line = lines[at] ?? "";
		if (line.startsWith("p")) return undefined;
		if (line === "fcwd") return lines[at + 1]?.slice(1);
	}
	return undefined;
}

/**
 * What lsof lists of `lister`'s account's processes, as fields a line:
 * each process's number, then its working folder, program and open files
 * by name. Another account's processes are left out, as `/proc` refuses
 * their links to this one. Nothing when lsof fails, runs past its time,
 * writes past its bound or warns of anything, or when the listing leaves
 * out the asking process itself, which shares the account and so is
 * always there in a whole one: each means a holder may have been missed.
 * Nothing either when it names the asker's own working folder by
 * another spelling than this process's real path for it, as lsof's
 * escapes of a byte or a volume's letter case can make it: a tree is
 * matched to the listing by spelling, so one in use would read free.
 */
export async function listedOpenFiles(
	run: RunProgram = promisify(execFile),
	lister: Lister = {
		uid: process.getuid?.(),
		pid: process.pid,
		cwd: realCwd(),
	},
): Promise<string | undefined> {
	if (lister.uid === undefined) return undefined;
	let listed: { stdout: string; stderr: string };
	try {
		listed = await run(
			LSOF,
			["-n", "-P", "-F", "n", "-u", String(lister.uid)],
			{
				encoding: "utf8",
				maxBuffer: LSOF_OUTPUT_MOST,
				timeout: LSOF_LIMIT_MS,
				// A listing past its time is ended outright rather than
				// asked to stop, so the take waiting on it goes on.
				killSignal: "SIGKILL",
			},
		);
	} catch {
		// Failed, stuck or too long: a reading that can't say, never one
		// that calls every tree free.
		return undefined;
	}
	if (listed.stderr.trim() !== "") return undefined;
	const self = `p${lister.pid}`;
	const lines = listed.stdout.split("\n");
	if (!lines.includes(self)) return undefined;
	const named = listedCwd(lines, self);
	const respelt =
		lister.cwd !== undefined && named !== undefined && named !== lister.cwd;
	return respelt ? undefined : listed.stdout;
}
