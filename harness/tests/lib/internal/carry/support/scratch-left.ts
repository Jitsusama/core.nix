/**
 * The scratch a carried session leaves in the tests of what its
 * carry packs and its arrival lays: a lab's output, which goes, and
 * a hidden file right in it, which stays where it was packed; what
 * a done file and an arrival say of it; and an arrival that keeps
 * what it was told of the scratch, one whose archive comes half a
 * minute into its wait, and what is asked of an archive once its
 * arrival came on without it.
 */

import { readFileSync, renameSync } from "node:fs";
import { dirname, join } from "node:path";
import { expect } from "vitest";
import { recordArrival } from "../../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../../lib/internal/carry/scratch-laid.ts";
import {
	awaitsArchive,
	laysLate,
} from "../../../../../lib/internal/carry/scratch-late.ts";
import { arrivals, fakeClock, QUEST, SESSION, scratchOf } from "./arriving.ts";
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
 * The arrival from `from` recorded as one that ended `whole` and
 * was told `told` of its scratch, held to be awaited by the
 * session's own pi five minutes on, by the arrival's why; answers
 * what a `pi-carry lays` asked then does.
 */
export function askedLater(
	from: string,
	whole: boolean,
	told: readonly ScratchLaid[],
) {
	const scratch = scratchOf(from);
	const workspaces = dirname(scratch);
	const came = Date.parse("2026-12-18T12:00:00.000Z");
	recordArrival(scratch, SESSION, {
		at: new Date(came).toISOString(),
		from: "kestrel",
		whole,
		said: [],
		scratch: told[0],
	});
	const now = came + 5 * 60_000;
	expect(
		awaitsArchive(workspaces, SESSION, now),
		"the session's own pi awaits it by the arrival's why",
	).toMatchObject({ archive: join(from, ARCHIVE), bytes: 2560 });
	return () => laysLate({ workspaces, session: SESSION, now, room: false });
}

/**
 * What a test file of a scratch going with a carried session works
 * with, its folders kept in `made`: a carry, the scratch a session
 * leaves, an arrival from a handover folder that keeps what it was
 * told of the scratch, and one whose archive, put aside at `away`,
 * comes under its name half a minute into its wait, held to have
 * waited until then for that archive alone.
 */
export function leaving(made: string[]) {
	const { carried, arriveAt } = arrivals(made);
	const arriving = toldArriving(made, arriveAt);
	return {
		carried,
		left: () => leftScratch(made),
		arriving,
		arrivingAsItComes: async (from: string, away: string) => {
			const clock = fakeClock((now) => {
				if (now === 30_000) renameSync(away, join(from, ARCHIVE));
			});
			const arrived = await arriving(from, clock);
			expect(clock.now(), "it waited until the archive came").toBe(30_000);
			expect(arrived.said[0]).toMatchObject({
				kind: "waiting",
				lacking: [join(from, ARCHIVE)],
				owed: 2560,
			});
			return arrived;
		},
	};
}
