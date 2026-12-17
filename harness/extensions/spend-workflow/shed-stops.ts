/**
 * What pauses a shedding at a piece's end on the machine it runs on,
 * so that its deletes never cost the person's own programs: the
 * kernel's reclaim having given up on a node, or the apps' memory
 * stalling more than a tenth of a second in a minute. And what it
 * rests for before its next piece: the apps waiting on the disk past
 * twice what they did before the run. A shedding's own deletes make
 * the apps wait, so that one is waited out, not ended on, and it is
 * weighed over the run's own last ten seconds: what the kernel still
 * averages of the time before the run is none of its doing.
 *
 * The three are read from the kernel as they stand: `/proc/zoneinfo`
 * says a node whose reclaim thread gave up as `node_unreclaimable`,
 * and the apps' slice says in its `memory.pressure` and `io.pressure`
 * how long its programs stalled. The kernel keeps a slice's disk wait
 * for five minutes at the longest, so the five minutes before the run
 * stand for the time before, and a disk that was quiet then is taken
 * as having waited one percent. A machine that keeps none of these, as
 * one with another layout or a Mac, pauses nothing.
 */

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { sliceMemoryPressureFile } from "../../lib/internal/machine/room.ts";

/** How long the apps' memory may stall in a minute before a shedding pauses. */
export const STALL_US_A_MINUTE = 100_000;

/** The span a stall is counted over. */
const STALL_SPAN_MS = 60_000;

/** How many times the disk wait before the run pauses a shedding. */
const DISK_WAIT_TIMES = 2;

/** The least a disk's wait before the run is taken as, in percent. */
const DISK_WAIT_LEAST = 1;

/** The span of the run the apps' disk wait is weighed over. */
const DISK_WAIT_SPAN_MS = 10_000;

/** The three texts the stops are read from, each absent where the machine keeps none. */
export interface StopReads {
	/** `/proc/zoneinfo`. */
	zoneinfo(): string | undefined;
	/** The apps' slice's `memory.pressure`. */
	appsMemory(): string | undefined;
	/** The apps' slice's `io.pressure`. */
	appsIo(): string | undefined;
}

/** The three stops as last read; a read the machine doesn't keep is left out. */
export interface StopsRead {
	readonly reclaimGaveUp?: boolean;
	/** How long the apps' memory stalled over the minute before, in microseconds. */
	readonly appsStallUs?: number;
	/** The apps' disk wait in percent: before the run, and over the run's last ten seconds. */
	readonly appsDiskWait?: readonly [number, number];
}

/** What a shedding asks of its machine. */
export interface HomeStops {
	/** Why the run should pause now, where it should. */
	pause(): string | undefined;
	/** Why the run should rest before its next piece, where it should. */
	waits(): string | undefined;
	/** The three stops as `pause` and `waits` last read them. */
	reads(): StopsRead;
	/** How long the apps' memory has stalled since these stops were made. */
	stallUs(): number | undefined;
}

/** A file's text, or nothing where it can't be read. */
function text(path: string): string | undefined {
	try {
		return readFileSync(path, "utf8");
	} catch {
		// Not kept on this machine, which pauses nothing.
		return undefined;
	}
}

/** The reads of the machine this runs on, by the user's own slices. */
export function homeReads(): StopReads {
	const uid = process.getuid?.();
	const apps =
		uid === undefined
			? undefined
			: dirname(sliceMemoryPressureFile(uid, "app"));
	const inApps = (name: string) => () =>
		apps === undefined ? undefined : text(join(apps, name));
	return {
		zoneinfo: () => text("/proc/zoneinfo"),
		appsMemory: inApps("memory.pressure"),
		appsIo: inApps("io.pressure"),
	};
}

/** One figure of a pressure file's `some` line. */
function some(pressure: string | undefined, name: string): number | undefined {
	const found = pressure?.match(
		new RegExp(`^some\\b.*\\b${name}=([0-9.]+)`, "m"),
	);
	return found?.[1] === undefined ? undefined : Number(found[1]);
}

/** The stops of one run, read first as they are made. */
export function homeStops(
	from: StopReads = homeReads(),
	clock: () => number = Date.now,
): HomeStops {
	type Sample = { at: number; total: number };
	const stalls: Sample[] = [];
	const waited: Sample[] = [];
	/** Take a sample of a pressure file's total, where the machine keeps one. */
	const sampled = (kept: Sample[], pressure: string | undefined) => {
		const total = some(pressure, "total");
		if (total === undefined) return undefined;
		// A total that fell is a slice made anew: what was counted
		// before says nothing of it, so the weighing starts again.
		if (total < (kept.at(-1)?.total ?? total)) kept.length = 0;
		kept.push({ at: clock(), total });
		return total;
	};
	/**
	 * What the total rose by over the `span` before the newest sample,
	 * and how long that was: against the newest sample at least `span`
	 * old, else the first, so a run younger than the span is weighed
	 * whole.
	 */
	const over = (kept: Sample[], span: number) => {
		const newest = kept.at(-1);
		let against = kept[0];
		if (newest === undefined || against === undefined) return undefined;
		for (const sample of kept) {
			if (sample.at <= newest.at - span) against = sample;
		}
		// Nothing older is asked for again, and a long run keeps no more.
		kept.splice(0, kept.indexOf(against));
		return { rose: newest.total - against.total, ms: newest.at - against.at };
	};
	const began = sampled(stalls, from.appsMemory());
	const waitedBefore = some(from.appsIo(), "avg300");
	sampled(waited, from.appsIo());
	let last: StopsRead = {};

	/** The stall over the minute before the newest sample. */
	const stalled = (): number | undefined =>
		sampled(stalls, from.appsMemory()) === undefined
			? undefined
			: over(stalls, STALL_SPAN_MS)?.rose;

	/** The apps' disk wait over the run's last ten seconds, in percent. */
	const waiting = (): number | undefined => {
		if (sampled(waited, from.appsIo()) === undefined) return undefined;
		const span = over(waited, DISK_WAIT_SPAN_MS);
		if (span === undefined) return undefined;
		// A run with less than a tenth of the span behind it is not
		// weighed yet: over a few milliseconds one program's wait reads
		// as a disk held whole.
		if (span.ms < DISK_WAIT_SPAN_MS / 10) return 0;
		// Microseconds waited of milliseconds gone, as a percentage to
		// two places.
		return Math.round((span.rose / span.ms) * 10) / 100;
	};

	return {
		pause() {
			const zones = from.zoneinfo();
			const gaveUp =
				zones === undefined
					? undefined
					: /^\s*node_unreclaimable:\s*[1-9]/m.test(zones);
			const stall = stalled();
			const { appsDiskWait } = last;
			last = {
				...(gaveUp === undefined ? {} : { reclaimGaveUp: gaveUp }),
				...(stall === undefined ? {} : { appsStallUs: stall }),
				...(appsDiskWait === undefined ? {} : { appsDiskWait }),
			};
			if (gaveUp) return "The kernel's reclaim gave up on a node.";
			if (stall !== undefined && stall > STALL_US_A_MINUTE) {
				return `The apps' memory stalled ${stall} us in a minute.`;
			}
			return undefined;
		},
		waits() {
			const waits = waiting();
			if (waits === undefined || waitedBefore === undefined) return undefined;
			last = { ...last, appsDiskWait: [waitedBefore, waits] };
			const least = Math.max(waitedBefore, DISK_WAIT_LEAST);
			return waits > DISK_WAIT_TIMES * least
				? `The apps' disk wait reads ${waits}%, past twice the ${least}% before the run.`
				: undefined;
		},
		reads: () => last,
		stallUs() {
			const total = some(from.appsMemory(), "total");
			return total === undefined || began === undefined
				? undefined
				: total - began;
		},
	};
}
