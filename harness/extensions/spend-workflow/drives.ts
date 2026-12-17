/**
 * What this machine's drives have written, by the kernel's count of
 * sectors: the figure a shedding's cap is held against (shed.ts).
 * Every drive that is a device of its own is counted, so what else
 * the machine writes meanwhile counts against a run too: a cap read
 * so ends a run early, never late. A ledger on a filesystem whose
 * drive is no device of this machine's, as one in memory or on
 * another machine is, is bounded by the other drives' writes and not
 * its own, which is why a record names the drives it counted.
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** Bytes in one of the sectors the kernel counts writes in, whatever the drive's own. */
const SECTOR_BYTES = 512;

/** Where a drive's `stat` holds the sectors it has written. */
const SECTORS_WRITTEN = 6;

/**
 * The drives under `root` that are devices of their own, by name and
 * in order: the ones a cap counts. A loop, a ram disk or a mapping
 * over another drive has no device of its own, and counting one would
 * count its drive's writes twice.
 */
export function drivesNamed(root = "/sys/block"): string[] {
	try {
		return readdirSync(root)
			.filter((name) => existsSync(join(root, name, "device")))
			.sort();
	} catch {
		// Not a machine that lists its drives so.
		return [];
	}
}

/**
 * The bytes the drives under `root` have written since the machine
 * started; nothing where the machine lists no drive that says.
 */
export function drivesWrote(root = "/sys/block"): number | undefined {
	let wrote: number | undefined;
	for (const name of drivesNamed(root)) {
		try {
			const sectors = Number(
				readFileSync(join(root, name, "stat"), "utf8")
					.trim()
					.split(/\s+/)[SECTORS_WRITTEN],
			);
			if (Number.isFinite(sectors)) {
				wrote = (wrote ?? 0) + sectors * SECTOR_BYTES;
			}
		} catch {
			// A drive taken out since it was listed: the others still count.
		}
	}
	return wrote;
}
