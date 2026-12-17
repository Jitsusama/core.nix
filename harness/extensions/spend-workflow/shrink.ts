/**
 * The ledger's file shrunk once most of it is free pages.
 *
 * A table dropped from the ledger, or rows taken out of it, free
 * their pages inside the file and leave the file its size: at home it
 * stood at 15 GB on 16 December 2026 against a folder meant to hold
 * 2 GiB, days after the table nothing read had gone. So the keeper's
 * pass, which holds the lease that lets one pass write at a time,
 * looks at the end of each pass how much of the file is free, and
 * once that passes half has the ledger rewritten without it
 * (`shrinkLedger`, in the ledger's own module).
 *
 * The rewrite holds the ledger's write lock while it runs and needs
 * room for what the ledger keeps twice over, so it runs only with
 * that room on the disk, and stops, the file as it was, when the
 * pass loses its lease or its load ends. What it did is one line in
 * a file beside the ledger, for whoever reads a machine's disk.
 */

import { existsSync, readFileSync, statfsSync } from "node:fs";
import { join } from "node:path";
import {
	type LedgerPages,
	SHRINK_STOPPED,
	type Shrunk,
} from "../../lib/core/observability/ledger/index.ts";
import { isRecord } from "../../lib/internal/record.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";
import { ledgerBytes } from "./keeper.ts";

/** The file beside the ledger that says what the last shrink did. */
export const SHRUNK_NAME = "ledger-shrunk.json";

/**
 * What a shrink leaves free on the disk past its own need: the
 * working copy and the write-ahead log each come to what the ledger
 * keeps, and a disk filled to its last byte fails whatever else
 * writes to it meanwhile.
 */
export const SHRINK_SPARE_BYTES = 256 * 1024 * 1024;

/**
 * The file beside the ledger that holds the keeper's shrink back: no
 * shrink runs by itself while it stands. Nothing writes it now; a
 * shrink at a shedding's end did, before a shedding wrote the ledger
 * anew, and one left from then holds until whoever read why has
 * removed it.
 */
export const SHRINK_HELD_NAME = "ledger-shrink-held.json";

/** The ledger a shrink is settled on. */
export interface ShrinkableLedger {
	/** How the file is filled, as the store says it. */
	pages(): Promise<LedgerPages>;
	/** Rewrite the file without its free pages, ended when `stop` fires. */
	shrink(stop: AbortSignal | undefined): Promise<Shrunk>;
}

/** What a shrink did, as the line says it. */
interface ShrunkLine {
	/** When it ended. */
	readonly at: string;
	/** The file's pages before it and after. */
	readonly pages: readonly [number, number];
	/** The ledger's bytes and its write-ahead log's, before and after. */
	readonly bytes: {
		readonly ledger: readonly [number, number];
		readonly wal: readonly [number, number];
	};
	/** The milliseconds it took, its wait for the write lock included. */
	readonly shrinkMs: number;
	/** Whether the write-ahead log was emptied after it. */
	readonly truncated: boolean;
}

/** What a pass did about the ledger's free pages. */
export type ShrinkSettled =
	| { readonly kind: "none" }
	| { readonly kind: "stopped" }
	| ({ readonly kind: "shrunk" } & ShrunkLine)
	| { readonly kind: "refused"; readonly why: string }
	| { readonly kind: "failed"; readonly why: string };

/** How a shrink is settled, each with a stand-in for a test. */
export interface ShrinkDeps {
	/** The time now, in milliseconds. */
	readonly now?: number;
	/** A clock no change of the day's clock moves, which times it. */
	readonly clock?: () => number;
	/** The bytes free on the disk that holds a folder. */
	readonly room?: (dir: string) => number;
	/** Fired when the pass loses its lease or its load ends. */
	readonly stop?: AbortSignal;
}

/** The bytes an account may still write on the disk that holds `dir`. */
export function freeBeside(dir: string): number {
	const disk = statfsSync(dir);
	return disk.bavail * disk.bsize;
}

/** What the last shrink said, kept under a later failure's words. */
function lastShrunk(dir: string): Partial<ShrunkLine> {
	try {
		const said: unknown = JSON.parse(
			readFileSync(join(dir, SHRUNK_NAME), "utf8"),
		);
		if (!isRecord(said) || typeof said.at !== "string") return {};
		const { at, pages, bytes, shrinkMs, truncated } =
			said as Partial<ShrunkLine>;
		return { at, pages, bytes, shrinkMs, truncated };
	} catch {
		// No shrink has been said, or its line can't be read.
		return {};
	}
}

function describe(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** Say that a shrink due at `now` didn't run, under what the last one said. */
function sayNot(
	dir: string,
	now: number,
	why: { readonly failed: string } | { readonly refused: string },
): void {
	try {
		writeWhole(
			join(dir, SHRUNK_NAME),
			`${JSON.stringify({
				...lastShrunk(dir),
				...why,
				tried: new Date(now).toISOString(),
			})}\n`,
		);
	} catch {
		// A line that can't be written is the disk's to say.
	}
}

/**
 * Look how much of the ledger in `dir` is free pages, and shrink it
 * once they pass half of the file and the disk has room. Never throws.
 */
export async function settleShrink(
	dir: string,
	ledger: ShrinkableLedger,
	deps: ShrinkDeps = {},
): Promise<ShrinkSettled> {
	const now = deps.now ?? Date.now();
	try {
		return await settled(dir, ledger, now, deps);
	} catch (error) {
		if (describe(error) === SHRINK_STOPPED) return { kind: "stopped" };
		const why = describe(error);
		sayNot(dir, now, { failed: why });
		return { kind: "failed", why };
	}
}

async function settled(
	dir: string,
	ledger: ShrinkableLedger,
	now: number,
	deps: ShrinkDeps,
): Promise<ShrinkSettled> {
	if (deps.stop?.aborted) return { kind: "stopped" };
	const { pages, free, pageBytes } = await ledger.pages();
	if (free * 2 <= pages) return { kind: "none" };
	if (existsSync(join(dir, SHRINK_HELD_NAME))) return { kind: "none" };
	const needs = 2 * (pages - free) * pageBytes + SHRINK_SPARE_BYTES;
	const has = (deps.room ?? freeBeside)(dir);
	if (has < needs) {
		const why = `A shrink needs ${needs} bytes free beside the ledger, and ${has} are.`;
		sayNot(dir, now, { refused: why });
		return { kind: "refused", why };
	}
	const clock = deps.clock ?? (() => performance.now());
	const before = ledgerBytes(dir);
	const began = clock();
	const { truncated } = await ledger.shrink(deps.stop);
	const shrinkMs = Math.max(Math.round(clock() - began), 0);
	const after = ledgerBytes(dir);
	const line: ShrunkLine = {
		at: new Date(now).toISOString(),
		pages: [pages, (await ledger.pages()).pages],
		bytes: {
			ledger: [before.ledger, after.ledger],
			wal: [before.wal, after.wal],
		},
		shrinkMs,
		truncated,
	};
	writeWhole(join(dir, SHRUNK_NAME), `${JSON.stringify(line)}\n`);
	return { kind: "shrunk", ...line };
}
