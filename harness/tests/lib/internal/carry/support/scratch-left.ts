/**
 * The scratch a carried session leaves in the tests of what its
 * carry packs and its arrival lays: a lab's output, which goes, and
 * a hidden file right in it, which stays where it was packed; what
 * a done file and an arrival say of it; and an arrival that keeps
 * what it was told of the scratch.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { doneFileOf } from "../../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../../lib/internal/carry/scratch-laid.ts";
import { arrivals, fakeClock, QUEST, SESSION } from "./arriving.ts";
import { folder } from "./machines.ts";
import { wrote } from "./scratch-archive.ts";

/** The name a session's archive of its scratch has, plain. */
export const ARCHIVE = `${SESSION}.scratch.tar`;

/** The scratch a session leaves, in a folder of `made`. */
function leftScratch(made: string[]): string {
	const scratch = join(folder(made, "left"), QUEST);
	wrote(scratch, "labs/out.txt", "ran\n");
	wrote(scratch, ".env", "TOKEN=1\n");
	return scratch;
}

/** What a done file says stayed where {@link leftScratch}'s was packed. */
export const HIDDEN = {
	stayed: [{ path: ".env", why: "a hidden name", needed: true, bytes: 8 }],
	stayedNeededBytes: 8,
};

/** What an arrival is told of {@link leftScratch}'s, laid whole. */
export const LAID = {
	laid: true,
	files: 1,
	bytes: 4,
	stayed: [],
	stayedNeeded: 1,
	packed: HIDDEN,
};

/** What the done file in `from` says, as it was written. */
export const doneIn = (from: string) =>
	JSON.parse(readFileSync(doneFileOf(from, SESSION), "utf8"));

/**
 * An arrival from a handover folder through `arriveAt`, in a home of
 * `made`, that keeps what it was told of the scratch.
 */
const toldArriving =
	(made: string[], arriveAt: ReturnType<typeof arrivals>["arriveAt"]) =>
	async (from: string, clock = fakeClock()) => {
		const told: ScratchLaid[] = [];
		const { whole, said } = await arriveAt(
			folder(made, "arriving"),
			from,
			clock,
			[],
			{ scratchLaid: (laid) => told.push(laid) },
		);
		return { whole, told, said };
	};

/**
 * What a test file of a scratch going with a carried session works
 * with, its folders kept in `made`: a carry, the scratch a session
 * leaves, and an arrival from a handover folder that keeps what it
 * was told of the scratch.
 */
export function leaving(made: string[]) {
	const { carried, arriveAt } = arrivals(made);
	return {
		carried,
		left: () => leftScratch(made),
		arriving: toldArriving(made, arriveAt),
	};
}
