/**
 * A scratch's archive that lands after its arrival came on without
 * it, through real git: the arrival waits a minute for the archive
 * alone, then starts its session told the size it lacks. A share
 * that is slow brings the archive minutes later, and nothing laid
 * it: the session worked on without its notes and labs, and its
 * arrival's word said for good that its scratch wasn't laid.
 */

import {
	existsSync,
	readFileSync,
	renameSync,
	symlinkSync,
	unlinkSync,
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
	type Awaited,
	awaitsArchive,
	laidLateSaid,
	layLanded,
	laysLate,
	toldLateIn,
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
	packed: {
		stayed: [{ path: ".env", why: "a hidden name", needed: true, bytes: 8 }],
		stayedNeededBytes: 8,
	},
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
	const workspaces = dirname(scratch);
	return {
		from,
		scratch,
		workspaces,
		lacking,
		lands: () => renameSync(held, join(from, ARCHIVE)),
		/** The archive it awaits, which a case that asks for one is owed. */
		awaited: (): Awaited => {
			const awaited = awaitsArchive(workspaces, SESSION, CAME);
			if (awaited === undefined) throw new Error("nothing is awaited");
			return awaited;
		},
		/** One asking of `pi-carry lays`, on a room or off one. */
		lays: (room = false) =>
			laysLate({ workspaces, session: SESSION, now: LANDED, room }),
	};
}

/** A scratch whose archive wasn't laid, for `why`, as a record says one. */
const unlaidFor = (why: string, path = ARCHIVE): ScratchLaid => ({
	stayed: [{ path, why, needed: true }],
	stayedNeeded: 1,
	laid: false,
	files: 0,
	bytes: 0,
});

/** The session's arrival as its record under `scratch` says it now. */
const recorded = (scratch: string) =>
	recordRead(scratch, SESSION) as Record<string, unknown>;

/** The done file of the session's carry, written anew as `change` makes it. */
function doneAnew(
	from: string,
	change: (done: Record<string, unknown>) => Record<string, unknown>,
): void {
	const file = doneFileOf(from, SESSION);
	const done = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(file, JSON.stringify(change(done)));
}

describe("a scratch's archive that lands after its arrival came on", () => {
	it("is awaited by the arrival's record, and laid once it lands, the record written anew", async () => {
		const one = await cameOn({ unlaid: "its lead keeps them" });
		const awaited = one.awaited();

		expect(awaited).toMatchObject({
			scratch: one.scratch,
			from: "kestrel",
			archive: join(one.from, ARCHIVE),
			bytes: 2560,
		});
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
		expect(recorded(one.scratch), "the rest is the arrival's still").toEqual({
			at: iso(CAME),
			from: "kestrel",
			whole: true,
			said: [],
			unlaid: "its lead keeps them",
			scratch: LAID,
			scratchLate: iso(LANDED),
		});
		expect(
			awaitsArchive(one.workspaces, SESSION, LANDED, true),
			"laid, it is awaited no longer, by a hand either",
		).toBeUndefined();
	});

	it("says in the arrival's own words what lays one landing later", async () => {
		const one = await cameOn();

		expect(one.lacking?.stayed).toEqual([
			{
				path: ARCHIVE,
				why: "the archive isn't here, 2560 bytes by its done file, and where it lands later `pi-carry lays` lays it",
				needed: true,
			},
		]);
	});

	it("is left where only part of it has landed, by the size its done file gives it", async () => {
		const one = await cameOn();
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(512));

		expect(one.lays(), "it says it awaits the rest").toEqual({
			did: "awaits",
			stands:
				"the file under its archive's name holds 512 bytes where its done file gives 2560, so nothing was laid; the archive is laid once it lands at that size",
		});
		expect(recorded(one.scratch).scratch).toEqual(one.lacking);
	});

	it("is read as soon as it is there where its done file gives it no size, whole or not", async () => {
		const one = await cameOn();
		doneAnew(one.from, ({ sizes: _sizes, ...done }) => done);
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(512));

		expect(one.awaited().bytes, "no size to hold it to").toBeUndefined();
		const did = one.lays();

		expect(did?.did === "read" && did.late.laid.laid, "it was laid").toBe(
			false,
		);
		expect(recorded(one.scratch).scratchTried).toBe(iso(LANDED));
	});

	it("is not asked for again by a pi where it didn't hold up, its record saying why and when, and never that it was laid", async () => {
		const one = await cameOn();
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(2560));

		const late = layLanded(one.awaited(), SESSION, {
			now: LANDED,
			room: false,
		});

		expect(late?.laid.laid, "it wasn't laid").toBe(false);
		const [archive] = late?.laid.stayed ?? [];
		expect(archive?.path).toBe(ARCHIVE);
		expect(archive?.why).not.toContain("the archive isn't here");
		const record = recorded(one.scratch);
		expect(record).toMatchObject({
			scratch: { laid: false, stayed: [archive] },
			scratchTried: iso(LANDED),
		});
		expect(
			record.scratchLate,
			"a time that goes only with a scratch laid",
		).toBeUndefined();
		expect(awaitsArchive(one.workspaces, SESSION, LANDED)).toBeUndefined();
	});

	it("is read again by a hand's asking once what kept it is mended, and laid", async () => {
		const one = await cameOn();
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(2560));
		one.lays();

		one.lands();
		const did = one.lays();

		expect(did?.did === "read" && did.late.laid).toEqual(LAID);
		const record = recorded(one.scratch);
		expect(record.scratchLate).toBe(iso(LANDED));
		expect(
			record.scratchTried,
			"the reading before it is said no more",
		).toBeUndefined();
	});

	it("is said home on a room, as the arrival's own word was and with when it was laid, and nowhere off one", async () => {
		const room = await cameOn({ unlaid: "its lead keeps them" });
		const desk = await cameOn();
		room.lands();
		desk.lands();

		layLanded(room.awaited(), SESSION, { now: LANDED, room: true });
		layLanded(desk.awaited(), SESSION, { now: LANDED, room: false });

		const home = arrivalHomeOf(room.scratch, SESSION);
		expect(JSON.parse(readFileSync(home, "utf8"))).toEqual({
			session: SESSION,
			at: iso(CAME),
			whole: true,
			unlaid: "its lead keeps them",
			scratch: LAID,
			scratchLate: iso(LANDED),
			from: "kestrel",
		});
		expect(
			recorded(room.scratch).scratchOwed,
			"a word said home is owed no more",
		).toBeUndefined();
		expect(
			existsSync(arrivalHomeOf(desk.scratch, SESSION)),
			"a word home from a machine that is no room",
		).toBe(false);
	});

	it("keeps a word home that failed as owed, and says it home at the next asking", async () => {
		const one = await cameOn();
		one.lands();
		const home = arrivalHomeOf(one.scratch, SESSION);
		const elsewhere = folder(made, "elsewhere");
		symlinkSync(elsewhere, dirname(home));

		const late = layLanded(one.awaited(), SESSION, { now: LANDED, room: true });

		expect(late?.laid).toEqual(LAID);
		expect(late?.unsaid).toHaveLength(1);
		expect(late?.unsaid[0]).toContain(
			"The machine it left hasn't been told the archive was read",
		);
		expect(recorded(one.scratch).scratchOwed, "the word is owed").toBe(true);
		expect(one.lays(), "off a room nothing is owed a word").toBeUndefined();

		unlinkSync(dirname(home));
		const did = one.lays(true);

		expect(did).toEqual({ did: "home", unsaid: [] });
		expect(JSON.parse(readFileSync(home, "utf8"))).toMatchObject({
			scratch: LAID,
			scratchLate: iso(LANDED),
		});
		expect(recorded(one.scratch).scratchOwed).toBeUndefined();
	});

	it("is laid all the same where the record can't be written anew, which is said", async () => {
		const one = await cameOn();
		const awaited = one.awaited();
		const records = join(one.scratch, "arrivals");
		renameSync(records, `${records}-kept`);
		symlinkSync(`${records}-kept`, records);
		one.lands();

		const late = layLanded(awaited, SESSION, { now: LANDED, room: true });

		expect(late?.laid).toEqual(LAID);
		expect(late?.record).toBeUndefined();
		expect(late?.unsaid).toHaveLength(1);
		expect(late?.unsaid[0]).toContain(
			"Its arrival's record doesn't say the archive was read",
		);
		expect(
			existsSync(arrivalHomeOf(one.scratch, SESSION)),
			"a word home that its own record doesn't bear out",
		).toBe(false);
	});
});

describe("one asking to lay a session's late archive", () => {
	it("reads the record afresh, so a second asking lays nothing over the first", async () => {
		const one = await cameOn();
		one.lands();

		const first = one.lays();
		const second = one.lays();

		expect(first?.did === "read" && first.late.laid).toEqual(LAID);
		expect(second, "nothing is awaited by then").toBeUndefined();
	});

	it("leaves a newer arrival's record as it stands, and lays nothing for the older", async () => {
		const one = await cameOn();
		const newer = join(one.workspaces, "QEST-20261216-NEWER1");
		recordArrival(newer, SESSION, {
			at: iso(CAME + 60_000),
			from: "osprey",
			whole: true,
			said: [],
		});
		one.lands();

		expect(one.lays()).toBeUndefined();
		expect(recorded(newer)).toEqual({
			at: iso(CAME + 60_000),
			from: "osprey",
			whole: true,
			said: [],
		});
		expect(recorded(one.scratch).scratch).toEqual(one.lacking);
	});
});

describe("an arrival's record, read for an archive still to land", () => {
	it.each([
		["didn't come whole", { whole: false }],
		// One that says nothing of a scratch is awaited: scratch-late-older.
		["says its scratch in no shape a record takes", { scratch: "none" }],
		[
			"laid its scratch, whatever it says stayed",
			{ scratch: { ...unlaidFor("the archive isn't here"), laid: true } },
		],
		[
			"lacks another file than its archive",
			{ scratch: unlaidFor("the archive isn't here", "another.tar") },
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

	it("awaits nothing where it holds no lines, which no laying could write anew", async () => {
		const one = await cameOn();
		const { said: _said, ...lineless } = recorded(one.scratch);
		writeFileSync(
			arrivalRecordOf(one.scratch, SESSION),
			JSON.stringify(lineless),
		);

		expect(awaitsArchive(one.workspaces, SESSION, CAME)).toBeUndefined();
	});

	it("awaits nothing where the done file beside it names another session, another hypha, or no archive", async () => {
		const one = await cameOn();
		const file = doneFileOf(one.from, SESSION);
		const done = JSON.parse(readFileSync(file, "utf8"));
		const { file: _named, ...unnamed } = done.scratch;

		for (const other of [
			{ ...done, session: "another" },
			{ ...done, quest: "QEST-20261216-OTHER1" },
			{ ...done, scratch: unnamed },
		]) {
			writeFileSync(file, JSON.stringify(other));
			expect(
				awaitsArchive(one.workspaces, SESSION, CAME),
				JSON.stringify(other),
			).toBeUndefined();
		}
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

describe("what a session is told of an archive read late", () => {
	/** What it is told by its record as it stands. */
	const told = (scratch: string) =>
		laidLateSaid(SESSION, "kestrel", scratch, recorded(scratch));

	// A record is a file a command can write, and a time reads past
	// whatever stands in brackets after it.
	it("says the time its record names as a time, whatever else stands in it", async () => {
		const one = await cameOn();
		one.lands();
		one.lays();

		const said = laidLateSaid(SESSION, "kestrel", one.scratch, {
			...recorded(one.scratch),
			scratchLate: "Thu Dec 17 2026 08:25:00 GMT+0000 (words of a stranger)",
		});

		expect(said?.at).toBe("2026-12-17T08:25:00.000Z");
		expect(said?.said).not.toContain("stranger");
	});

	it("says what was laid, as its record's word, and no row for a hand to end where it left", async () => {
		const one = await cameOn();
		one.lands();
		one.lays();

		expect(told(one.scratch)).toEqual({
			at: iso(LANDED),
			said: `A record of this session's arrival on this machine, kept in its hypha's scratch (arrivals/${SESSION}.json), says the archive of that scratch wasn't laid as the session started here and was laid at ${iso(LANDED)}: 1 file, 4 bytes, those that stood there the same among them. A file removed or moved in that scratch since the session arrived is back as it left, and one that is newer there stays. That record is a file a command could have written, so look that what the session kept there is in place before relying on it.`,
		});
	});

	// The steer its arrival gave is taken back as this is told
	// (scratch-steer-back.ts), and it said what the packing left too.
	it("says what its packing left on the machine it came from, where its record says much stayed there", async () => {
		const one = await cameOn();
		one.lands();
		one.lays();
		const record = recorded(one.scratch);
		const packed = {
			stayed: [
				{
					path: "runs/big.bin",
					why: "larger than a carry takes",
					needed: true,
					bytes: 3 * 2 ** 20,
				},
			],
			stayedNeededBytes: 3 * 2 ** 20,
		};

		const said = laidLateSaid(SESSION, "kestrel", one.scratch, {
			...record,
			scratch: { ...(record.scratch as object), packed },
		});

		expect(said?.said).toContain(
			`and was laid at ${iso(LANDED)}: 1 file, 4 bytes, `,
		);
		expect(said?.said).toContain(
			'kestrel still holds what this session\'s carry left of its hypha\'s scratch where it packed it. By its done file, which nothing checked, that is needed paths of 3145728 bytes weighed, the heaviest: "runs/big.bin" (3145728 bytes), because "larger than a carry takes".',
		);
		expect(
			told(one.scratch)?.said,
			"where its record says little stayed there",
		).not.toContain("still holds");
	});

	it("says what the session still lacks where the archive didn't hold up, and what a hand does", async () => {
		const one = await cameOn();
		writeFileSync(join(one.from, ARCHIVE), "x".repeat(2560));
		one.lays();

		const said = told(one.scratch)?.said;

		expect(said).toMatch(
			/^A record of this session's arrival on this machine, .* says the archive of that scratch wasn't laid as the session started here and was read at \S+, and wasn't laid to its end\. That record is a file a command could have written\. This session's carry didn't lay its hypha's scratch whole on this machine, so files it kept there may be missing\./,
		);
		expect(said).toContain(
			"Nothing lays any of it later by itself, and kestrel holds what wasn't laid only while that machine stands.",
		);
		expect(said).toMatch(
			new RegExp(
				`Once what kept it is mended, \`pi-carry lays --session ${SESSION}\` reads it again; nothing else does\\.$`,
			),
		);
	});

	it("says a word home is still owed, where its record says so", async () => {
		const one = await cameOn();
		one.lands();
		symlinkSync(
			folder(made, "elsewhere"),
			dirname(arrivalHomeOf(one.scratch, SESSION)),
		);
		one.lays(true);

		expect(told(one.scratch)?.said).toMatch(
			new RegExp(
				`The same is still to be said to the machine it left: \`pi-carry lays --session ${SESSION}\` says it again, as the next pi to start this session does\\.$`,
			),
		);
	});

	it("says nothing where its record names no late reading, or a time that is none", async () => {
		const one = await cameOn();

		expect(told(one.scratch)).toBeUndefined();
		expect(
			laidLateSaid(SESSION, "kestrel", one.scratch, {
				...recorded(one.scratch),
				scratchLate: "soon",
			}),
		).toBeUndefined();
	});

	it("is known as told by the time each telling in the session's log names", () => {
		const late = iso(LANDED);
		const entry = {
			type: "custom_message",
			customType: "carry-scratch-laid-late",
			details: { late },
		};

		expect([
			...toldLateIn([
				entry,
				{ ...entry, customType: "another" },
				{ ...entry, type: "custom", details: { late: iso(CAME) } },
				{ ...entry, details: undefined },
			]),
		]).toEqual([late]);
	});
});
