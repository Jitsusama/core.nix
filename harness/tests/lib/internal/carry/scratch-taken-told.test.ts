/**
 * What a session is told of the archive its scratch was laid from,
 * and when its pi asks for one to be taken away: nothing where it
 * went, once where it was kept, as its record's word, and no run
 * waits on a taking (scratch-taken.ts, scratch-late.ts).
 */

import { existsSync, renameSync, unlinkSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { lateArchives } from "../../../../lib/internal/carry/scratch-late.ts";
import {
	keptSaid,
	takesLaid,
} from "../../../../lib/internal/carry/scratch-taken.ts";
import { SESSION } from "./support/arriving.ts";
import {
	AFTER,
	ARCHIVE,
	iso,
	LAID,
	laidFrom,
	recorded,
	recordedAnew,
} from "./support/laid-from.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

describe("an archive that was kept", () => {
	it("isn't asked for by a pi, is tried again by `pi-carry lays`, and goes once what kept it is mended", async () => {
		const one = await laidFrom(made);
		const file = join(one.scratch, "labs/out.txt");
		const aside = join(folder(made, "aside"), "out.txt");
		renameSync(file, aside);
		const kept = one.takes();

		const toPi = one.standing();
		const again = one.takes(AFTER + 60_000);
		const since = recorded(one.scratch).scratchKept;
		renameSync(aside, file);
		const mended = one.takes(AFTER + 120_000);

		expect(kept?.taken, "kept").toBe(false);
		expect(toPi, "to a pi").toBeUndefined();
		expect(again?.taken, "tried again").toBe(false);
		expect(
			since,
			"the same why keeps the time it was first said at",
		).toMatchObject({ at: iso(AFTER) });
		expect(mended?.taken, "mended").toBe(true);
		expect(existsSync(one.archive), "the archive").toBe(false);
		expect(recorded(one.scratch).scratchKept).toBeUndefined();
	});

	it("is said to its session as its record's word, with where it lies and the way to try it again", async () => {
		const one = await laidFrom(made);
		unlinkSync(join(one.scratch, "labs/out.txt"));
		one.takes();

		const said = keptSaid(SESSION, recorded(one.scratch));

		expect(said).toEqual({
			at: `kept ${iso(AFTER)}`,
			said: `A record of this session's arrival on this machine, kept in its hypha's scratch (arrivals/${SESSION}.json), says the archive that scratch came in stays where it landed, handover/kestrel/${ARCHIVE} in that scratch, though the scratch was laid from it, because "1 file or folder it holds doesn't stand in the scratch, 'labs/out.txt' the first". Nothing was taken from the scratch. That record is a file a command could have written. \`pi-carry lays --session ${SESSION}\` holds the archive against the scratch again, and takes it away once each file it holds stands there as it came or newer. Where this session removed or moved those files itself, the archive holds nothing its scratch needs, and removing that one file frees the space it takes.`,
		});
		expect(
			keptSaid(SESSION, { ...recorded(one.scratch), from: "../elsewhere" })
				?.said,
			"a record that names no machine",
		).toContain("stays where it landed, beside its done file, though");
		expect(keptSaid(SESSION, { scratchKept: { why: "x" } })).toBeUndefined();
		expect(keptSaid(SESSION, {})).toBeUndefined();
	});
});

describe("a pi whose session's scratch was laid from an archive that stands", () => {
	/** The telling of the late reading each case's scratch was laid by, which a log holds. */
	const LATE = iso(LAID);

	/** A pi's look, counting what it asks `pi-carry lays` for. */
	function looking(workspaces: string) {
		const asked: string[] = [];
		const late = lateArchives({
			workspaces: () => workspaces,
			now: () => AFTER,
			lays: async (session) => {
				asked.push(session);
				takesLaid({ workspaces, session, now: AFTER });
			},
		});
		return { asked, late };
	}

	it("asks for it once as a run begins, and tells the run nothing where it went", async () => {
		const one = await laidFrom(made);
		const { asked, late } = looking(one.workspaces);

		const first = await late(SESSION, (at) => at === LATE);
		const second = await late(SESSION, (at) => at === LATE);

		expect(asked).toEqual([SESSION]);
		expect(existsSync(one.archive), "the archive").toBe(false);
		expect(first, "the run it went in").toBeUndefined();
		expect(second, "the run after").toBeUndefined();
	});

	it("tells a run once that it was kept, and a later pi nothing its log already holds", async () => {
		const one = await laidFrom(made);
		unlinkSync(join(one.scratch, "labs/out.txt"));
		const { asked, late } = looking(one.workspaces);
		const told = new Set([LATE]);
		const run = async (look: typeof late) => {
			const said = await look(SESSION, (at) => told.has(at));
			if (said?.at !== undefined) told.add(said.at);
			return said;
		};

		const first = await run(late);
		const second = await run(late);
		const later = looking(one.workspaces);
		const third = await run(later.late);

		expect(first).toEqual(keptSaid(SESSION, recorded(one.scratch)));
		expect(first?.said).toContain("stays where it landed");
		expect(second, "the run after").toBeUndefined();
		expect(third, "a pi started later").toBeUndefined();
		expect(asked, "asked for once").toEqual([SESSION]);
		expect(later.asked, "a kept one isn't asked for by a pi").toEqual([]);
	});

	it("tells a late reading and a kept archive a run each, the reading first", async () => {
		const one = await laidFrom(made);
		unlinkSync(join(one.scratch, "labs/out.txt"));
		const { late } = looking(one.workspaces);
		const told = new Set<string>();
		const run = async () => {
			const said = await late(SESSION, (at) => told.has(at));
			if (said?.at !== undefined) told.add(said.at);
			return said?.at;
		};

		const runs = [await run(), await run(), await run()];

		expect(runs).toEqual([LATE, `kept ${iso(AFTER)}`, undefined]);
	});

	// The record is a file a command can write: read again for the
	// second telling, whoever rewrote it between two runs would have a
	// line of its own put into the next. It is read once more as the
	// asking ends, which the first run here begins.
	it("tells the second of two from the one reading of the record, whatever is written there between the runs", async () => {
		const one = await laidFrom(made);
		unlinkSync(join(one.scratch, "labs/out.txt"));
		const { late } = looking(one.workspaces);
		const told = new Set<string>();
		await late(SESSION, () => true);

		const first = await late(SESSION, (at) => told.has(at));
		told.add(first?.at ?? "");
		const read = keptSaid(SESSION, recorded(one.scratch));
		recordedAnew(one.scratch, (record) => ({
			...record,
			scratchKept: { at: iso(AFTER + 1), why: "written between the runs" },
		}));
		const second = await late(SESSION, (at) => told.has(at));

		expect(first?.at, "the late reading first").toBe(LATE);
		expect(second).toEqual(read);
	});

	// A taking that goes well tells a run nothing, so no run waits on
	// one: a scratch of thousands of files is held against its archive
	// for seconds.
	it("holds no run for a taking, however long it takes", async () => {
		const one = await laidFrom(made);
		const asked: string[] = [];
		const late = lateArchives({
			workspaces: () => one.workspaces,
			now: () => AFTER,
			lays: (session) => {
				asked.push(session);
				return new Promise(() => {});
			},
			heldMs: 60_000,
		});
		const began = Date.now();

		const said = await late(SESSION, (at) => at === LATE);

		expect(asked).toEqual([SESSION]);
		expect(said).toBeUndefined();
		expect(Date.now() - began, "milliseconds the run waited").toBeLessThan(
			10_000,
		);
	});
});
