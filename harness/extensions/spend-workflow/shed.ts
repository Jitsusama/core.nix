/**
 * The ledger's shedding as one run settles it (the library's shed.ts
 * says what is taken and left): in one place, the daily measure's
 * unit, never in a session, and on these terms.
 *
 * It takes nothing by itself until a first run by hand has left its
 * record, so that the first shedding of a ledger is one somebody
 * watches. It refuses without room beside the ledger for three times
 * what the ledger keeps and a spare: a shrink's working copy, the
 * write-ahead log and the rows it captures can each come to that. It
 * runs under the keepers' lease, so no pass indexes beside it, and
 * leaves the ledger to a pass that holds it.
 *
 * Every piece's rows are written to a compressed file beside the
 * ledger before they are taken, a line a row under the table's name,
 * each piece a gzip member of its own and on the disk before its rows
 * go. A capture goes thirty days after it was written, swept by every
 * run.
 *
 * At each piece's end the run asks whether to pause: its time spent,
 * the lease lost, or the machine's own stops (shed-stops.ts). What it
 * did is said in one record beside the ledger, read by the next run
 * and by whoever weighs the first.
 *
 * Asked to, a run that shed everything old enough ends with one
 * shrink, whatever share of the file is free; where that shrink cost
 * the apps more than its bar, the keeper's own shrink is held back
 * until somebody has read why.
 */

import {
	closeSync,
	existsSync,
	fsyncSync,
	mkdirSync,
	openSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { gzipSync } from "node:zlib";
import {
	openTurnStore,
	type ShedTable,
	type ShedTableName,
	shedLedger,
	shrinkLedger,
} from "../../lib/core/observability/ledger/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";
import { claimLease, LEDGER_NAME, ledgerBytes } from "./keeper.ts";
import { DAY_MS, sweepSamples } from "./resources.ts";
import { homeStops, type StopsRead } from "./shed-stops.ts";
import { freeBeside, SHRINK_HELD_NAME, SHRINK_SPARE_BYTES } from "./shrink.ts";

/** The record of the last shedding, beside the ledger. */
export const SHED_NAME = "ledger-shed.json";

/** The folder beside the ledger that holds what sheddings took. */
export const CAPTURES_FOLDER = "ledger-shed";

/** What a capture's file is named by, after the time of its run. */
const CAPTURE_SUFFIX = ".jsonl.gz";

/** How long a capture is kept after it was written. */
export const CAPTURES_KEPT_MS = 30 * DAY_MS;

/** How long one run sheds before it leaves the rest to the next. */
export const SHED_AT_MOST_MS = 5 * 60_000;

/** How long a shedding rests before it reads the apps' disk wait again. */
const REST_MS = 1000;

/** How long a shedding rests for one disk wait before it ends its run on it. */
const REST_AT_MOST_MS = 60_000;

/** What the ledger's file and its log may hold: 4 GiB, as the disk's owner ruled. */
export const BOUND_BYTES = 4 * 1024 ** 3;

/** How long a shrink may stall the apps' memory before the keeper's own is held back. */
export const SHRINK_STALL_US = 10_000;

/** What a run is given. */
export interface ShedDeps {
	readonly now?: () => number;
	/** The clock the run's time is spent by. */
	readonly clock?: () => number;
	/** Bytes free beside the ledger. */
	readonly room?: (dir: string) => number;
	/** The machine's stops, asked at each piece's end and again after each rest. */
	readonly pause?: () => string | undefined;
	/** Why the run rests before its next piece, asked until it says nothing. */
	readonly waits?: () => string | undefined;
	/** Rests the run this many milliseconds. */
	readonly rest?: (ms: number) => Promise<void>;
	/** The stops as last read, for the record. */
	readonly stops?: () => StopsRead;
	/** How long the apps' memory has stalled, read before and after a shrink. */
	readonly appsStallUs?: () => number | undefined;
	/** A run somebody started and watches, which may be a ledger's first. */
	readonly byHand?: boolean;
	/** End a whole shedding with one shrink. */
	readonly shrink?: boolean;
	readonly atMostMs?: number;
	readonly pieceRows?: number;
	readonly boundBytes?: number;
}

/** What a run said of itself. */
export interface ShedRecord {
	readonly at: string;
	readonly before: { readonly calls: string; readonly turns: string };
	readonly tables: readonly ShedTable[];
	/** Whether every table was walked to rows young enough to keep. */
	readonly whole: boolean;
	readonly paused?: string;
	readonly capture?: { readonly file: string; readonly bytes: number };
	/** The ledger's file and its log, before and after. */
	readonly bytes: {
		readonly ledger: readonly [number, number];
		readonly wal: readonly [number, number];
	};
	/** What the ledger kept in pages in use, before and after. */
	readonly kept: readonly [number, number];
	/** The room the run asked for, and what the disk had. */
	readonly room: { readonly needed: number; readonly had: number };
	readonly ms: number;
	/** The most memory the run's process held. */
	readonly peakRssBytes: number;
	/** What the run's process wrote to the disk, where the kernel says. */
	readonly wroteBytes?: number;
	/** How often it rested for the apps' disk wait, and for how long in all. */
	readonly rests?: { readonly count: number; readonly ms: number };
	readonly stops?: StopsRead;
	readonly shrink?: {
		readonly ms: number;
		readonly truncated: boolean;
		readonly appsStallUs?: number;
	};
	/** What the ledger keeps with all shed, where that is over its bound. */
	readonly overBound?: number;
}

/** How a run ended. */
export type ShedSettled =
	| { readonly kind: "none" }
	| { readonly kind: "held" }
	| { readonly kind: "refused"; readonly why: string }
	| { readonly kind: "shed"; readonly record: ShedRecord };

/** Remove the captures in `dir` written more than `keptMs` before `now`. */
export function sweepCaptures(
	dir: string,
	now: number,
	keptMs = CAPTURES_KEPT_MS,
): { files: number; bytes: number } {
	return sweepSamples(dir, now, keptMs, CAPTURE_SUFFIX);
}

/** What this process has written to the disk, by the kernel's count. */
function wroteSoFar(): number | undefined {
	try {
		const found = readFileSync("/proc/self/io", "utf8").match(
			/^write_bytes: (\d+)$/m,
		);
		return found?.[1] === undefined ? undefined : Number(found[1]);
	} catch {
		// Not a machine that counts it.
		return undefined;
	}
}

/** What the ledger in `dir` keeps in pages in use. */
async function keptBytes(dir: string): Promise<number> {
	const store = await openTurnStore(join(dir, LEDGER_NAME));
	try {
		const { pages, free, pageBytes } = await store.pages();
		return (pages - free) * pageBytes;
	} finally {
		await store.close();
	}
}

/** Writes each piece's rows to one compressed file, made at the first. */
function capturing(dir: string, at: number) {
	const folder = join(dir, CAPTURES_FOLDER);
	const file = `${new Date(at).toISOString().replace(/[-:]|\.\d+/g, "")}${CAPTURE_SUFFIX}`;
	let fd: number | undefined;
	let bytes = 0;
	let written: { file: string; bytes: number } | undefined;
	return {
		take(
			table: ShedTableName,
			rows: readonly Readonly<Record<string, unknown>>[],
		): void {
			if (fd === undefined) {
				mkdirSync(folder, { recursive: true });
				fd = openSync(join(folder, file), "a", 0o600);
			}
			const lines = rows
				.map((row) => `${JSON.stringify({ table, ...row })}\n`)
				.join("");
			const member = gzipSync(lines);
			// Every byte or a throw: one write may stop short on a full
			// disk without saying so, and a member cut short hides those
			// after it.
			writeFileSync(fd, member);
			// On the disk before the rows go, or it captured nothing.
			fsyncSync(fd);
			bytes += member.length;
		},
		close(): { file: string; bytes: number } | undefined {
			if (fd !== undefined) {
				closeSync(fd);
				fd = undefined;
				written = { file, bytes };
			}
			return written;
		},
	};
}

/**
 * The record beside the ledger in `dir` as it stands, less what an
 * earlier refusal or failure said; nothing where none reads.
 */
function recordKept(dir: string): Record<string, unknown> {
	try {
		const kept: unknown = JSON.parse(
			readFileSync(join(dir, SHED_NAME), "utf8"),
		);
		if (typeof kept !== "object" || kept === null) return {};
		return Object.fromEntries(
			Object.entries(kept).filter(
				([key]) => key !== "refused" && key !== "failed",
			),
		);
	} catch {
		// No record yet, or one cut short: nothing was shed that it says.
		return {};
	}
}

/**
 * Whether a shedding has taken the ledger in `dir` before, by the
 * tables its record says it walked. A refusal's record or a failure's
 * alone opens nothing: the first shedding is the one somebody watched.
 */
function shedBefore(dir: string): boolean {
	return Array.isArray(recordKept(dir).tables);
}

/** Add `note` to the record in `dir`, what a shedding said there kept. */
function noteRecord(dir: string, note: Record<string, unknown>): void {
	writeWhole(
		join(dir, SHED_NAME),
		`${JSON.stringify({ ...recordKept(dir), ...note })}\n`,
	);
}

/** Shed the ledger in `dir` on the terms above, and say what was done. */
export async function settleShed(
	dir: string,
	deps: ShedDeps = {},
): Promise<ShedSettled> {
	const now = (deps.now ?? Date.now)();
	sweepCaptures(join(dir, CAPTURES_FOLDER), now);
	const ledger = join(dir, LEDGER_NAME);
	if (!existsSync(ledger)) return { kind: "none" };
	if (!deps.byHand && !shedBefore(dir)) return { kind: "none" };

	const keptBefore = await keptBytes(dir);
	const needed = 3 * keptBefore + SHRINK_SPARE_BYTES;
	const had = (deps.room ?? freeBeside)(dir);
	if (had < needed) {
		const why = `A shedding needs ${needed} bytes free beside the ledger, and ${had} are.`;
		noteRecord(dir, {
			...(shedBefore(dir) ? {} : { at: new Date(now).toISOString() }),
			refused: why,
		});
		return { kind: "refused", why };
	}

	let lost = false;
	// By the machine's own clock, as the lease's file is stamped, not
	// the time rows are aged against.
	const release = claimLease(
		dir,
		Date.now(),
		undefined,
		undefined,
		undefined,
		() => {
			lost = true;
		},
	);
	if (release === undefined) return { kind: "held" };
	try {
		const clock = deps.clock ?? Date.now;
		const began = clock();
		const atMost = deps.atMostMs ?? SHED_AT_MOST_MS;
		const bytesBefore = ledgerBytes(dir);
		const wroteBefore = wroteSoFar();
		const capture = capturing(dir, now);
		const rest =
			deps.rest ??
			((ms: number) => new Promise<void>((done) => setTimeout(done, ms)));
		const rests = { count: 0, ms: 0 };
		let shed: Awaited<ReturnType<typeof shedLedger>>;
		try {
			shed = await shedLedger(ledger, {
				now,
				...(deps.pieceRows === undefined ? {} : { pieceRows: deps.pieceRows }),
				capture: capture.take,
				// Asked with the piece's hold of the ledger let go, so a rest
				// keeps no writer out.
				pause: async () => {
					for (let rested = 0; ; rested += REST_MS) {
						if (lost) return "The keepers' lease was lost to another pass.";
						if (clock() - began > atMost) {
							return `Its ${atMost} ms were spent; the next run takes the rest.`;
						}
						const paused = deps.pause?.();
						if (paused !== undefined) return paused;
						const waits = deps.waits?.();
						if (waits === undefined) return undefined;
						// The run's own deletes make the apps wait, and a rest
						// lets that pass; a wait that outlasts a minute of rests
						// is somebody else's, and the run leaves the disk to it.
						if (rested >= REST_AT_MOST_MS) {
							return `${waits} A minute of rests left it there.`;
						}
						await rest(REST_MS);
						rests.count += 1;
						rests.ms += REST_MS;
					}
				},
			});
		} finally {
			capture.close();
		}
		const whole = shed.paused === undefined;
		const shrink =
			whole && deps.shrink && !lost
				? await shrinkOnce(dir, ledger, deps)
				: undefined;
		const keptAfter = await keptBytes(dir);
		const bytesAfter = ledgerBytes(dir);
		const wroteAfter = wroteSoFar();
		const captured = capture.close();
		const bound = deps.boundBytes ?? BOUND_BYTES;
		const stops = deps.stops?.();
		const record: ShedRecord = {
			at: new Date(now).toISOString(),
			before: shed.before,
			tables: shed.tables,
			whole,
			...(shed.paused === undefined ? {} : { paused: shed.paused }),
			...(captured === undefined ? {} : { capture: captured }),
			bytes: {
				ledger: [bytesBefore.ledger, bytesAfter.ledger],
				wal: [bytesBefore.wal, bytesAfter.wal],
			},
			kept: [keptBefore, keptAfter],
			room: { needed, had },
			ms: clock() - began,
			peakRssBytes: process.resourceUsage().maxRSS * 1024,
			...(wroteBefore === undefined || wroteAfter === undefined
				? {}
				: { wroteBytes: wroteAfter - wroteBefore }),
			...(rests.count === 0 ? {} : { rests }),
			...(stops === undefined ? {} : { stops }),
			...(shrink === undefined ? {} : { shrink }),
			...(whole && keptAfter + bytesAfter.wal > bound
				? { overBound: keptAfter + bytesAfter.wal }
				: {}),
		};
		writeWhole(join(dir, SHED_NAME), `${JSON.stringify(record)}\n`);
		return { kind: "shed", record };
	} catch (error) {
		// A run that failed says so where the next reads it: pieces it
		// took before it failed are gone, and nothing else would say.
		noteRecord(dir, {
			failed: {
				at: new Date(now).toISOString(),
				why: error instanceof Error ? error.message : String(error),
			},
		});
		throw error;
	} finally {
		release();
	}
}

/**
 * Shrink the ledger once, whatever share of it is free, and hold the
 * keeper's own shrink back where this one stalled the apps' memory
 * past its bar.
 */
async function shrinkOnce(
	dir: string,
	ledger: string,
	deps: ShedDeps,
): Promise<NonNullable<ShedRecord["shrink"]>> {
	const stalledBefore = deps.appsStallUs?.();
	const began = performance.now();
	const { truncated } = await shrinkLedger(ledger, { tempDir: dir });
	const ms = Math.round(performance.now() - began);
	const stalledAfter = deps.appsStallUs?.();
	const stalled =
		stalledBefore === undefined || stalledAfter === undefined
			? undefined
			: stalledAfter - stalledBefore;
	// Weighed whole against a minute's bar: a shrink of a minute or
	// less is its own worst minute, and a longer one that passes the
	// bar in all is read before another runs by itself.
	if (stalled !== undefined && stalled > SHRINK_STALL_US) {
		writeWhole(
			join(dir, SHRINK_HELD_NAME),
			`${JSON.stringify({
				at: new Date().toISOString(),
				why: `A shrink of ${ms} ms stalled the apps' memory ${stalled} us.`,
			})}\n`,
		);
	}
	return {
		ms,
		truncated,
		...(stalled === undefined ? {} : { appsStallUs: stalled }),
	};
}

/**
 * Shed the ledger in `dir`, the package's own unless given, pausing as
 * this machine's stops say. By itself it takes nothing before a first
 * run by hand has left its record.
 */
export async function shedHere(
	asked: { byHand?: boolean; shrink?: boolean; minutes?: number } = {},
	dir = stateDir("observability"),
): Promise<ShedSettled> {
	const stops = homeStops();
	return await settleShed(dir, {
		pause: stops.pause,
		waits: stops.waits,
		stops: stops.reads,
		appsStallUs: stops.stallUs,
		...(asked.byHand ? { byHand: true } : {}),
		...(asked.shrink ? { shrink: true } : {}),
		...(asked.minutes === undefined
			? {}
			: { atMostMs: asked.minutes * 60_000 }),
	});
}
