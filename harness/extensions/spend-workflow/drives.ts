/**
 * What this machine's drives have written, by the kernel's count of
 * sectors: the figure a shedding's cap is held against (shed.ts).
 * Every drive that is a device of its own is counted, so what else
 * the machine writes meanwhile counts against a run too: a cap read
 * so ends a run early, never late.
 */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** Bytes in one of the sectors the kernel counts writes in, whatever the drive's own. */
const SECTOR_BYTES = 512;

/** Where a drive's `stat` holds the sectors it has written. */
const SECTORS_WRITTEN = 6;

/**
 * The bytes the drives under `root` have written since the machine
 * started; nothing where the machine lists no drive that says.
 */
export function drivesWrote(root = "/sys/block"): number | undefined {
	let names: string[];
	try {
		names = readdirSync(root);
	} catch {
		// Not a machine that lists its drives so.
		return undefined;
	}
	let wrote: number | undefined;
	for (const name of names) {
		// A loop, a ram disk or a mapping over another drive has no
		// device of its own, and counting one would count its drive's
		// writes twice.
		if (!existsSync(join(root, name, "device"))) continue;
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
