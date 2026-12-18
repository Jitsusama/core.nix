/**
 * The one file that holds a machine's whole sweep to listing.
 *
 * Every clock of the sweep counts days a machine may spend switched
 * off: a parked session's tree goes seven days from its park, a live
 * session's idle snapshot in hours, a hypha's and a carried tree a day
 * after its first listing, kept work at thirty days. A machine stopped
 * for longer than those wakes with every one of them past, and its
 * first sweep takes what each session then cuts again at once. So a
 * machine can be held: while a file named {@link SWEEP_HELD_FILE}
 * stands in the work state folder, beside `sweep.log`, every pass of
 * the sweep that removes, moves aside or releases anything takes
 * nothing, the sweeper outside every host and a host's own sweep
 * alike. It is a file on disk, so it stands through a boot, until it
 * is removed.
 *
 * Its first line is said with the hold, for who laid it and why. It
 * is read again before each take, so one laid while a run takes stops
 * the rest of that run. Where it can't be told whether it stands, the
 * machine is held. A held pass writes no list a later pass would take
 * by, so no day begins under the hold; a day that began before it
 * runs on.
 *
 * Known wrong: a session's own command can remove the file, as it can
 * write beside it; and a host on a build from before this file was
 * read sweeps through the hold, so on a machine that wakes held the
 * sweeper outside the hosts must run first, its word standing every
 * host down.
 */

import { lstatSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { oneLine } from "./stranded.ts";

/** The file, in the work state folder, that holds every pass to listing. */
export const SWEEP_HELD_FILE = "sweep-list-only";

/** The most of a hold's file read for the line it says. */
const HELD_SAYS_BYTES = 4096;

/** The most of its first line a pass says. */
const HELD_SAYS_CHARS = 200;

/** A hold on this machine's passes, as their lines say it. */
export interface Held {
	/** Why the passes only list. */
	readonly why: string;
	/** What lifts it, as follows «a pass once». */
	readonly once: string;
	/** The hold named, for a pass it stops between takes. */
	readonly laid: string;
}

/**
 * Why this machine's passes only list, said with what lifts it, or
 * nothing where the file at `file` doesn't stand. A file that can't be
 * told to stand or not holds the machine.
 */
export function heldToListing(file: string): Held | undefined {
	let text: string;
	try {
		const held = lstatSync(file);
		text =
			held.isFile() && held.size <= HELD_SAYS_BYTES
				? readFileSync(file, "utf8")
				: "";
	} catch (error) {
		const missing =
			error instanceof Error && "code" in error && error.code === "ENOENT";
		if (missing) return undefined;
		const why = error instanceof Error ? error.message : String(error);
		return {
			why: `since whether ${file} stands couldn't be read (${oneLine(why)})`,
			once: "it can be read, and no such file stands,",
			laid: `a hold at ${file} that couldn't be read`,
		};
	}
	const [first = ""] = text.split("\n");
	const says = [...oneLine(first).replace(/\.+$/, "")]
		.slice(0, HELD_SAYS_CHARS)
		.join("");
	return {
		why: `while ${file} stands${says === "" ? "" : `, which says: ${says}`}`,
		once: "that file is removed",
		laid: `the hold laid at ${file}`,
	};
}

/**
 * The hold on the whole sweep of the machine whose work state folder
 * is `state`, or nothing where none stands.
 */
export function sweepHeld(state: string): Held | undefined {
	return heldToListing(join(state, SWEEP_HELD_FILE));
}

/**
 * What a pass over `what` says once, in place of taking, under `held`:
 * as `session folders: this machine's sweep is held to listing, ...`.
 */
export function heldLine(what: string, held: Held): string {
	return `${what}: this machine's sweep is held to listing, so this pass takes nothing, ${held.why}; a pass once ${held.once} takes as before.`;
}
