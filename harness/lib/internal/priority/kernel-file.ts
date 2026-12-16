/**
 * Reading the kernel's own files, /proc's and the cgroups', off pi's
 * main thread without the memory a whole-file read costs.
 *
 * Such a file says it is empty, so `readFile` reads it into a fresh
 * 64 KiB buffer however little it holds. The room reads every
 * process's name at once, nearly 2,000 of them, and that asked malloc
 * for about 120 MB on each keep; glibc's heap fragmented rather than
 * shrank, and on 11 November an idle pi with this package grew its
 * heap by 2.4 MB a minute while a bare one stayed flat. A buffer the
 * size of what such a file holds, grown only for one that fills it,
 * left the heap flat and the reading twice as fast.
 *
 * Reading them all at once still held the loop: every open and read
 * began, and later finished, in the same step, and a shared host's
 * other conversations waited 155 ms on one such step (OSPHT4, 14
 * November 2026). So only a few run at once, and the rest wait their
 * turn, which spreads the work over many short steps.
 *
 * A process's name is read another way, on the main thread. The thread
 * pool is sent four requests for each file (its open, its read, the
 * read that finds its end and its close), and each wakes the loop when
 * it ends; a reading of the room over 1,776 processes cost 134 ms of
 * processor that way, nearly all of it their names, where one over 8
 * cost 2 ms (HUEZT2, 16 December 2026). The kernel keeps a name in its
 * own record of the process, so reading one waits on nothing another
 * program holds, as a command line waits on its process's memory and a
 * cgroup's file on the cgroup lock. Read plainly, a few dozen in a
 * step, the same reading cost 27 ms, and a step under half a
 * millisecond.
 */

import { closeSync, openSync, readSync } from "node:fs";
import { open } from "node:fs/promises";

/** Enough for a process's name or a cgroup's number, and below Node's pool size. */
const FIRST_BYTES = 256;

/** How many kernel files are read at once, by every caller in the process. */
export const AT_ONCE = 16;

/**
 * The reads running and those waiting their turn, for the whole process:
 * the loop they would hold is the process's, whoever asked.
 */
const TURNS = { running: 0, waiting: [] as (() => void)[] };

/** Wait for a turn to read, then hold it. */
function turn(): Promise<void> {
	if (TURNS.running < AT_ONCE) {
		TURNS.running += 1;
		return Promise.resolve();
	}
	return new Promise((begin) => TURNS.waiting.push(begin));
}

/** Give a turn to the next waiting read, or give it up. */
function done(): void {
	const next = TURNS.waiting.shift();
	if (next) setImmediate(next);
	else TURNS.running -= 1;
}

/**
 * A kernel file's text, read into a buffer that starts at `size` bytes
 * and doubles while the file fills it. Rejects as `open` does when the
 * file can't be read.
 */
export async function kernelText(
	path: string,
	size: number = FIRST_BYTES,
): Promise<string> {
	await turn();
	try {
		return await textOf(path, size);
	} finally {
		done();
	}
}

/**
 * How many files {@link textsPlainly} reads before the loop has a turn:
 * under half a millisecond of processes' names.
 */
export const PLAIN_AT_ONCE = 64;

/**
 * The text of each of `paths`, in their order, read on the main thread
 * a step at a time, and empty for one that can't be read. Only for
 * files whose read waits on nothing, as a process's name: one that can
 * wait would hold the loop, and is {@link kernelText}'s to read.
 */
export async function textsPlainly(
	paths: readonly string[],
	size: number = FIRST_BYTES,
): Promise<string[]> {
	const texts: string[] = [];
	for (let from = 0; from < paths.length; from += PLAIN_AT_ONCE) {
		if (from > 0) await new Promise<void>((next) => setImmediate(next));
		for (const path of paths.slice(from, from + PLAIN_AT_ONCE))
			texts.push(textNow(path, size));
	}
	return texts;
}

/** One file's text for {@link textsPlainly}, read as `textOf` reads it. */
function textNow(path: string, size: number): string {
	let file: number;
	try {
		file = openSync(path, "r");
	} catch {
		// Gone since it was listed, as a process that ended is.
		return "";
	}
	try {
		let buffer = Buffer.allocUnsafe(size);
		let filled = 0;
		for (;;) {
			buffer = withRoom(buffer, filled);
			const read = readSync(file, buffer, filled, buffer.length - filled, null);
			if (read === 0) return buffer.toString("utf8", 0, filled);
			filled += read;
		}
	} catch {
		// A process that ended between its open and its read has no name.
		return "";
	} finally {
		closeSync(file);
	}
}

/** `buffer` while it has room past `filled` bytes, else one twice as long. */
function withRoom(
	buffer: Buffer<ArrayBuffer>,
	filled: number,
): Buffer<ArrayBuffer> {
	if (filled < buffer.length) return buffer;
	const bigger = Buffer.allocUnsafe(buffer.length * 2);
	buffer.copy(bigger, 0, 0, filled);
	return bigger;
}

/** What `kernelText` reads, once it has its turn. */
async function textOf(path: string, size: number): Promise<string> {
	const handle = await open(path, "r");
	try {
		let buffer = Buffer.allocUnsafe(size);
		let filled = 0;
		for (;;) {
			buffer = withRoom(buffer, filled);
			const { bytesRead } = await handle.read(
				buffer,
				filled,
				buffer.length - filled,
				null,
			);
			if (bytesRead === 0) return buffer.toString("utf8", 0, filled);
			filled += bytesRead;
		}
	} finally {
		await handle.close();
	}
}
