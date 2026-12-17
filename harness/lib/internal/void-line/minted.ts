/**
 * The id the void's program mints for the cell a line starts, and
 * whether the record says such an id held the last time.
 *
 * A cell's address is its hypha's tag, and a cell started for a line
 * is up only minutes later where a machine is made for it. So the
 * program mints the hypha's id itself at his Return, the start names
 * it (a sprout's `quest_as`), and the cell makes its hypha under it:
 * the line can then say the address before the cell is there. But a
 * node or a harness from before that key mints its own, and nothing
 * says so until the cell is up. So the line is told the address ahead
 * only where the record shows the last cell begun under a minted id
 * came up answering to it; otherwise it names the cell once it is up,
 * as before, and that start is the proof for the next.
 */

import { mintId } from "../quest/creation/id.ts";

/** An event of the record, as far as this reads one. */
interface Event {
	readonly line?: unknown;
	readonly event?: unknown;
	readonly [field: string]: unknown;
}

/** The address a hypha's id gives its cell. */
const tagOf = (id: string): string => id.slice(id.lastIndexOf("-") + 1);

/**
 * A fresh id for a hypha begun at `at`, dated by the day in UTC, as
 * the start that makes it reads the day (quest/sessions/seeded-id.ts).
 */
export function mintedAt(at: number): string {
	const day = new Date(at);
	// A date whose own parts read as that moment's in UTC, which is
	// what minting dates an id by.
	return mintId(
		"HYPH",
		new Date(day.getUTCFullYear(), day.getUTCMonth(), day.getUTCDate(), 12),
	);
}

/**
 * The minted id of the last cell begun under one, where that cell came
 * up answering to it, by `events` in the order written: a line's
 * `unheld` says the id minted for it (`as`) and its `spawned` the
 * address its cell came up at. Nothing where no such cell has come
 * up, or the last came up at another address.
 */
export function mintedStood(events: readonly Event[]): string | undefined {
	const minted = new Map<string, string>();
	let last: string | undefined;
	let stood = false;
	for (const event of events) {
		if (typeof event.line !== "string") continue;
		if (event.event === "unheld" && typeof event.as === "string") {
			minted.set(event.line, event.as);
		}
		const id = minted.get(event.line);
		if (event.event === "spawned" && id !== undefined) {
			last = id;
			stood = event.cell === tagOf(id);
		}
	}
	return stood ? last : undefined;
}
