/**
 * What pauses a shedding at a piece's end on the machine it runs on,
 * so that its deletes never cost the person's own programs: the
 * kernel's reclaim having given up on a node, the apps' memory
 * stalling more than a tenth of a second in a minute, or the apps
 * waiting on the disk past twice what they did before the run.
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
	/** The apps' disk wait in percent: before the run, and over the last ten seconds. */
	readonly appsDiskWait?: readonly [number, number];
}

/** What a shedding asks of its machine. */
export interface HomeStops {
	/** Why the run should pause now, where it should. */
	pause(): string | undefined;
	/** The three stops as `pause` last read them. */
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
	const stalls: { at: number; total: number }[] = [];
	const sampled = (): number | undefined => {
		const total = some(from.appsMemory(), "total");
		if (total !== undefined) stalls.push({ at: clock(), total });
		return total;
	};
	const began = sampled();
	const waitedBefore = some(from.appsIo(), "avg300");
	let last: StopsRead = {};

	/** The stall over the minute before the newest sample. */
	const stalled = (): number | undefined => {
		const total = sampled();
		const newest = stalls.at(-1);
		if (total === undefined || newest === undefined) return undefined;
		const since = newest.at - STALL_SPAN_MS;
		// The newest sample at least a minute old, else the first: a run
		// younger than a minute is weighed whole.
		let against = stalls[0];
		for (const sample of stalls) {
			if (sample.at <= since) against = sample;
		}
		return total - (against?.total ?? total);
	};

	return {
		pause() {
			const zones = from.zoneinfo();
			const gaveUp =
				zones === undefined
					? undefined
					: /^\s*node_unreclaimable:\s*[1-9]/m.test(zones);
			const stall = stalled();
			const waits = some(from.appsIo(), "avg10");
			last = {
				...(gaveUp === undefined ? {} : { reclaimGaveUp: gaveUp }),
				...(stall === undefined ? {} : { appsStallUs: stall }),
				...(waits === undefined || waitedBefore === undefined
					? {}
					: { appsDiskWait: [waitedBefore, waits] as const }),
			};
			if (gaveUp) return "The kernel's reclaim gave up on a node.";
			if (stall !== undefined && stall > STALL_US_A_MINUTE) {
				return `The apps' memory stalled ${stall} us in a minute.`;
			}
			if (waits !== undefined && waitedBefore !== undefined) {
				const least = Math.max(waitedBefore, DISK_WAIT_LEAST);
				if (waits > DISK_WAIT_TIMES * least) {
					return `The apps' disk wait reads ${waits}%, past twice the ${least}% before the run.`;
				}
			}
			return undefined;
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
