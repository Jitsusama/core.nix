/**
 * Packs a quest's scratch into the one archive a carry takes of it,
 * and says what stayed. Nothing is packed yet: the cases that hold
 * it to what it is to do stand first.
 */

import type { Bounds, StayedSaid } from "./scratch-goes.ts";

/** What a done file says of its scratch: the archive, and what stayed. */
export interface ScratchPacked extends StayedSaid {
	/** The archive's name, beside the done file. */
	readonly file: string;
	/** How many files it holds, and their bytes. */
	readonly files: number;
	readonly bytes: number;
}

/** What packing a scratch needs. */
export interface Packing {
	/** The quest's scratch folder. */
	readonly scratch: string;
	/** The folder the archive is written in. */
	readonly into: string;
	/** The archive's name there. */
	readonly name: string;
	/** Paths the carry takes by another way, which stay unnamed. */
	readonly taken: readonly string[];
	/** The bounds it is held to; a test names smaller. */
	readonly bounds?: Bounds;
}

/** The name of the archive a carry of `session` writes. */
export function scratchArchiveOf(session: string): string {
	return `${session}.scratch.tar`;
}

/**
 * Packs `scratch` beside a done file in `into`, answering what the
 * done file says of it and the names to place, or nothing where no
 * scratch is named or it holds nothing.
 */
export async function packedBeside(
	scratch: string | undefined,
	into: string,
	session: string,
	taken: readonly string[],
): Promise<
	| { readonly said: ScratchPacked; readonly placed: readonly string[] }
	| undefined
> {
	if (scratch === undefined) return undefined;
	const name = scratchArchiveOf(session);
	const said = await packScratch({ scratch, into, name, taken });
	return said === undefined ? undefined : { said, placed: [name] };
}

/** Packs the scratch, or answers nothing where it holds nothing. */
export async function packScratch(
	_packing: Packing,
): Promise<ScratchPacked | undefined> {
	return undefined;
}
