/**
 * A command the carry runs where its session's own commands run,
 * inside the session's fence, and what it takes of it.
 *
 * A carry reads a checkout with git, and git runs what the checkout's
 * settings name: a filter, a hook, a program to page or sign with.
 * Where a fenced command can write those settings (a checkout the
 * fence doesn't keep, fence.ts), git run as the person would run a
 * fenced command's words outside every fence. So there the carry
 * runs its git as that command would have: inside the fence, started
 * as the session's commands are (shell/session-command.ts). What the
 * settings name then has what the session's commands already had,
 * and no more.
 *
 * What such a run made is a stranger's. A file it wrote lies in a
 * folder a fenced command can write, where it can be swapped for a
 * link, or the folder above it can, between a look and a read; node
 * can't open a name beneath a folder it holds, so no look closes
 * that. So nothing it wrote is opened by name. It writes to its
 * standard output, and the carry reads that pipe to a size it is
 * told and not a byte past it, into a file it makes itself where no
 * file is, or into memory. Its standard error is read by nobody: a
 * run says why it failed in what it writes, where it is held to that
 * size and to what a done file may say.
 *
 * Where no fence is laid there is nothing to run it in, and a carry
 * runs nothing ({@link fenceLaid}): the session's commands run as the
 * person, so another session's fenced command may have written the
 * settings, and the carry would run them unfenced.
 *
 * Not held: a run is killed by its process group, at its clock, past
 * its size or as its session ends, so what left the group runs on
 * inside the fence it was started in, and a pi killed outright ends
 * nothing.
 */

import { spawn } from "node:child_process";
import { createWriteStream, rmSync } from "node:fs";
import { Transform, Writable } from "node:stream";
import { pipeline } from "node:stream/promises";
import {
	EXIT_ABORTED,
	EXIT_SAID_TOO_MUCH,
	EXIT_TIMED_OUT,
} from "../../core/exec/index.ts";
import type { Sandbox } from "../sandbox/sandbox.ts";
import { FENCE_TEXT, RUN_FENCE_TEXT } from "../sandbox/sandbox-shell.ts";
import {
	type SessionCommand,
	sessionCommand,
} from "../shell/session-command.ts";
import { shellHere } from "../shell/shell-here.ts";
import { readSshGuard, type SshGuard } from "../shell/ssh-guard.ts";

/**
 * The exit of a run whose output the carry couldn't keep, as
 * sysexits names a failed write (`EX_IOERR`): a file was already
 * where it was to make one, or the write failed.
 */
export const EXIT_UNKEPT = 74;

/** The exit of a run that couldn't be started, as a shell says of a program it can't find. */
const EXIT_UNSTARTED = 127;

/** The exit said of a run a signal that wasn't the carry's ended. */
const EXIT_SIGNALLED = 1;

/** How far a run may go before it is stopped. */
export interface FencedLimits {
	/** The most bytes of its standard output that are taken. */
	readonly size: number;
	/** How long it may run, in milliseconds. */
	readonly clockMs: number;
	/** Aborted as its session ends, which ends the run. */
	readonly ending?: AbortSignal;
}

/** How a run ended and how much it wrote: nothing of its words. */
export interface FencedRan {
	/**
	 * Its exit: `EXIT_TIMED_OUT` where its clock stopped it,
	 * `EXIT_SAID_TOO_MUCH` where it wrote past its size,
	 * `EXIT_ABORTED` where its session ended and
	 * `EXIT_UNKEPT` where what it wrote couldn't be kept.
	 */
	readonly code: number;
	/** How many bytes of its standard output were taken. */
	readonly bytes: number;
}

/** The runs a carry makes inside one session's fence, in the folder it was started in. */
export interface Fenced {
	/**
	 * Runs `command` and keeps its standard output as `file`, made
	 * here where no file is and this user's alone to read. The file
	 * is there afterwards only where the run ended 0.
	 */
	readonly into: (
		command: string,
		file: string,
		limits: FencedLimits,
	) => Promise<FencedRan>;
	/**
	 * Runs `command` and answers its standard output as `said`, which
	 * is empty unless the run ended 0. A stranger's words: for a
	 * caller to check, never to pass on whole.
	 */
	readonly said: (
		command: string,
		limits: FencedLimits,
	) => Promise<FencedRan & { readonly said: string }>;
}

/**
 * Whether a fence is laid for the commands of a session whose
 * sandbox is `drawn`: one of their own, or the one the pi that runs
 * them is itself inside. Not where they run as the person, and not
 * where the fence asked for can't be had.
 */
export function fenceLaid(drawn: Sandbox): boolean {
	if (drawn.kind === "refused") return false;
	return drawn.kind !== "none" || drawn.asked !== undefined;
}

/**
 * The runs a carry makes for `place`'s session inside `drawn`, its
 * sandbox, under the ssh guard `guard` reads; nothing where no fence
 * is laid for it or its guard can't be read, so nothing is run there.
 */
export async function fencedFor(
	place: { readonly session: string; readonly cwd: string },
	drawn: Sandbox,
	guard: () => Promise<SshGuard> = () => readSshGuard(),
): Promise<Fenced | undefined> {
	if (!fenceLaid(drawn)) return undefined;
	const started = await sessionCommand(place, drawn, guard);
	if (!started) return undefined;
	return {
		into: (command, file, limits) =>
			keptAs(file, (sink) => ran(started, place.cwd, command, limits, sink)),
		said: async (command, limits) => {
			const chunks: Buffer[] = [];
			const sink = new Writable({
				write(chunk: Buffer, _encoding, next) {
					chunks.push(chunk);
					next();
				},
			});
			const answered = await ran(started, place.cwd, command, limits, sink);
			const said =
				answered.code === 0 ? Buffer.concat(chunks).toString("utf8") : "";
			return { ...answered, said };
		},
	};
}

/**
 * What `run` answers, writing to a file made at `file`: one made
 * here, never one already there, and taken away again unless the run
 * ended 0, so a file left is a whole one.
 */
async function keptAs(
	file: string,
	run: (sink: Writable) => Promise<FencedRan>,
): Promise<FencedRan> {
	// `wx` makes the file or fails: it follows no link at the name and
	// writes over nothing, so what is there afterwards is this run's.
	const sink = createWriteStream(file, { flags: "wx", mode: 0o600 });
	let made = false;
	sink.once("open", () => {
		made = true;
	});
	const answered = await run(sink);
	// Only a file made here is this run's to take away.
	if (made && answered.code !== 0) rmSync(file, { force: true });
	return answered;
}

/**
 * Runs `command` as `started` starts it, in `cwd`, in a group of its
 * own, its standard output written to `sink` up to the size `limits`
 * gives and its standard error read by nobody; the group is killed
 * at its clock, at the first byte past its size, as `ending` aborts,
 * or where `sink` fails. The shell is the one the session's commands
 * start in, found as they find it and never by the `PATH` of its
 * environment, which holds folders a fenced command can write: this
 * shell lays the fence.
 */
function ran(
	started: SessionCommand,
	cwd: string,
	command: string,
	limits: FencedLimits,
	sink: Writable,
): Promise<FencedRan> {
	return new Promise((done) => {
		const { shell, args } = shellHere();
		const child = spawn(shell, [...args, RUN_FENCE_TEXT], {
			cwd,
			env: { ...started.env, [FENCE_TEXT]: started.text(command) },
			detached: true,
			stdio: ["ignore", "pipe", "ignore"],
		});
		let bytes = 0;
		let stopped: number | undefined;
		const stop = (code: number) => {
			// The first reason stands: a run past its size is not also late.
			stopped ??= code;
			try {
				if (child.pid) process.kill(-child.pid, "SIGKILL");
			} catch {
				// It ended as it was to be killed.
			}
		};
		const clock = setTimeout(() => stop(EXIT_TIMED_OUT), limits.clockMs);
		clock.unref();
		const aborted = () => stop(EXIT_ABORTED);
		limits.ending?.addEventListener("abort", aborted, { once: true });
		if (limits.ending?.aborted) aborted();

		const counted = new Transform({
			transform(chunk: Buffer, _encoding, next) {
				if (bytes + chunk.length > limits.size) {
					stop(EXIT_SAID_TOO_MUCH);
					next(new Error("It wrote past its size."));
					return;
				}
				bytes += chunk.length;
				next(null, chunk);
			},
		});
		const kept = pipeline(child.stdout, counted, sink).then(
			() => true,
			() => {
				// A sink that failed keeps nothing, so nothing more is waited for.
				stop(EXIT_UNKEPT);
				return false;
			},
		);
		let answered = false;
		const ended = async (code: number) => {
			if (answered) return;
			answered = true;
			clearTimeout(clock);
			limits.ending?.removeEventListener("abort", aborted);
			const whole = await kept;
			done({ code: stopped ?? (whole ? code : EXIT_UNKEPT), bytes });
		};
		child.once("error", () => void ended(EXIT_UNSTARTED));
		child.once("close", (code) => void ended(code ?? EXIT_SIGNALLED));
	});
}
