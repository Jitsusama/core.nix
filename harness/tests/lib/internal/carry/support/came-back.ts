/**
 * A session whose hypha's own tree was carried away at a place of its
 * own, landed on a second machine and was carried back from it, and
 * the arrival of that carry on the machine it left, a cloud room,
 * where the tree still stands as it was left; for the tests of what
 * a session's way back does with that tree.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import {
	type ArrivalLine,
	type Arriving,
	arrive,
} from "../../../../../lib/internal/carry/arrive.ts";
import { carryAway } from "../../../../../lib/internal/carry/carry-away.ts";
import type { Room } from "../../../../../lib/internal/carry/room-tree.ts";
import { git } from "../../../../support/git-fixture.ts";
import { fakeClock, scratchOf } from "./arriving.ts";
import { exec, folder } from "./machines.ts";
import { type Cut, cutByHypha, HYPHA } from "./placed.ts";
import { SESSION } from "./settling.ts";

/** A session away and carried back, before its arrival where it left. */
export interface Trip {
	/** The machine it left, its hypha's tree standing where it was cut. */
	readonly at: Cut;
	/** The handover folder the far machine wrote its carry back in. */
	readonly back: string;
	/** The commit its tree was carried back at. */
	readonly head: string;
	/** The room the machine it left is, as an arrival there is handed it. */
	readonly room: Room;
	/** The work tool's records on the machine it left. */
	readonly records: string;
}

/** A session's log on the machine it runs on, which a carry takes. */
function logOf(made: string[], cwd: string): string {
	const file = join(folder(made, "sessions"), `2026-12-18_${SESSION}.jsonl`);
	writeFileSync(
		file,
		`${JSON.stringify({ type: "session", id: SESSION, cwd })}\n`,
	);
	return file;
}

/** What every arrival of these is handed, whichever machine it is on. */
function arrivingAt(
	made: string[],
	from: string,
	home: string,
	records: string,
	say: (line: ArrivalLine) => void,
): Arriving {
	return {
		exec,
		from,
		session: SESSION,
		home,
		scratch: scratchOf(from),
		sessions: folder(made, "store"),
		clock: fakeClock(),
		say,
		timed: () => {},
		takeNotes: async (_quest, notes) => notes.length,
		trees: join(home, "trees"),
		records,
		inUse: () => undefined,
		runsHere: () => false,
		working: () => [],
		moved: () => {},
	};
}

/**
 * Carries the hypha's last session away with its tree, lands it on a
 * far machine, lets `there` work in the tree it landed in, and
 * carries it back from there.
 */
export async function wentAndCameBack(
	made: string[],
	there: (tree: string) => Promise<unknown> = async () => {},
): Promise<Trip> {
	const at = await cutByHypha(made);
	await carryAway({
		exec,
		into: at.from,
		home: at.home,
		quest: HYPHA,
		session: { id: SESSION, cwd: at.home, file: logOf(made, at.home) },
		trees: [at.tree],
		placed: [{ folder: at.tree, place: at.placed }],
	});
	const far = folder(made, "far");
	const state = folder(made, "state");
	const landed = await arrive(
		arrivingAt(made, at.from, far, join(state, "far"), () => {}),
	);
	if (!landed) throw new Error("the session didn't land on the far machine");
	const tree = join(far, relative(at.home, at.placed));
	// The arrival made it, so it says nothing yet of who commits there.
	await git(tree, "config", "user.email", "test@example.com");
	await git(tree, "config", "user.name", "Test");
	await git(tree, "config", "commit.gpgsign", "false");
	await there(tree);
	const back = join(dirname(at.from), "osprey");
	await carryAway({
		exec,
		into: back,
		home: far,
		quest: HYPHA,
		session: { id: SESSION, cwd: far, file: logOf(made, far) },
		trees: [tree],
	});
	const root = folder(made, "room");
	const room = {
		trees: join(root, "trees"),
		store: join(root, "store"),
		making: join(root, "work", ".arriving"),
		aside: join(root, "work", ".returned"),
	};
	mkdirSync(room.trees);
	return {
		at,
		back,
		head: (await git(tree, "rev-parse", "HEAD")).trim(),
		room,
		records: join(state, "cut"),
	};
}

/**
 * Arrives back on the machine the session left, with no pi running
 * it there, nothing working in its trees and no other session of its
 * hypha seated, unless `more` says otherwise; answers whether it was
 * whole and the line said of its tree.
 */
export async function comesBack(
	made: string[],
	trip: Trip,
	more: Partial<Arriving> = {},
) {
	const said: ArrivalLine[] = [];
	const whole = await arrive({
		...arrivingAt(made, trip.back, trip.at.home, trip.records, (line) =>
			said.push(line),
		),
		leftFrom: trip.at.from,
		room: trip.room,
		seated: () => undefined,
		...more,
	});
	const [tree] = said.filter((line) => line.kind === "tree");
	return { whole, tree };
}
