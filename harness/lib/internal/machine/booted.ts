/**
 * When this machine booted, which bounds what is still under way: a
 * process, a holder or a marker from before it belongs to a boot that
 * is over. The mesh's liveness, the restore record and park markers
 * all judge by it, so it lives below each of them.
 */

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { BOOT_TOKEN_TIMEOUT_MS, SYSCTL_PATH } from "../boot-token.ts";

/** When the machine booted, in milliseconds since the epoch, if it says. */
export type Booted = () => number | undefined;

/**
 * When the machine booted, in milliseconds since the epoch, read from
 * the kernel's `btime`, or on a Mac, which has no `/proc`, from its
 * `kern.boottime` as the node reads it; nothing where the machine will
 * not say. Nothing a peer started before then is under way any more.
 *
 * A Mac said nothing until 16 December 2026, so a park marker there
 * read as this boot's for good: that day one held 48, 43 of them of
 * earlier boots, and each kept every tree its session had cut.
 *
 * The kernel's own answer is read once a process: a boot doesn't move
 * while a process runs, and a park check asks for each parked peer of
 * each message heard. So a start that took in a backlog read the whole
 * of `/proc/stat` that often: 0.9 s on the thread of one background
 * host's start on 26 Nov 2026. A given `read` is read each time.
 * The kernel's `btime` moves as the wall clock is stepped, which is
 * why a kept one is read again then (bootReadOnce); a process's start,
 * judged to the tick, reads it fresh (`process-ticks.ts`).
 */
export function machineBooted(read?: () => string): number | undefined {
	return read === undefined ? kernelBooted() : bootedFrom(read)?.at;
}

/**
 * How far the wall clock may move against the monotonic one before a
 * kept boot time is read again: past a second's rounding of `btime`,
 * and under any step that would misjudge a marker written since.
 */
const CLOCK_STEP_MS = 1000;

/**
 * The wall clock's time at the monotonic clock's zero, which holds
 * still as time passes, and as the wall clock slews, since a slew
 * moves both clocks alike. It moves when the wall clock is stepped,
 * and on Linux across a suspend, which the monotonic clock doesn't
 * count: `btime` holds still then, so a suspend costs only a read.
 */
function wallAtMonotonicZero(): number {
	return Date.now() - performance.now();
}

/**
 * A boot time read through `read` the first time it answers, and kept
 * until the wall clock is stepped. The kernel's `btime` is the wall
 * clock less the time since boot, so a host started before its clock
 * was set would otherwise keep a boot off by the step for its whole
 * life, take markers written since for an earlier boot's, and clear
 * them. A machine that will not say, with no `btime` in its `/proc`,
 * or no `/proc` and no `elsewhere` to ask, is kept to that too, as it
 * won't say later either. A read that fails any other way is kept for
 * nothing, so the next ask reads again: a passing fault, such as a
 * process out of file handles, mustn't leave every marker unjudged.
 * Where there is no `/proc`, `elsewhere` is asked, as a Mac's kernel
 * is ({@link macBootReader}); what it can't say now is no boot time
 * now, never a guess, and is asked again.
 *
 * A forward step still misjudges what came before it: the boot read
 * after it is later by the step, so whatever this boot wrote less than
 * the step after it began reads as an earlier boot's, and a step longer
 * than the boot's age reaches everything before it. A park marker
 * written then is cleared where it names no boot; one that names its
 * boot's token is judged by that and stands
 * (`../session/park-marker.ts`). A mesh hold sent then stops standing, as a
 * reboot ends it: each hand already told it began is told it is over,
 * and a peer waiting on it is told the machine has restarted, though it
 * hasn't, with no word of a clock step. A peer's own
 * claims from then are let go when it next starts, and the boot the
 * restore file pinned as the last one is no longer kept, so the
 * records decide. Keeping the earlier boot instead would leave a peer
 * or a restore record from a boot that is over read as this one's, for
 * every reader of this time at once, so the later one is taken, as
 * `btime` itself gives.
 */
export function bootReadOnce(
	read: () => string,
	clock: () => number = wallAtMonotonicZero,
	elsewhere?: Booted,
): Booted {
	let kept: (Reading & { readonly clock: number }) | undefined;
	return () => {
		const now = clock();
		if (kept && Math.abs(now - kept.clock) <= CLOCK_STEP_MS) return kept.at;
		const reading = bootedFrom(read, elsewhere);
		kept = reading && { ...reading, clock: now };
		return reading?.at;
	};
}

/**
 * How long a Mac's boot time that couldn't be read is let be before it
 * is asked again: sysctl can fail to start under load, and each ask
 * can hold its caller for {@link BOOT_TOKEN_TIMEOUT_MS}, as the boot
 * token's does (`../boot-token.ts`).
 */
export const BOOT_TIME_AGAIN_MS = 30_000;

/**
 * The boot time `sysctl -n kern.boottime` says, in milliseconds: the
 * whole seconds after its first `sec =`, as the node reads the same
 * line (`mycelium/src/node/standing.rs`), which is
 * `{ sec = 1796442559, usec = 815170 } Fri Dec  4 22:49:19 2026`.
 * Nothing for a line that says no such seconds, or more of them than
 * a number holds exactly, which the node reads as none too: a boot
 * read as later than any marker would clear them all.
 */
export function boottimeSaid(said: string): number | undefined {
	const [, after] = said.split("sec =", 2);
	const seconds = after?.split(",")[0]?.trim() ?? "";
	const at = /^\d+$/.test(seconds) ? Number(seconds) * 1000 : undefined;
	return Number.isSafeInteger(at) ? at : undefined;
}

/** A Mac's kernel asked when it booted, through Apple's own sysctl. */
function askKernBoottime(): string {
	return execFileSync(SYSCTL_PATH, ["-n", "kern.boottime"], {
		encoding: "utf8",
		timeout: BOOT_TOKEN_TIMEOUT_MS,
		stdio: ["ignore", "pipe", "ignore"],
	});
}

/**
 * A reader of a Mac's boot time through `ask`. One that fails, as no
 * sysctl, no such key or no answer in time, or that says no seconds,
 * is no boot time, and `ask` is let be for {@link BOOT_TIME_AGAIN_MS}
 * on `now`, a clock that never steps, so a sysctl slow to start holds
 * its caller once in that long and not at every ask.
 *
 * `kern.boottime` is the wall clock less the time since boot, as
 * Linux's `btime` is, so it moves as the clock is stepped, which is why
 * it names no boot (`../boot-token.ts`) and why a kept one is read
 * again then ({@link bootReadOnce}). Whether a Mac's wake from sleep
 * moves it by more than the clock's own correction is not known: the
 * one Mac read, on 16 December 2026, had not slept since its boot.
 */
export function macBootReader(
	ask: () => string = askKernBoottime,
	now: () => number = () => performance.now(),
): Booted {
	let missedAt: number | undefined;
	return () => {
		if (missedAt !== undefined && now() - missedAt < BOOT_TIME_AGAIN_MS)
			return undefined;
		let at: number | undefined;
		try {
			at = boottimeSaid(ask());
		} catch {
			// No sysctl, the key absent, or no answer in time: no boot time
			// rather than a guess, asked again later.
			at = undefined;
		}
		missedAt = at === undefined ? now() : undefined;
		return at;
	};
}

const kernelBooted = bootReadOnce(
	() => readFileSync("/proc/stat", "utf8"),
	wallAtMonotonicZero,
	process.platform === "darwin" ? macBootReader() : undefined,
);

/** What a read told of the boot: when it was, or nothing where it won't say. */
interface Reading {
	readonly at: number | undefined;
}

/** The codes a read fails with where the machine has no `/proc` to read. */
const NO_PROC = new Set(["ENOENT", "ENOTDIR"]);

/**
 * The boot `read` tells of, or nothing for a fault that may pass, which
 * is worth reading again. Where there is no `/proc` to read, it is the
 * boot `elsewhere` tells of, and a fault where that says none now.
 */
function bootedFrom(
	read: () => string,
	elsewhere?: Booted,
): Reading | undefined {
	try {
		const seconds = /^btime (\d+)$/m.exec(read())?.[1];
		return { at: seconds === undefined ? undefined : Number(seconds) * 1000 };
	} catch (error) {
		// Any fault but a missing /proc may pass, and nothing is judged by
		// it now.
		if (!NO_PROC.has(errorCode(error))) return undefined;
		// No /proc and nowhere else to ask is the machine not saying, and
		// stays so.
		if (elsewhere === undefined) return { at: undefined };
		const at = elsewhere();
		return at === undefined ? undefined : { at };
	}
}

function errorCode(error: unknown): string {
	if (typeof error !== "object" || error === null || !("code" in error)) {
		return "";
	}
	return String(error.code);
}
