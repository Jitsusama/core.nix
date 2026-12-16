/**
 * A scratch's archive that lands after its arrival came on without
 * it, through real git: the arrival waits a minute for the archive
 * alone, then starts its session told the size it lacks. A share
 * that is slow brings the archive minutes later, and nothing laid
 * it: the session worked on without its notes and labs, and its
 * arrival's record said for good that its scratch wasn't laid, which
 * keeps the machine it left from being stopped.
 */

import {
	existsSync,
	readFileSync,
	renameSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { arrivalHomeOf } from "../../../../lib/internal/carry/arrival-home.ts";
import {
	type ArrivalRecord,
	arrivalRecordOf,
	recordArrival,
	recordRead,
} from "../../../../lib/internal/carry/arrival-record.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import {
	awaitsArchive,
	laidLateSaid,
	layLanded,
} from "../../../../lib/internal/carry/scratch-late.ts";
import { arrivals, QUEST, SESSION, scratchOf } from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { wrote } from "./support/scratch-archive.ts";

const ARCHIVE = `${SESSION}.scratch.tar`;

/** When the arrival ended, and five minutes on, as its archive lands. */
const CAME = Date.parse("2026-12-16T12:00:00.000Z");
const LANDED = CAME + 5 * 60_000;
const iso = (at: number) => new Date(at).toISOString();

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** What the archive holds once laid, a hidden file having stayed where it was packed. */
const LAID = {
	laid: true,
	files: 1,
	bytes: 4,
	stayed: [],
	stayedNeeded: 1,
	packed: { stayed: [{ path: ".env", why: "a hidden name", needed: true }] },
};

/**
 * A session that came on without its scratch's archive, which a share
 * still holds back: its arrival's record, as the arrival wrote it,
 * and what lands the archive beside its done file.
 */
async function cameOn(record: Partial<ArrivalRecord> = {}) {
	const left = join(folder(made, "left"), QUEST);
	wrote(left, "labs/out.txt", "ran\n");
	wrote(left, ".env", "TOKEN=1\n");
	const { from } = await carried(undefined, { scratch: left });
	const held = join(from, "..", ARCHIVE);
	renameSync(join(from, ARCHIVE), held);
	const told: ScratchLaid[] = [];
	const { whole } = await arriveAt(
		folder(made, "arriving"),
		from,
		undefined,
		[],
		{ scratchLaid: (laid) => told.push(laid) },
	);
	const scratch = scratchOf(from);
	const [lacking] = told;
	recordArrival(scratch, SESSION, {
		at: iso(CAME),
		from: "kestrel",
		whole,
		said: [],
		...(lacking === undefined ? {} : { scratch: lacking }),
		...record,
	});
	return {
		from,
		scratch,
		workspaces: dirname(scratch),
		lacking,
		lands: () => renameSync(held, join(from, ARCHIVE)),
	};
}

/** A scratch whose archive wasn't laid, for `why`, as a record says one. */
const unlaidFor = (why: string): ScratchLaid => ({
	stayed: [{ path: ARCHIVE, why, needed: true }],
	stayedNeeded: 1,
	laid: false,
	files: 0,
	bytes: 0,
});

/** The session's arrival as its record under `scratch` says it now. */
const recorded = (scratch: string) =>
	recordRead(scratch, SESSION) as Record<string, unknown>;

describe("a scratch's archive that lands after its arrival came on", () => {
	it("is awaited by the arrival's record, and laid once it lands, the record written anew", async () => {
		const one = await cameOn();

		const awaited = awaitsArchive(one.workspaces, SESSION, CAME);

		expect(awaited).toMatchObject({
			scratch: one.scratch,
			from: "kestrel",
			archive: join(one.from, ARCHIVE),
			bytes: 2560,
		});
		if (awaited === undefined) return;
		expect(
			layLanded(awaited, SESSION, { now: CAME + 60_000, room: false }),
			"nothing is laid while it hasn't landed",
		).toBeUndefined();

		one.lands();
		const late = layLanded(awaited, SESSION, { now: LANDED, room: false });

		expect(late?.laid).toEqual(LAID);
		expect(readFileSync(join(one.scratch, "labs/out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(late?.record).toBe(arrivalRecordOf(one.scratch, SESSION));
		expect(late?.unsaid).toEqual([]);
		expect(recorded(one.scratch)).toMatchObject({
			at: iso(CAME),
			from: "kestrel",
			whole: true,
			scratch: LAID,
			scratchLate: iso(LANDED),
		});
		expect(
			awaitsArchive(one.workspaces, SESSION, LANDED),
			"laid, it is awaited no longer",
		).toBeUndefined();
	});

	it("says in the arrival's own words that one landing later is laid", async () => {
		const one = await cameOn();

		expect(one.lacking?.stayed).toEqual([
			{
				path: ARCHIVE,
				why: "the archive isn't here, 2560 bytes by its done file, and where it lands later the session's pi lays it as its next run begins",
				needed: true,
			},
		]);
	});

	it("is left where only part of it has landed, by the size its done file gives it", async () => {
		const one = await cameOn();
		const awaited = awaitsArchive(one.workspaces, SESSION, CAME);
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(512));

		expect(awaited).toBeDefined();
		if (awaited === undefined) return;
		expect(
			layLanded(awaited, SESSION, { now: LANDED, room: false }),
		).toBeUndefined();
		expect(recorded(one.scratch).scratch).toEqual(one.lacking);
	});

	it("is read once where it doesn't hold up, its record then saying why and nothing awaiting it", async () => {
		const one = await cameOn();
		const awaited = awaitsArchive(one.workspaces, SESSION, CAME);
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(2560));

		expect(awaited).toBeDefined();
		if (awaited === undefined) return;
		const late = layLanded(awaited, SESSION, { now: LANDED, room: false });

		expect(late?.laid.laid, "it wasn't laid").toBe(false);
		const [archive] = late?.laid.stayed ?? [];
		expect(archive?.path).toBe(ARCHIVE);
		expect(archive?.why).not.toContain("the archive isn't here");
		expect(recorded(one.scratch)).toMatchObject({
			scratch: { laid: false, stayed: [archive] },
			scratchLate: iso(LANDED),
		});
		expect(awaitsArchive(one.workspaces, SESSION, LANDED)).toBeUndefined();
	});

	it("is said home on a room, as the arrival's own word was, and nowhere off one", async () => {
		const room = await cameOn();
		const desk = await cameOn();
		room.lands();
		desk.lands();
		const awaitedBy = (one: { workspaces: string }) => {
			const awaited = awaitsArchive(one.workspaces, SESSION, CAME);
			if (awaited === undefined) throw new Error("nothing is awaited");
			return awaited;
		};

		layLanded(awaitedBy(room), SESSION, { now: LANDED, room: true });
		layLanded(awaitedBy(desk), SESSION, { now: LANDED, room: false });

		const home = arrivalHomeOf(room.scratch, SESSION);
		expect(JSON.parse(readFileSync(home, "utf8"))).toEqual({
			session: SESSION,
			at: iso(CAME),
			whole: true,
			scratch: LAID,
		});
		expect(
			existsSync(arrivalHomeOf(desk.scratch, SESSION)),
			"a word home from a machine that is no room",
		).toBe(false);
	});

	it("is laid all the same where the record can't be written anew, which is said", async () => {
		const one = await cameOn();
		const awaited = awaitsArchive(one.workspaces, SESSION, CAME);
		const records = join(one.scratch, "arrivals");
		renameSync(records, `${records}-kept`);
		symlinkSync(`${records}-kept`, records);
		one.lands();

		expect(awaited).toBeDefined();
		if (awaited === undefined) return;
		const late = layLanded(awaited, SESSION, { now: LANDED, room: true });

		expect(late?.laid).toEqual(LAID);
		expect(late?.record).toBeUndefined();
		expect(late?.unsaid).toHaveLength(1);
		expect(late?.unsaid[0]).toContain(
			"Its arrival's record still says the archive wasn't laid",
		);
		expect(
			existsSync(arrivalHomeOf(one.scratch, SESSION)),
			"a word home that its own record doesn't bear out",
		).toBe(false);
	});
});

describe("an arrival's record, read for an archive still to land", () => {
	it.each([
		["didn't come whole", { whole: false }],
		["names no scratch", { scratch: undefined }],
		[
			"laid its scratch",
			{
				scratch: {
					laid: true,
					files: 0,
					bytes: 0,
					stayed: [],
					stayedNeeded: 0,
				},
			},
		],
		[
			"found its archive no plain file, which waiting doesn't mend",
			{ scratch: unlaidFor("the archive is no plain file") },
		],
		["is dated ahead of this machine's clock", { at: iso(CAME + 3_600_000) }],
		["names no machine it came from", { from: "../kestrel" }],
	] as const)("awaits nothing where it %s", async (_what, record) => {
		const one = await cameOn(record as Partial<ArrivalRecord>);

		expect(awaitsArchive(one.workspaces, SESSION, CAME)).toBeUndefined();
	});

	it("awaits nothing where the done file beside it names another session, or no archive", async () => {
		const one = await cameOn();
		const file = doneFileOf(one.from, SESSION);
		const done = JSON.parse(readFileSync(file, "utf8"));

		writeFileSync(file, JSON.stringify({ ...done, session: "another" }));
		expect(awaitsArchive(one.workspaces, SESSION, CAME)).toBeUndefined();

		const { file: _named, ...unnamed } = done.scratch;
		writeFileSync(file, JSON.stringify({ ...done, scratch: unnamed }));
		expect(awaitsArchive(one.workspaces, SESSION, CAME)).toBeUndefined();
	});

	it("awaits nothing where a newer arrival of the session, under another hypha, lacks nothing", async () => {
		const one = await cameOn();
		recordArrival(join(one.workspaces, "QEST-20261216-NEWER1"), SESSION, {
			at: iso(CAME + 60_000),
			from: "osprey",
			whole: true,
			said: [],
		});

		expect(
			awaitsArchive(one.workspaces, SESSION, CAME + 120_000),
		).toBeUndefined();
	});
});

describe("what a session is told of an archive laid late", () => {
	it("says what was laid, and that its record says so now", async () => {
		const one = await cameOn();
		const awaited = awaitsArchive(one.workspaces, SESSION, CAME);
		one.lands();
		expect(awaited).toBeDefined();
		if (awaited === undefined) return;
		const late = layLanded(awaited, SESSION, { now: LANDED, room: false });
		expect(late).toBeDefined();
		if (late === undefined) return;

		expect(laidLateSaid(SESSION, awaited, late)).toBe(
			`The archive of this session's hypha's scratch landed on this machine after the session started here, and is laid now: 1 file, 4 bytes. What the session kept there and found missing since is in place. Its arrival's record says so now, "${arrivalRecordOf(one.scratch, SESSION)}".`,
		);
	});

	it("says what the session still lacks where the archive didn't hold up, and where the rest is", async () => {
		const one = await cameOn();
		const awaited = awaitsArchive(one.workspaces, SESSION, CAME);
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(2560));
		expect(awaited).toBeDefined();
		if (awaited === undefined) return;
		const late = layLanded(awaited, SESSION, { now: LANDED, room: false });
		expect(late).toBeDefined();
		if (late === undefined) return;

		const said = laidLateSaid(SESSION, awaited, late);

		expect(said).toMatch(
			/^The archive of this session's hypha's scratch landed on this machine after the session started here, and was read now\. This session's carry didn't lay its hypha's scratch whole on this machine, so files it kept there may be missing\./,
		);
		expect(said).toContain(
			"Nothing lays any of it later by itself, and kestrel holds what wasn't laid only while that machine stands.",
		);
	});
});
