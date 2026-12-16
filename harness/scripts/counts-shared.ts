/**
 * The day's counts a run asked from another machine may read.
 */

/** A count as its section offers it. */
export interface Counted {
	readonly name: string;
	readonly day: string;
	readonly rows: readonly Readonly<Record<string, string | number>>[];
}

/** A section its own code left out, and why. */
export interface LeftOut {
	readonly name: string;
	readonly leftOut: string;
}

export function notHeld(
	_rows: Counted["rows"],
	_words: readonly string[],
	_machines: ReadonlySet<string> | undefined,
): string | undefined {
	return undefined;
}

export function shareCounts(
	_day: string,
	_offered: readonly (Counted | LeftOut)[],
	_machines: ReadonlySet<string> | undefined,
	_folder?: string,
): string {
	return "";
}
