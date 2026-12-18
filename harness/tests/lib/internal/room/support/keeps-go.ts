/**
 * What the tests of a keep's going share: a folder set aside whose
 * git work is kept beside its hypha's record, that folder's going as
 * the pass that takes it tells its keep, a pass over the keeps at a
 * time with the lines its Journeys took, a day of a machine's
 * running after a pass names them, and the mark a pass left.
 */

import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { WENT_NOTE } from "../../../../../lib/internal/room/lane-aside.ts";
import { KEPT_FOR_MS } from "../../../../../lib/internal/room/lane-aside-keep.ts";
import {
	GOES_NOTE,
	type KeepsGoing,
	keepsGo,
	SEEN_EACH_MS,
} from "../../../../../lib/internal/room/lane-aside-keep-goes.ts";
import { workKept } from "../../../../../lib/internal/room/lane-aside-work.ts";
import { commit, folder, lies } from "../../carry/support/machines.ts";
import { asides, keepOf, NOTE } from "./aside.ts";

export const iso = (ms: number) => new Date(ms).toISOString();

/** A keep's day, where it is the day its folder went. */
export const BY_WENT = "the day its folder went";

/**
 * What a file of these tests sets up once: the folders its tests
 * make, removed after each, and a folder set aside among them whose
 * one repository holds a commit no remote has, kept at NOW, with its
 * hypha's record; by `note` where the folder's own isn't the one
 * every test shares.
 */
export function keepsKept() {
	const { made, aside } = asides();
	const keptAside = async (note: typeof NOTE = NOTE) => {
		const set = await aside();
		const head = await commit(set.clone, "work.txt", "only here\n");
		const record = join(folder(made, "quests"), "QEST-20261205-ABC123");
		mkdirSync(record);
		writeFileSync(join(record, "README.md"), "# A hypha\n");
		const keep = keepOf(
			await workKept(set.asking, set.at, { ...note, record }),
		);
		return { ...set, head, record, keep, place: dirname(set.at) };
	};
	return { made, keptAside };
}
export type Kept = Awaited<
	ReturnType<ReturnType<typeof keepsKept>["keptAside"]>
>;

/** The folder goes at `when`, as the pass that takes it tells its keep. */
export function folderWent(at: Kept, when: number, keep = at.keep.at) {
	writeFileSync(
		join(keep, WENT_NOTE),
		`${JSON.stringify({ folder: at.at, went: iso(when), noneBefore: iso(when + KEPT_FOR_MS), record: at.record })}\n`,
	);
	rmSync(at.at, { recursive: true, force: true });
}

/** What a pass at `now` did with the keeps, and the lines its hyphae's Journeys took. */
export async function passAt(
	at: Kept,
	now: number,
	over: Partial<KeepsGoing> = {},
) {
	const lines: string[] = [];
	const ask: KeepsGoing = {
		kept: at.kept,
		lies: (name) =>
			lies(join(at.place, name)) === "there" ? join(at.place, name) : undefined,
		journal: (_record, line) => {
			lines.push(line);
			return true;
		},
		now: () => now,
		...over,
	};
	return { went: await keepsGo(ask), lines };
}

/**
 * A pass names the keeps at `named` and the machine runs on through
 * the day after, a pass each hour, the last an hour short of the
 * day: what the pass that named did.
 */
export async function namedADay(
	at: Kept,
	named: number,
	over: Partial<KeepsGoing> = {},
) {
	const first = await passAt(at, named, over);
	for (let hour = 1; hour < 24; hour += 1) {
		await passAt(at, named + hour * SEEN_EACH_MS, over);
	}
	return first;
}

/** The mark a pass left in `keep`. */
export const markOf = (keep: string) =>
	JSON.parse(readFileSync(join(keep, GOES_NOTE), "utf8"));
