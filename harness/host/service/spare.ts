/**
 * A warm spare child: one started before any conversation wants it, so
 * the wake that takes it skips what every child otherwise pays first.
 * On 24 November a wake took 12.1 s at the median from its unit's start
 * to ready, 3.4 s of it building pi's session services, and a probe
 * built those services in 6.3 to 13.6 s cold but 0.4 to 0.5 s once the
 * same process had built them for another folder: pi keeps the
 * package's extension factories for the whole process, since the
 * package declares `pi.sessionStateKeyed`.
 *
 * A spare's slot file holds `{"spare": true}`. The child loads the
 * host's pi, builds its session services once for a folder of its own,
 * collects, writes SLOT.warm and waits for its slot file to name what it
 * starts as, then starts as any child does. The supervisor takes a spare
 * by renaming SLOT.warm to SLOT.taken before it writes the slot, and a
 * spare leaves by unlinking SLOT.warm: only one of the two can land, so
 * a spare never leaves a take unanswered, nor is one taken once it has
 * gone. It leaves, exiting 0, when its install moves, when it has grown
 * more than SPARE_GROWTH_MOST_BYTES past what it held once warm, when a
 * take names nothing within TAKE_WITHIN_MS, when it has waited
 * UNTAKEN_WITHIN_MS untaken, and when its warm fails; its supervisor
 * starts another. The last bounds a spare whose host has gone for good,
 * which nothing else would ever stop, and keeps a spare's environment,
 * its unit's from its start, within an hour of a wake's. A spare leaving
 * writes SLOT.left saying why, whether it had warmed and whether it
 * grew, so its supervisor tells a warm spare's leave from a cold one's.
 *
 * SLOT.warm holds the version the spare runs, so its supervisor can pass
 * over a spare whose install moved since it last looked, rather than
 * wake a conversation on code a fresh start would no longer run.
 */

import { readFileSync } from "node:fs";
import {
	readFile,
	rename,
	rm,
	stat,
	unlink,
	writeFile,
} from "node:fs/promises";
import { setTimeout as pause } from "node:timers/promises";
import { isRecord } from "../../lib/internal/record.ts";

/**
 * How much a spare may grow, in bytes, once collected, past what it held
 * once warm, before another replaces it. Never a bound on what it holds:
 * a fresh spare is the smallest any will be, so one refused for its size
 * only started another as big. On 18 December spares warmed holding 204
 * to 218 MB, and each left at once as past the 200 MB a spare then might
 * hold, so every window opened cold. This leaves room as wide as that
 * cap once gave a spare warmed at 100 MB.
 */
export const SPARE_GROWTH_MOST_BYTES = 100 * 1024 * 1024;

/** How long, in ms, a taken spare waits for its slot to name what it starts as. */
export const TAKE_WITHIN_MS = 60_000;

/** How long, in ms, a warm spare waits untaken before a fresh one replaces it. */
export const UNTAKEN_WITHIN_MS = 60 * 60_000;

/**
 * How long, in ms, a host that read its install moved starts no spare.
 * It restarts once settled, 34 s after the move on 7 December; one
 * still running past this is held for its person, whose wakes still
 * want a spare.
 */
export const SPARE_HELD_MS = 5 * 60_000;

/** How often, in ms, a spare looks again at its install and its size. */
export const SPARE_LOOK_MS = 60_000;

/** How often, in ms, a spare reads its slot file for a take. */
export const SLOT_LOOK_MS = 250;

const MB = 1024 * 1024;
const MS_PER_SECOND = 1000;

/** How a spare's wait ended: taken, so it starts, or left, and why. */
export type SpareEnd = { readonly taken: true } | { readonly left: string };

/** What a spare that left says of its leave, in its left mark. */
export interface SpareLeave {
	readonly why: string;
	/** Whether its warm had finished, though it may have left before its warm mark. */
	readonly warmed: boolean;
	/** Whether it left for growing past what it held once warm. */
	readonly grew: boolean;
}

/** The marks beside a spare's slot file that settle a take against a leave. */
export interface SpareMarks {
	/**
	 * Written once warm, holding the version it runs; renamed to `taken`
	 * by a take, unlinked by a leave.
	 */
	readonly warm: string;
	readonly taken: string;
	/** Written as it leaves, holding its SpareLeave. */
	readonly left: string;
}

/** The marks beside `slotFile`, SLOT.json. */
export function spareMarks(slotFile: string): SpareMarks {
	const base = slotFile.replace(/\.json$/, "");
	return { warm: `${base}.warm`, taken: `${base}.taken`, left: `${base}.left` };
}

/**
 * What the spare whose marks are `marks` said of its leave: none while it
 * stays, or from one that ended without saying, as a crash does, or whose
 * word can't be read.
 */
export async function spareLeave(
	marks: SpareMarks,
): Promise<SpareLeave | undefined> {
	let said: unknown;
	try {
		said = JSON.parse(await readFile(marks.left, "utf8"));
	} catch {
		// Not there, or half written: it said nothing that can be read.
		return undefined;
	}
	if (
		!isRecord(said) ||
		typeof said.why !== "string" ||
		typeof said.warmed !== "boolean" ||
		typeof said.grew !== "boolean"
	)
		return undefined;
	return { why: said.why, warmed: said.warmed, grew: said.grew };
}

/**
 * The version a warm spare runs, as its warm mark says: none once it has
 * left or been taken, or before it is warm, and an empty one from a spare
 * that says none.
 */
export async function warmVersion(
	marks: SpareMarks,
): Promise<string | undefined> {
	try {
		return await readFile(marks.warm, "utf8");
	} catch (error) {
		if (isMissing(error)) return undefined;
		throw error;
	}
}

/**
 * Why a host starts no spare for now: `moved` says its install has
 * gone on to other host code, so it restarts once settled, and the
 * host that follows stops any spare this one warmed. On 7 December a
 * host warmed one in 6.7 s, nine seconds before it restarted, in the
 * minute a release already loads. Held from the first ask that reads
 * so, for `withinMs` and no longer, and afresh once the install reads
 * as the host's own again. What moved is the whole reason it gives: a
 * host nothing restarts, as one run by hand, is held too, and no
 * restart is promised of it.
 */
export function spareHeldBy(
	moved: () => Promise<string | undefined>,
	withinMs: number = SPARE_HELD_MS,
	now: () => number = Date.now,
): () => Promise<string | undefined> {
	let since: number | undefined;
	return async () => {
		const why = await moved();
		if (why === undefined) {
			since = undefined;
			return undefined;
		}
		since ??= now();
		return now() - since < withinMs ? why : undefined;
	};
}

/** Whether `slotFile` holds a spare's `{"spare": true}`, read as it stands now. */
export function isSpareSlot(slotFile: string): boolean {
	return heldNow(slotFile) === "spare";
}

/**
 * What `slotFile` holds now: a spare's mark, something else a child
 * starts from, or nothing readable, as one renamed into place mid-read.
 */
function heldNow(slotFile: string): "spare" | "named" | "unread" {
	let held: unknown;
	try {
		held = JSON.parse(readFileSync(slotFile, "utf8"));
	} catch {
		// Gone or half written: read again on the next look.
		return "unread";
	}
	if (!isRecord(held)) return "named";
	return held.spare === true ? "spare" : "named";
}

/** What a spare's wait is given. */
export interface SpareWait {
	readonly slotFile: string;
	/** Load the host's pi and build its services once, so the take finds them built. */
	readonly warm: () => Promise<void>;
	/** Why the spare's code no longer fits, once its install has moved; none while it fits. */
	readonly moved: () => Promise<string | undefined>;
	/** What the spare holds now, in bytes, collected first where it can be; none unread. */
	readonly size: () => number | undefined;
	readonly report: (said: string) => void;
	/** The version the spare runs, written into its warm mark for a take to judge. */
	readonly version?: string;
	readonly lookMs?: number;
	readonly slotLookMs?: number;
	readonly takeWithinMs?: number;
	readonly untakenWithinMs?: number;
	readonly growthMostBytes?: number;
}

/**
 * Warm the spare, then wait until a take names what it starts as, or
 * until it has reason to leave and its leave lands before any take.
 */
export async function spareUntilTaken(wait: SpareWait): Promise<SpareEnd> {
	const lookMs = wait.lookMs ?? SPARE_LOOK_MS;
	const slotLookMs = wait.slotLookMs ?? SLOT_LOOK_MS;
	const takeWithinMs = wait.takeWithinMs ?? TAKE_WITHIN_MS;
	const untakenWithinMs = wait.untakenWithinMs ?? UNTAKEN_WITHIN_MS;
	const growthMostBytes = wait.growthMostBytes ?? SPARE_GROWTH_MOST_BYTES;
	const marks = spareMarks(wait.slotFile);
	const began = Date.now();
	try {
		await wait.warm();
	} catch (error) {
		const why = error instanceof Error ? error.message : String(error);
		return await saidLeft(marks, `its warm failed: ${why}`, false);
	}
	const warmed = Date.now() - began;
	// Each read of the size collects first, so the one after the warm
	// serves its report and the growth's start rather than collecting
	// twice. An unread one leaves the next figure read to start from.
	let warmHeld = wait.size();
	const grown = (held: number | undefined) => {
		warmHeld ??= held;
		if (held === undefined || warmHeld === undefined) return undefined;
		if (held - warmHeld <= growthMostBytes) return undefined;
		return `it holds ${Math.round(held / MB)} MB, ${Math.round((held - warmHeld) / MB)} MB past the ${Math.round(warmHeld / MB)} MB it held once warm, more than the ${Math.round(growthMostBytes / MB)} MB a spare may grow`;
	};
	wait.report(
		`A warm spare: warmed in ${(warmed / MS_PER_SECOND).toFixed(1)} s, holding ${warmHeld === undefined ? "an unread size" : `${Math.round(warmHeld / MB)} MB`}`,
	);
	// Its install may have moved during a warm on a loaded machine: a spare
	// marked warm on old code could be taken before its next look.
	const unfit = await wait.moved();
	if (unfit) return await saidLeft(marks, unfit, true);
	await writeFile(marks.warm, wait.version ?? "");
	const warmAt = Date.now();
	const tooLong = () =>
		Date.now() - warmAt >= untakenWithinMs
			? `it waited ${Math.round(untakenWithinMs / MS_PER_SECOND)} s untaken, so a fresh one replaces it`
			: undefined;
	let lookedAt = Date.now();
	let takenAt: number | undefined;
	for (;;) {
		if (heldNow(wait.slotFile) === "named") return { taken: true };
		if (takenAt === undefined && (await exists(marks.taken)))
			takenAt = Date.now();
		if (takenAt !== undefined) {
			if (Date.now() - takenAt > takeWithinMs)
				return await saidLeft(
					marks,
					`it was taken, but its slot named nothing within ${takeWithinMs / MS_PER_SECOND} s`,
					true,
				);
		} else if (Date.now() - lookedAt >= lookMs) {
			lookedAt = Date.now();
			// A take renames one mark into the other, so with both gone the
			// slot was cleared, and nothing will ever take this spare.
			if (!((await exists(marks.warm)) || (await exists(marks.taken))))
				return await saidLeft(marks, "its slot was cleared", true);
			const moved = await wait.moved();
			const grew = moved ? undefined : grown(wait.size());
			const why = moved ?? grew ?? tooLong();
			// Said before its leave lands, so a take that finds the warm mark
			// gone reads why; taken back where a take landed first.
			if (why) {
				const left = await saidLeft(marks, why, true, grew !== undefined);
				if (await leave(marks)) return left;
				await rm(marks.left, { force: true });
			}
		}
		await pause(slotLookMs);
	}
}

/**
 * Take the spare whose marks are `marks`, for its supervisor: true when
 * the take landed, false when the spare had left, or never warmed.
 */
export async function takeSpare(marks: SpareMarks): Promise<boolean> {
	try {
		await rename(marks.warm, marks.taken);
		return true;
	} catch (error) {
		if (isMissing(error)) return false;
		throw error;
	}
}

/**
 * Say why the spare leaves in its left mark, for its supervisor, and end
 * its wait so. A slot cleared meanwhile has nobody to tell.
 */
async function saidLeft(
	marks: SpareMarks,
	why: string,
	warmed: boolean,
	grew = false,
): Promise<SpareEnd> {
	const said: SpareLeave = { why, warmed, grew };
	try {
		await writeFile(marks.left, JSON.stringify(said));
	} catch {
		// Its slot's folder has gone: no supervisor reads it any more.
	}
	return { left: why };
}

/** Leave, unless a take has landed first: true when the leave landed. */
async function leave(marks: SpareMarks): Promise<boolean> {
	try {
		await unlink(marks.warm);
		return true;
	} catch (error) {
		if (isMissing(error)) return false;
		throw error;
	}
}

async function exists(file: string): Promise<boolean> {
	try {
		await stat(file);
		return true;
	} catch {
		// Not there, or unreadable: no take has landed that it can see.
		return false;
	}
}

function isMissing(error: unknown): boolean {
	return isRecord(error) && error.code === "ENOENT";
}
