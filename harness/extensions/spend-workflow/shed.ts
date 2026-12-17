/**
 * The ledger's shedding as one run settles it (the library's shed.ts
 * says what is kept and what is left): by hand, in no session, and on
 * these terms.
 *
 * It is told before it runs how many bytes the machine's drives may
 * write while it does (drives.ts), and ends itself past that with the
 * ledger as it was: the count is read at each chunk of rows and each
 * index, what the new file holds written out first so that the count
 * is no less than the run gave the drives, and before the ledger
 * changes what is still to be written is added to it. Past that the
 * new file is put in with nothing asked, the ledger held against
 * writers the while. It is refused with no cap, and where the machine
 * doesn't count what its drives write, and ends where the machine
 * stops saying.
 *
 * It refuses without room beside the ledger for three times what the
 * ledger keeps and a spare: the new file, the log it is put in by and
 * the sort files of its indexes can each come to that. It runs under
 * the keepers' lease, so no pass indexes beside it, and leaves the
 * ledger to a pass that holds it.
 *
 * At each of those moments the run also asks whether to end: its time
 * spent, the lease lost, or the machine's own stops (shed-stops.ts);
 * and whether to rest, while the apps wait on the disk. A run that
 * ends before the ledger changed has shed nothing and has written up
 * to its cap for it; the next begins anew. What it did is said in one
 * record beside the ledger.
 *
 * Nothing sheds by itself. Writing the ledger anew is worth its bytes
 * only when enough of it is old, and where that line lies, and under
 * what cap, is not ruled yet.
 */

import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import {
	openTurnStore,
	type ShedTable,
	shedLedger,
} from "../../lib/core/observability/ledger/index.ts";
import { stateDir } from "../../lib/internal/paths.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";
import { drivesNamed, drivesWrote } from "./drives.ts";
import { claimLease, LEDGER_NAME, ledgerBytes } from "./keeper.ts";
import { homeStops, type StopsRead } from "./shed-stops.ts";
import { freeBeside, SHRINK_SPARE_BYTES } from "./shrink.ts";

/** The record of the last shedding, beside the ledger. */
export const SHED_NAME = "ledger-shed.json";

/** How long one run goes on before it ends with the ledger as it was. */
export const SHED_AT_MOST_MS = 20 * 60_000;

/** How long a shedding rests before it reads the apps' disk wait again. */
const REST_MS = 1000;

/** How long a shedding rests for one disk wait before it ends its run on it. */
const REST_AT_MOST_MS = 60_000;

/** What the ledger's file and its log may hold: 4 GiB, as the disk's owner ruled. */
export const BOUND_BYTES = 4 * 1024 ** 3;

/** What a run with no cap is told. */
const NO_CAP =
	"A shedding is told before it runs how many bytes the drives may write, and this one was not.";

/** What a run is told where the machine stops saying what its drives write. */
const NO_COUNT_NOW =
	"The machine stopped saying what its drives write, so the run's cap could no longer hold.";

/** What a run is told where its cap could not be held. */
const NO_COUNT =
	"This machine doesn't say what its drives write, so a shedding's cap could not hold.";

/** What a run is given. */
export interface ShedDeps {
	readonly now?: () => number;
	/** The clock the run's time is spent by. */
	readonly clock?: () => number;
	/** Bytes free beside the ledger. */
	readonly room?: (dir: string) => number;
	/** How many bytes the drives may write while the run goes on. */
	readonly capBytes?: number;
	/** What the machine's drives have written, in bytes; nothing where it doesn't say. */
	readonly drivesWrote?: () => number | undefined;
	/** The drives that count is over, by name. */
	readonly drivesNamed?: () => readonly string[];
	/** The machine's stops, asked wherever the run may end and again after each rest. */
	readonly pause?: () => string | undefined;
	/** Why the run rests before it goes on, asked until it says nothing. */
	readonly waits?: () => string | undefined;
	/** Rests the run this many milliseconds. */
	readonly rest?: (ms: number) => Promise<void>;
	/** The stops as last read, for the record. */
	readonly stops?: () => StopsRead;
	readonly atMostMs?: number;
	readonly pieceRows?: number;
	readonly boundBytes?: number;
}

/** What a run said of itself. */
export interface ShedRecord {
	readonly at: string;
	readonly before: { readonly calls: string; readonly turns: string };
	/** Each table's rows shed; none where the run ended before the ledger changed. */
	readonly tables: readonly ShedTable[];
	/** Whether the ledger was shed, which it is whole or not at all. */
	readonly whole: boolean;
	readonly paused?: string;
	/** The ledger's file and its log, before and after. */
	readonly bytes: {
		readonly ledger: readonly [number, number];
		readonly wal: readonly [number, number];
	};
	/** What the ledger kept in pages in use, before and after. */
	readonly kept: readonly [number, number];
	/** The room the run asked for, and what the disk had. */
	readonly room: { readonly needed: number; readonly had: number };
	/**
	 * The bytes the drives might write, what they wrote while it ran,
	 * and the drives that was counted over, by name.
	 */
	readonly drives: {
		readonly cap: number;
		readonly wrote: number;
		readonly counted: readonly string[];
	};
	readonly ms: number;
	/** How long the ledger was held against writers while the new file went in. */
	readonly heldMs?: number;
	/** The most memory the run's process held. */
	readonly peakRssBytes: number;
	/** What the run's process wrote to the disk, where the kernel says. */
	readonly wroteBytes?: number;
	/** How often it rested for the apps' disk wait, and for how long in all. */
	readonly rests?: { readonly count: number; readonly ms: number };
	readonly stops?: StopsRead;
	/** What the ledger keeps once shed, where that is over its bound. */
	readonly overBound?: number;
}

/** How a run ended. */
export type ShedSettled =
	| { readonly kind: "none" }
	| { readonly kind: "held" }
	| { readonly kind: "refused"; readonly why: string }
	| { readonly kind: "shed"; readonly record: ShedRecord };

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

/** Add `note` to the record in `dir`, what a shedding said there kept. */
function noteRecord(dir: string, note: Record<string, unknown>): void {
	writeWhole(
		join(dir, SHED_NAME),
		`${JSON.stringify({ ...recordKept(dir), ...note })}\n`,
	);
}

/** Say in the record why a run was refused, and answer with it. */
function refused(dir: string, now: number, why: string): ShedSettled {
	noteRecord(dir, {
		...(Array.isArray(recordKept(dir).tables)
			? {}
			: { at: new Date(now).toISOString() }),
		refused: why,
	});
	return { kind: "refused", why };
}

/** Shed the ledger in `dir` on the terms above, and say what was done. */
export async function settleShed(
	dir: string,
	deps: ShedDeps = {},
): Promise<ShedSettled> {
	const now = (deps.now ?? Date.now)();
	const ledger = join(dir, LEDGER_NAME);
	if (!existsSync(ledger)) return { kind: "none" };

	const cap = deps.capBytes;
	if (cap === undefined) return refused(dir, now, NO_CAP);
	const wrote = deps.drivesWrote ?? drivesWrote;
	const drivesBefore = wrote();
	if (drivesBefore === undefined) return refused(dir, now, NO_COUNT);
	const counted = (deps.drivesNamed ?? drivesNamed)();
	let drivesTook = 0;
	/**
	 * What the drives have written since the run began; nothing once
	 * the machine stops saying, or says less than it did.
	 */
	const took = (): number | undefined => {
		const now = wrote();
		if (now === undefined || now - drivesBefore < drivesTook) return undefined;
		drivesTook = now - drivesBefore;
		return drivesTook;
	};

	const keptBefore = await keptBytes(dir);
	const needed = 3 * keptBefore + SHRINK_SPARE_BYTES;
	const had = (deps.room ?? freeBeside)(dir);
	if (had < needed) {
		return refused(
			dir,
			now,
			`A shedding needs ${needed} bytes free beside the ledger, and ${had} are.`,
		);
	}

	let lost = false;
	let changed = false;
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
		const rest =
			deps.rest ??
			((ms: number) => new Promise<void>((done) => setTimeout(done, ms)));
		const rests = { count: 0, ms: 0 };
		const shed = await shedLedger(ledger, {
			now,
			...(deps.pieceRows === undefined ? {} : { pieceRows: deps.pieceRows }),
			// Asked with no statement of the run's under way, so a rest
			// holds nothing.
			pause: async () => {
				for (let rested = 0; ; rested += REST_MS) {
					if (lost) return "The keepers' lease was lost to another pass.";
					if (clock() - began > atMost) {
						return `Its ${atMost} ms were spent before the ledger was shed.`;
					}
					const drives = took();
					if (drives === undefined) return NO_COUNT_NOW;
					if (drives > cap) {
						return `The drives wrote ${drives} bytes, past the cap of ${cap}.`;
					}
					const paused = deps.pause?.();
					if (paused !== undefined) return paused;
					const waits = deps.waits?.();
					if (waits === undefined) return undefined;
					// The run's own writes make the apps wait, and a rest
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
			ahead: (bytes) => {
				if (lost) return "The keepers' lease was lost to another pass.";
				const sofar = took();
				if (sofar === undefined) return NO_COUNT_NOW;
				const drives = sofar + bytes;
				return drives > cap
					? `Putting the new file in the ledger's place would take the drives to ${drives} bytes written, past the cap of ${cap}.`
					: undefined;
			},
		});
		const whole = shed.paused === undefined;
		changed = whole;
		const keptAfter = await keptBytes(dir);
		const bytesAfter = ledgerBytes(dir);
		const wroteAfter = wroteSoFar();
		const bound = deps.boundBytes ?? BOUND_BYTES;
		const stops = deps.stops?.();
		const record: ShedRecord = {
			at: new Date(now).toISOString(),
			before: shed.before,
			tables: shed.tables,
			whole,
			...(shed.paused === undefined ? {} : { paused: shed.paused }),
			bytes: {
				ledger: [bytesBefore.ledger, bytesAfter.ledger],
				wal: [bytesBefore.wal, bytesAfter.wal],
			},
			kept: [keptBefore, keptAfter],
			room: { needed, had },
			drives: { cap, wrote: took() ?? drivesTook, counted },
			ms: clock() - began,
			...(shed.heldMs === undefined ? {} : { heldMs: shed.heldMs }),
			peakRssBytes: process.resourceUsage().maxRSS * 1024,
			...(wroteBefore === undefined || wroteAfter === undefined
				? {}
				: { wroteBytes: wroteAfter - wroteBefore }),
			...(rests.count === 0 ? {} : { rests }),
			...(stops === undefined ? {} : { stops }),
			...(whole && keptAfter + bytesAfter.wal > bound
				? { overBound: keptAfter + bytesAfter.wal }
				: {}),
		};
		writeWhole(join(dir, SHED_NAME), `${JSON.stringify(record)}\n`);
		return { kind: "shed", record };
	} catch (error) {
		// A run that failed says so where the next reads it, and whether
		// the failure came before the ledger changed or after.
		noteRecord(dir, {
			failed: {
				at: new Date(now).toISOString(),
				why: error instanceof Error ? error.message : String(error),
				ledger: changed ? "shed" : "as it was",
			},
		});
		throw error;
	} finally {
		release();
	}
}

/**
 * Shed the ledger in `dir`, the package's own unless given, under the
 * cap it is told and ending or resting as this machine's stops say.
 */
export async function shedHere(
	asked: {
		capBytes?: number;
		minutes?: number;
		/** What the drives have written, where it is not the machine's own count. */
		drivesWrote?: () => number | undefined;
	} = {},
	dir = stateDir("observability"),
): Promise<ShedSettled> {
	const stops = homeStops();
	return await settleShed(dir, {
		pause: stops.pause,
		waits: stops.waits,
		stops: stops.reads,
		...(asked.capBytes === undefined ? {} : { capBytes: asked.capBytes }),
		...(asked.drivesWrote === undefined
			? {}
			: { drivesWrote: asked.drivesWrote }),
		...(asked.minutes === undefined
			? {}
			: { atMostMs: asked.minutes * 60_000 }),
	});
}
