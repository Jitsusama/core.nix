/**
 * The terms a run that writes the ledger anew is held to, whether it
 * sheds what is old (shed.ts) or changes the ledger's shape
 * (number.ts): by hand, in no session, and as one run settles it.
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
 * ends before the ledger changed has changed nothing and has written
 * up to its cap for it; the next begins anew. What it did is said in
 * one record beside the ledger.
 */

import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { foldLog, openDb } from "../../lib/core/internal/sqlite/db.ts";
import { openTurnStore } from "../../lib/core/observability/ledger/index.ts";
import {
	FOLD_ASKS,
	type Put,
} from "../../lib/core/observability/ledger/rebuild.ts";
import {
	LOG_BYTES,
	WAITS_MS,
} from "../../lib/core/observability/ledger/shrink.ts";
import { writeWhole } from "../../lib/internal/write-whole.ts";
import { drivesNamed, drivesWrote } from "./drives.ts";
import { claimLease, LEDGER_NAME, ledgerBytes } from "./keeper.ts";
import type { StopsRead } from "./shed-stops.ts";
import { freeBeside, SHRINK_SPARE_BYTES } from "./shrink.ts";

/** How long one run goes on before it ends with the ledger as it was. */
export const ANEW_AT_MOST_MS = 20 * 60_000;

/** How long a run rests before it reads the apps' disk wait again. */
const REST_MS = 1000;

/** How long a run rests for one disk wait before it ends on it. */
const REST_AT_MOST_MS = 60_000;

/** What the ledger's file and its log may hold: 4 GiB, as the disk's owner ruled. */
export const BOUND_BYTES = 4 * 1024 ** 3;

/** What this machine's drives wrote for the last new file put in, beside the ledger. */
export const PUT_IN_NAME = "ledger-put-in.json";

/**
 * How many times the new file the drives are taken to write for
 * putting it in where this machine has kept no such figure: at home
 * on 17 December 2026 they wrote 4.1 times it, and in a lab 2.03.
 */
const PUT_IN_TIMES = 5;

/** The least putting a file in costs: the ledger's log, then its file. */
const PUT_IN_LEAST = 2;

/** What putting a new file in took of the drives. */
interface PutIn {
	/** The new file's bytes. */
	readonly file: number;
	/** What the drives wrote from the last ask before it to the run's end. */
	readonly drives: number;
}

/**
 * How many times a new file's bytes the drives are weighed to write
 * for putting it in: what the last one in `dir` took, where one was
 * kept, and never less than the log and the file.
 */
export function putInTimes(dir: string): number {
	try {
		const kept: Partial<PutIn> = JSON.parse(
			readFileSync(join(dir, PUT_IN_NAME), "utf8"),
		);
		const times = Number(kept.drives) / Number(kept.file);
		return Number.isFinite(times)
			? Math.max(PUT_IN_LEAST, times)
			: PUT_IN_TIMES;
	} catch {
		// None kept yet, or one cut short: weighed with caution.
		return PUT_IN_TIMES;
	}
}

/** What a run is told where the machine stops saying what its drives write. */
const NO_COUNT_NOW =
	"The machine stopped saying what its drives write, so the run's cap could no longer hold.";

/** What a run is given. */
export interface AnewDeps {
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
	/**
	 * Asked with the keepers' lease held, before the run begins and
	 * after it ends: where a caller reads what it holds a run against,
	 * so that no pass writes the ledger between its read and the run.
	 */
	readonly held?: (when: "before" | "after") => Promise<void>;
	readonly atMostMs?: number;
	readonly pieceRows?: number;
	readonly boundBytes?: number;
	/** How long a step, and an ask of the fold, waits for the ledger; the lib's own unless set. */
	readonly waitsMs?: number;
	/** How often at most the log is asked to fold in; the lib's own unless set. */
	readonly folds?: number;
	/** The log a folded ledger is cut back to: one past it was left unfolded. */
	readonly logBytes?: number;
}

/** What a run says of the terms it was held to. */
export interface TermsRecord {
	readonly at: string;
	/** Whether the ledger was written anew, which it is whole or not at all. */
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
	/** How often the new file's log was asked to fold into the ledger, where it was put in. */
	readonly folds?: number;
	/**
	 * Said where the new file is in the ledger's place and its log is
	 * not folded in: the run is then not whole, and the fold is owed.
	 */
	readonly unfolded?: string;
	/**
	 * The log an earlier run left unfolded, in bytes, and how often
	 * this run asked before it folded, where this run began by that.
	 */
	readonly foldedFirst?: { readonly wal: number; readonly folds: number };
	/** What putting the new file in took, where the ledger was written anew. */
	readonly putIn?: PutIn;
	/** The most memory the run's process held. */
	readonly peakRssBytes: number;
	/** What the run's process wrote to the disk, where the kernel says. */
	readonly wroteBytes?: number;
	/** How often it rested for the apps' disk wait, and for how long in all. */
	readonly rests?: { readonly count: number; readonly ms: number };
	readonly stops?: StopsRead;
	/** What the ledger keeps once written anew, where that is over its bound. */
	readonly overBound?: number;
}

/** How a run ended, `R` being what its record says beside the terms. */
export type AnewSettled<R> =
	| { readonly kind: "none" }
	| { readonly kind: "held" }
	| { readonly kind: "refused"; readonly why: string }
	| { readonly kind: "ran"; readonly record: R & TermsRecord };

/** What the lib's run answers with, as far as the terms read it. */
interface Ran extends Partial<Put> {
	readonly paused?: string;
}

/** What the lib's run is asked as it goes. */
interface Asks {
	readonly pause: () => Promise<string | undefined>;
	/** Asked with the new file's bytes, before it is put in. */
	readonly ahead: (file: number) => string | undefined;
	/** Asked last, with the ledger held against writers and still as it was. */
	readonly last: () => string | undefined;
	readonly waitsMs?: number;
	readonly folds?: number;
}

/** The kind of run the terms hold, in the words its sentences say. */
export interface AnewKind<T extends Ran, R> {
	/** The record of the last such run, beside the ledger. */
	readonly recordName: string;
	/** What it is, after "A" and "a": "shedding". */
	readonly noun: string;
	/** What the ledger is once it ran: "shed". */
	readonly done: string;
	/** What its new file's name adds to the ledger's: ".shed". */
	readonly suffix: string;
	/** How many times what the ledger keeps the new file may come to; once unless said. */
	readonly grows?: number;
	readonly run: (ledger: string, now: number, asks: Asks) => Promise<T>;
	/** What its record says beside the terms. */
	readonly said: (ran: T) => R;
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

/** The bytes of the file at `path`; none where none stands. */
function leftBytes(path: string): number {
	try {
		return statSync(path).size;
	} catch {
		// No run left one.
		return 0;
	}
}

/** What the ledger in `dir` keeps in pages in use. */
export async function keptBytes(dir: string): Promise<number> {
	const store = await openTurnStore(join(dir, LEDGER_NAME));
	try {
		const { pages, free, pageBytes } = await store.pages();
		return (pages - free) * pageBytes;
	} finally {
		await store.close();
	}
}

/**
 * The record `name` beside the ledger in `dir` as it stands, less what
 * an earlier refusal or failure said; nothing where none reads.
 */
function recordKept(dir: string, name: string): Record<string, unknown> {
	try {
		const kept: unknown = JSON.parse(readFileSync(join(dir, name), "utf8"));
		if (typeof kept !== "object" || kept === null) return {};
		return Object.fromEntries(
			Object.entries(kept).filter(
				([key]) => key !== "refused" && key !== "failed",
			),
		);
	} catch {
		// No record yet, or one cut short: nothing ran that it says.
		return {};
	}
}

/** Add `note` to the record `name` in `dir`, what a run said there kept. */
function noteRecord(
	dir: string,
	name: string,
	note: Record<string, unknown>,
): void {
	writeWhole(
		join(dir, name),
		`${JSON.stringify({ ...recordKept(dir, name), ...note })}\n`,
	);
}

/** Write the ledger in `dir` anew on the terms above, and say what was done. */
export async function settleAnew<T extends Ran, R>(
	dir: string,
	deps: AnewDeps,
	kind: AnewKind<T, R>,
): Promise<AnewSettled<R>> {
	const now = (deps.now ?? Date.now)();
	const ledger = join(dir, LEDGER_NAME);
	if (!existsSync(ledger)) return { kind: "none" };
	/** Say in the record why the run was refused, and answer with it. */
	const refused = (why: string): AnewSettled<R> => {
		noteRecord(dir, kind.recordName, {
			...("whole" in recordKept(dir, kind.recordName)
				? {}
				: { at: new Date(now).toISOString() }),
			refused: why,
		});
		return { kind: "refused", why };
	};

	const cap = deps.capBytes;
	if (cap === undefined) {
		return refused(
			`A ${kind.noun} is told before it runs how many bytes the drives may write, and this one was not.`,
		);
	}
	const wrote = deps.drivesWrote ?? drivesWrote;
	const drivesBefore = wrote();
	if (drivesBefore === undefined) {
		return refused(
			`This machine doesn't say what its drives write, so a ${kind.noun}'s cap could not hold.`,
		);
	}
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

	let lost = false;
	let changed = false;
	let putBegun = false;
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
		const atMost = deps.atMostMs ?? ANEW_AT_MOST_MS;
		const bytesBefore = ledgerBytes(dir);
		const wroteBefore = wroteSoFar();
		const rest =
			deps.rest ??
			((ms: number) => new Promise<void>((done) => setTimeout(done, ms)));
		const rests = { count: 0, ms: 0 };
		const times = putInTimes(dir);
		let putting: { file: number; from: number } | undefined;
		// A log past what a fold cuts it back to is one a run put in and
		// could not fold. This run folds it first, under its own cap, or
		// is refused: its own file would only go in behind it.
		let foldedFirst: { wal: number; folds: number } | undefined;
		if (bytesBefore.wal > (deps.logBytes ?? LOG_BYTES)) {
			const wal = bytesBefore.wal;
			const sofar = took();
			if (sofar === undefined) return refused(NO_COUNT_NOW);
			if (sofar + wal > cap) {
				return refused(
					`Folding in the ${wal} bytes of log a run left would take the drives past the cap of ${cap}.`,
				);
			}
			const db = await openDb(ledger);
			const folded = await db
				.exec(`PRAGMA busy_timeout = ${deps.waitsMs ?? WAITS_MS}`)
				.then(() => foldLog(db, deps.folds ?? FOLD_ASKS))
				.finally(() => db.close());
			if (!folded.folded) {
				return refused(
					`The ledger's log holds ${wal} bytes a run left unfolded, and a reader held it through ${folded.folds} asks more.`,
				);
			}
			foldedFirst = { wal, folds: folded.folds };
		}
		// The first open of the ledger, and so after the fold above: an
		// open commits the views, and with no reader in the way that
		// commit's own checkpoint would fold a log left behind, under
		// no cap and before the lease.
		const keptBefore = await keptBytes(dir);
		const needed = 3 * (kind.grows ?? 1) * keptBefore + SHRINK_SPARE_BYTES;
		// A new file a killed run left is removed before this one writes
		// its own, so its bytes are room.
		const had =
			(deps.room ?? freeBeside)(dir) + leftBytes(ledger + kind.suffix);
		if (had < needed) {
			return refused(
				`A ${kind.noun} needs ${needed} bytes free beside the ledger, and ${had} are.`,
			);
		}
		await deps.held?.("before");
		const ran = await kind.run(ledger, now, {
			// Asked with no statement of the run's under way, so a rest
			// holds no lock: only the read of the old ledger that a table's
			// walk stands on, which keeps its log from being cut short.
			pause: async () => {
				for (let rested = 0; ; rested += REST_MS) {
					if (lost) return "The keepers' lease was lost to another pass.";
					if (clock() - began > atMost) {
						return `Its ${atMost} ms were spent before the ledger was ${kind.done}.`;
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
			ahead: (file) => {
				if (lost) return "The keepers' lease was lost to another pass.";
				const sofar = took();
				if (sofar === undefined) return NO_COUNT_NOW;
				putting = { file, from: sofar };
				const drives = sofar + Math.ceil(times * file);
				if (drives > cap) {
					return `Putting the new file in the ledger's place would take the drives to ${drives} bytes written, past the cap of ${cap}.`;
				}
				// Said before the ledger changes, so that a run that dies
				// while the file goes in leaves word that a fold may be
				// owed. A record that still holds it is of a run that did
				// not end: what else it says is an earlier run's.
				putBegun = true;
				noteRecord(dir, kind.recordName, {
					puttingIn: { at: new Date().toISOString(), file },
				});
				return undefined;
			},
			last: () =>
				lost ? "The keepers' lease was lost to another pass." : undefined,
			...(deps.waitsMs === undefined ? {} : { waitsMs: deps.waitsMs }),
			...(deps.folds === undefined ? {} : { folds: deps.folds }),
		});
		// The ledger is changed once the file is in, folded or not; the
		// run is whole only where its log was folded too, since a fold
		// left to a session's close is written outside this run's cap.
		changed = ran.paused === undefined;
		const whole = changed && ran.folded !== false;
		await deps.held?.("after");
		const keptAfter = await keptBytes(dir);
		const bytesAfter = ledgerBytes(dir);
		const wroteAfter = wroteSoFar();
		const bound = deps.boundBytes ?? BOUND_BYTES;
		const stops = deps.stops?.();
		const readAfter = took();
		const drivesAfter = readAfter ?? drivesTook;
		// No figure where the drives could not be read once the file was
		// in: one reckoned from the last read would say it took nothing,
		// and the next run would be weighed by that.
		const putIn: PutIn | undefined =
			whole && putting !== undefined && readAfter !== undefined
				? { file: putting.file, drives: readAfter - putting.from }
				: undefined;
		const at = new Date(now).toISOString();
		const record: R & TermsRecord = {
			at,
			...kind.said(ran),
			whole,
			...(ran.paused === undefined ? {} : { paused: ran.paused }),
			bytes: {
				ledger: [bytesBefore.ledger, bytesAfter.ledger],
				wal: [bytesBefore.wal, bytesAfter.wal],
			},
			kept: [keptBefore, keptAfter],
			room: { needed, had },
			drives: { cap, wrote: drivesAfter, counted },
			ms: clock() - began,
			...(ran.heldMs === undefined ? {} : { heldMs: ran.heldMs }),
			...(ran.folds === undefined ? {} : { folds: ran.folds }),
			...(changed && !whole
				? {
						unfolded: `The new file is in the ledger's place, and its log was not folded in: a reader held it through ${ran.folds} asks. A later run folds it first, under its own cap, where no session's close has by then.`,
					}
				: {}),
			...(foldedFirst === undefined ? {} : { foldedFirst }),
			...(putIn === undefined ? {} : { putIn }),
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
		writeWhole(join(dir, kind.recordName), `${JSON.stringify(record)}\n`);
		if (putIn !== undefined) {
			// Kept apart from either kind's record, since the next run of
			// the other kind puts its file in by the same road.
			writeWhole(
				join(dir, PUT_IN_NAME),
				`${JSON.stringify({ at, ...putIn })}\n`,
			);
		}
		return { kind: "ran", record };
	} catch (error) {
		// A run that failed says so where the next reads it, and whether
		// the failure came before the ledger changed or after.
		noteRecord(dir, kind.recordName, {
			failed: {
				at: new Date(now).toISOString(),
				why: error instanceof Error ? error.message : String(error),
				ledger: changed
					? kind.done
					: putBegun
						? "not known: the new file was being put in"
						: "as it was",
			},
		});
		throw error;
	} finally {
		release();
	}
}
