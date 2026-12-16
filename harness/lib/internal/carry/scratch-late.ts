/**
 * The archive of a scratch that landed after its arrival came on
 * without it.
 */

import type { Handover } from "./handover.ts";
import type { ScratchLaid } from "./scratch-laid.ts";

/** What a note of a scratch laid late is typed as in a session's log. */
export const LAID_LATE_TOLD = "carry-scratch-laid-late";

/** An arrival that came on without its scratch's archive, still waited on. */
export interface Awaited {
	/** The hypha's scratch here, which the archive is laid into. */
	readonly scratch: string;
	/** The machine the session came from. */
	readonly from: string;
	/** Where the archive lands, beside its done file. */
	readonly archive: string;
	/** The bytes its done file gives it, where it says. */
	readonly bytes?: number;
	readonly handover: Handover;
	/** The arrival's record as it was read. */
	readonly record: Readonly<Record<string, unknown>>;
}

/** An archive that landed late, laid. */
export interface LaidLate {
	readonly laid: ScratchLaid;
	/** Where the arrival's record was written anew, or nothing where it wasn't. */
	readonly record?: string;
	/** Why the record wasn't written anew, or wasn't said home. */
	readonly unsaid: readonly string[];
}

/** Nothing is awaited yet. */
export function awaitsArchive(
	_workspaces: string,
	_session: string,
	_now: number = Date.now(),
): Awaited | undefined {
	return undefined;
}

/** Nothing is laid yet. */
export function layLanded(
	_awaited: Awaited,
	_session: string,
	_at: { readonly now: number; readonly room: boolean },
): LaidLate | undefined {
	return undefined;
}

/** Nothing is said yet. */
export function laidLateSaid(
	_session: string,
	_awaited: Awaited,
	_late: LaidLate,
): string {
	return "";
}
