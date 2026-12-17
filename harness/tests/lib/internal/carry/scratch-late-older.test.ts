/**
 * A scratch's archive that an arrival never looked at: machines hold
 * different harnesses for days, and one from before a scratch was
 * laid starts its session with the archive lying beside its done
 * file, its record saying it came whole and nothing of a scratch. A
 * newer pi that takes the session up then lays it as it lays one
 * that landed late, where before it read that record as lacking
 * nothing and the session worked on without its notes and labs.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	awaitsArchive,
	laidLateSaid,
	laysLate,
} from "../../../../lib/internal/carry/scratch-late.ts";
import { cameWithout } from "./support/came-without.ts";
import { folder, removeAll } from "./support/machines.ts";

const SESSION = "01a19111-fff0-70a1-9301-f505d5634bf6";
const QUEST = "QEST-20261217-0LD3RH";

/** When the arrival ended, and five minutes on, as a newer pi takes it up. */
const CAME = Date.parse("2026-12-17T08:20:00.000Z");
const LATER = CAME + 5 * 60_000;
const iso = (at: number) => new Date(at).toISOString();

const made: string[] = [];
afterEach(() => removeAll(made));

/**
 * The session as a harness from before a scratch was laid left it:
 * its archive beside its done file, and an arrival's record that
 * says it came whole and `more`, nothing of a scratch unless `more`
 * does. The record is what the harness of 14 December wrote, which
 * the rooms of 17 December ran: its `pi-carry` kept when it ended,
 * where from, whether it came whole and each line it said, and knew
 * of no archive.
 */
async function cameUnderOlder(more: Record<string, unknown> = {}) {
	const one = await cameWithout({
		workspaces: folder(made, "workspaces"),
		left: join(folder(made, "left"), QUEST),
		held: folder(made, "held"),
		session: SESSION,
		quest: QUEST,
		came: CAME,
	});
	one.lands();
	recordArrival(one.scratch, SESSION, {
		at: iso(CAME),
		from: "kestrel",
		whole: true,
		said: [],
		...more,
	});
	return {
		...one,
		lays: (now = LATER) =>
			laysLate({
				workspaces: one.workspaces,
				session: SESSION,
				now,
				room: false,
			}),
		/** Writes its done file anew, changed by `change`. */
		doneAnew: (change: (done: Record<string, unknown>) => object) => {
			const file = doneFileOf(
				join(one.scratch, "handover", "kestrel"),
				SESSION,
			);
			writeFileSync(
				file,
				JSON.stringify(change(JSON.parse(readFileSync(file, "utf8")))),
			);
		},
	};
}

describe("a scratch's archive an arrival never looked at", () => {
	it("is awaited where the arrival's record says nothing of a scratch and its done file names one", async () => {
		const one = await cameUnderOlder();

		expect(awaitsArchive(one.workspaces, SESSION, LATER)).toMatchObject({
			scratch: one.scratch,
			from: "kestrel",
			archive: join(
				one.scratch,
				"handover",
				"kestrel",
				`${SESSION}.scratch.tar`,
			),
		});
	});

	it("is laid by one asking, and the record then says its scratch and when", async () => {
		const one = await cameUnderOlder();

		const lays = one.lays();

		expect(lays).toMatchObject({ did: "read", late: { unsaid: [] } });
		expect(readFileSync(join(one.scratch, "labs/out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(recordRead(one.scratch, SESSION)).toMatchObject({
			whole: true,
			scratch: { laid: true, files: 1, bytes: 4 },
			scratchLate: iso(LATER),
		});
		expect(
			awaitsArchive(one.workspaces, SESSION, LATER, true),
			"laid, it is awaited no longer",
		).toBeUndefined();
	});

	// What this laying meets that one minutes after an arrival doesn't:
	// a scratch the session has worked in since. Both times are set
	// here, since the packed file bears the real clock's.
	it("leaves a file the session wrote there since, and says what comes back", async () => {
		const one = await cameUnderOlder();
		const since = join(one.scratch, "labs/out.txt");
		mkdirSync(join(one.scratch, "labs"), { recursive: true });
		writeFileSync(since, "ran again\n");
		const written = Date.now() + 60_000;
		utimesSync(since, written / 1000, written / 1000);

		one.lays(written + 60_000);

		expect(readFileSync(since, "utf8")).toBe("ran again\n");
		const record = recordRead(one.scratch, SESSION) as Record<string, unknown>;
		expect(record).toMatchObject({
			scratch: { stayed: [{ path: "labs/out.txt", why: "newer here" }] },
		});
		const told = laidLateSaid(SESSION, "kestrel", one.scratch, record);
		expect(told?.said).toContain(
			"says the archive of that scratch wasn't laid as the session started here and was laid at",
		);
		expect(told?.said).toContain(
			"A file removed or moved in that scratch since the session arrived is back as it left, and one that is newer there stays.",
		);
	});

	it("is left alone where the record says of its scratch that it was laid", async () => {
		const one = await cameUnderOlder({
			scratch: { laid: true, files: 1, bytes: 4, stayed: [], stayedNeeded: 0 },
		});

		expect(awaitsArchive(one.workspaces, SESSION, LATER, true)).toBeUndefined();
		expect(one.lays()).toBeUndefined();
		expect(
			existsSync(join(one.scratch, "labs/out.txt")),
			"nothing is laid over what an arrival laid",
		).toBe(false);
	});

	// The record says nothing, so the done file is all that ties the
	// archive to this session's arrival.
	it.each<[string, (done: Record<string, unknown>) => object]>([
		[
			"names no archive, as a resting session's does",
			({ scratch: _, ...done }) => done,
		],
		["is another session's", (done) => ({ ...done, session: "another" })],
		[
			"is another hypha's",
			(done) => ({ ...done, quest: "QEST-20261217-0THER1" }),
		],
		[
			"was written after the arrival came, as a later carry's is",
			(done) => ({ ...done, at: iso(CAME + 2 * 60_000) }),
		],
	])("awaits nothing where the done file %s", async (_what, change) => {
		const one = await cameUnderOlder();
		one.doneAnew(change);

		expect(awaitsArchive(one.workspaces, SESSION, LATER, true)).toBeUndefined();
	});

	it("is awaited where its done file was written as the arrival came, by two clocks", async () => {
		const one = await cameUnderOlder();
		one.doneAnew((done) => ({ ...done, at: iso(CAME + 30_000) }));

		expect(
			awaitsArchive(one.workspaces, SESSION, LATER),
			"half a minute after, which two clocks may differ by",
		).toBeDefined();
	});
});
