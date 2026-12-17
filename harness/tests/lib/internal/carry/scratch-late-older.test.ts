/**
 * A scratch's archive that an arrival never looked at: machines hold
 * different harnesses for days, and one from before a scratch was
 * laid starts its session with the archive lying beside its done
 * file, its record saying it came whole and nothing of a scratch. A
 * newer pi that takes the session up then lays it as it lays one
 * that landed late, where before it read that record as lacking
 * nothing and the session worked on without its notes and labs.
 */

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	awaitsArchive,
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
 * does.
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
		lays: () =>
			laysLate({
				workspaces: one.workspaces,
				session: SESSION,
				now: LATER,
				room: false,
			}),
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

	it("is left alone where the arrival didn't come whole", async () => {
		const one = await cameUnderOlder({ whole: false });

		expect(awaitsArchive(one.workspaces, SESSION, LATER, true)).toBeUndefined();
	});

	it("awaits nothing where the done file names no archive, as a resting session's does", async () => {
		const one = await cameUnderOlder();
		const file = doneFileOf(join(one.scratch, "handover", "kestrel"), SESSION);
		const { scratch: _, ...done } = JSON.parse(readFileSync(file, "utf8"));
		writeFileSync(file, JSON.stringify(done));

		expect(awaitsArchive(one.workspaces, SESSION, LATER, true)).toBeUndefined();
	});
});
