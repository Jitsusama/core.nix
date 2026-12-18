/**
 * A quest's scratch going with a carried session, through real git:
 * the carry packs it beside its done file and says so there, and the
 * arrival lays it for the session it was asked for. It waits for the
 * archive as for any file its done file names only while the
 * session's file or a tree's is still to come, and a minute once
 * they are whole, however slowly they came: a share that holds an
 * archive back says so nowhere, an arrival once waited hours on one
 * that never came, its session whole beside it all the while, and
 * one that lands later is laid then (scratch-late.test.ts).
 */

import {
	existsSync,
	readFileSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import type { ScratchLaid } from "../../../../lib/internal/carry/scratch-laid.ts";
import {
	arrivals,
	fakeClock,
	QUEST,
	SESSION,
	scratchOf,
} from "./support/arriving.ts";
import { folder, removeAll } from "./support/machines.ts";
import { heldIn, wrote } from "./support/scratch-archive.ts";

const ARCHIVE = `${SESSION}.scratch.tar`;
const MIB = 1024 * 1024;

const made: string[] = [];
afterEach(() => removeAll(made));

const { carried, arriveAt } = arrivals(made);

/** The scratch a session leaves: a lab's output, and a hidden file. */
function left(): string {
	const scratch = join(folder(made, "left"), QUEST);
	wrote(scratch, "labs/out.txt", "ran\n");
	wrote(scratch, ".env", "TOKEN=1\n");
	return scratch;
}

/** What a done file says stayed where {@link left}'s scratch was packed. */
const HIDDEN = {
	stayed: [{ path: ".env", why: "a hidden name", needed: true }],
};

/** What an arrival is told of {@link left}'s scratch, laid whole. */
const LAID = {
	laid: true,
	files: 1,
	bytes: 4,
	stayed: [],
	stayedNeeded: 1,
	packed: HIDDEN,
};

/** What an arrival is told of {@link left}'s scratch, its archive never come. */
const NEVER_CAME = {
	laid: false,
	files: 0,
	bytes: 0,
	stayed: [
		{
			path: ARCHIVE,
			why: "the archive isn't here, 2560 bytes by its done file, and where it lands later `pi-carry lays` lays it",
			needed: true,
		},
	],
	stayedNeeded: 2,
	packed: HIDDEN,
};

/** What a done file says of a scratch that held nothing to pack. */
const NOTHING_HELD = { files: 0, bytes: 0, stayed: [], stayedNeeded: 0 };

/** What the done file in `from` says, as it was written. */
const doneIn = (from: string) =>
	JSON.parse(readFileSync(doneFileOf(from, SESSION), "utf8"));

/** Arrives from `from`, keeping what it was told of the scratch. */
async function arriving(from: string, clock = fakeClock()) {
	const told: ScratchLaid[] = [];
	const { whole, said } = await arriveAt(
		folder(made, "arriving"),
		from,
		clock,
		[],
		{ scratchLaid: (laid) => told.push(laid) },
	);
	return { whole, told, said };
}

describe("a quest's scratch, going with a carried session", () => {
	it("is packed beside the done file, which says what went and what stayed", async () => {
		const { from } = await carried(undefined, { scratch: left() });

		expect(doneIn(from).scratch).toEqual({
			file: ARCHIVE,
			files: 1,
			bytes: 4,
			stayed: [{ path: ".env", why: "a hidden name", needed: true }],
			stayedNeeded: 1,
		});
		expect(heldIn(join(from, ARCHIVE))).toEqual({
			labs: "/",
			"labs/out.txt": "ran\n",
		});
		expect(doneIn(from).sizes[ARCHIVE], "its own bytes are said").toBe(2560);
	});

	// A carry that may pack parts (scratch-parts-packed.ts) packs the
	// one archive first, and a scratch it takes whole goes in it alone.
	it("goes in the one archive still where its carry may pack parts and none is past it", async () => {
		const scratch = left();

		const { from } = await carried(undefined, { scratch, parts: "kestrel" });

		expect(doneIn(from).scratch).toEqual({
			file: ARCHIVE,
			files: 1,
			bytes: 4,
			stayed: [{ path: ".env", why: "a hidden name", needed: true }],
			stayedNeeded: 1,
		});
		expect(existsSync(join(from, ARCHIVE)), "the archive").toBe(true);
		expect(existsSync(join(scratch, "bulk")), "a folder for parts").toBe(false);
	});

	it("is said nowhere, and no archive written, where the carry names none", async () => {
		const { from } = await carried();

		expect(doneIn(from)).not.toHaveProperty("scratch");
		expect(existsSync(join(from, ARCHIVE)), "an archive").toBe(false);
	});

	it("is said to have held nothing, and no archive written, where the carry names one that is empty, isn't there or holds only its handover", async () => {
		const empty = folder(made, "left");
		const own = folder(made, "left");
		wrote(own, "handover/skiff/one.done.json");
		const carries = [
			await carried(undefined, { scratch: empty }),
			await carried(undefined, { scratch: join(empty, "none") }),
			await carried(undefined, { scratch: own }),
		];

		for (const { from } of carries) {
			expect(doneIn(from).scratch).toEqual(NOTHING_HELD);
			expect(existsSync(join(from, ARCHIVE)), "an archive").toBe(false);
		}
	});

	it("is told that nothing stayed where its done file says its scratch held nothing", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const done = doneIn(from);
		const says = (scratch: Record<string, unknown>) =>
			writeFileSync(
				doneFileOf(from, SESSION),
				JSON.stringify({ ...done, scratch }),
			);

		says(NOTHING_HELD);
		const { whole, told } = await arriving(from);
		says({ ...NOTHING_HELD, files: 3 });
		const outOfShape = await arriving(from);
		says({ ...NOTHING_HELD, file: "other.tar" });
		const misnamed = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([
			{ laid: true, ...NOTHING_HELD, packed: { stayed: [] } },
		]);
		expect(outOfShape.told).toEqual([]);
		expect(misnamed.told).toEqual([]);
	});

	it("is told nothing of where its done file says no file went yet not that none stayed", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const done = doneIn(from);
		const told: ScratchLaid[][] = [];

		for (const scratch of [
			{ files: 0, bytes: 0 },
			{ files: 0, bytes: 0, stayedNeeded: 0 },
			{ ...NOTHING_HELD, stayed: [{ path: ".env", why: "a hidden name" }] },
			{ ...NOTHING_HELD, stayedNeeded: 2 },
		]) {
			writeFileSync(
				doneFileOf(from, SESSION),
				JSON.stringify({ ...done, scratch }),
			);
			told.push((await arriving(from)).told);
		}

		expect(told).toEqual([[], [], [], []]);
	});

	it("is laid where its session arrives, and the arrival is told what was", async () => {
		const { from } = await carried(undefined, { scratch: left() });

		const { whole, told } = await arriving(from);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([LAID]);
		expect(readFileSync(join(scratchOf(from), "labs", "out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(existsSync(join(scratchOf(from), ".env")), "laid").toBe(false);
	});

	it("is laid where its archive comes inside a minute of the files its done file names", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const away = join(from, "..", ARCHIVE);
		renameSync(join(from, ARCHIVE), away);
		const clock = fakeClock((now) => {
			if (now === 30_000) renameSync(away, join(from, ARCHIVE));
		});

		const { whole, told } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(told).toEqual([LAID]);
	});

	it("is waited for a minute where all else is here, then told as not laid with its size, the arrival still whole", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		rmSync(join(from, ARCHIVE));
		const clock = fakeClock();

		const { whole, told, said } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(clock.now(), "it waited a minute for the archive alone").toBe(
			60_000,
		);
		expect(said[0]).toMatchObject({
			kind: "waiting",
			lacking: [join(from, ARCHIVE)],
			owed: 2560,
		});
		expect(
			said.filter((line) => line.kind === "failed"),
			"no failure is said of an arrival that came whole",
		).toEqual([]);
		expect(told).toEqual([NEVER_CAME]);
	});

	// On 17 December 2026 a 449 MB archive held a session's start some
	// 13 minutes past its log, by the pace that log had come at off a
	// paced machine. One that lands later is laid as a run of the
	// session begins or goes on, so the wait bought a later start alone.
	it("is given its minute from when its session's file came, however slowly a share brought that, and told as not laid with its size", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const done = doneIn(from);
		const log: string = done.sessionFile;
		const sizes = { ...done.sizes, [log]: 20 * MIB, [ARCHIVE]: 100 * MIB };
		writeFileSync(
			doneFileOf(from, SESSION),
			JSON.stringify({ ...done, sizes }),
		);
		const away = (name: string) => join(from, "..", name);
		for (const name of [log, ARCHIVE]) renameSync(join(from, name), away(name));
		const clock = fakeClock((now) => {
			if (now === 4 * 60_000) renameSync(away(log), join(from, log));
		});

		const { whole, told } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(clock.now(), "a minute after its log came").toBe(5 * 60_000);
		expect(told).toMatchObject([
			{
				laid: false,
				stayed: [
					{
						path: ARCHIVE,
						why: "the archive isn't here, 100.0 MiB by its done file, and where it lands later `pi-carry lays` lays it",
					},
				],
			},
		]);
	});

	// An arrival begun before its done file came is given the same: the
	// minute runs from the last other file, whenever the done file read.
	it("is given its minute from when its session's file came where its done file came after the arrival began", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const done = doneIn(from);
		const log: string = done.sessionFile;
		const sizes = { ...done.sizes, [log]: 20 * MIB, [ARCHIVE]: 100 * MIB };
		const file = doneFileOf(from, SESSION);
		const away = (name: string) => join(from, "..", name);
		rmSync(file);
		rmSync(join(from, ARCHIVE));
		renameSync(join(from, log), away(log));
		const clock = fakeClock((now) => {
			if (now === 60_000)
				writeFileSync(file, JSON.stringify({ ...done, sizes }));
			if (now === 5 * 60_000) renameSync(away(log), join(from, log));
		});

		const { whole, told } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(clock.now(), "a minute after its log came").toBe(6 * 60_000);
		expect(told).toMatchObject([{ laid: false }]);
	});

	// A second carry takes the done file aside before it writes its own,
	// and its archive is on its way only from then.
	it("is given its minute anew by a done file that stopped reading and reads again", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		rmSync(join(from, ARCHIVE));
		const file = doneFileOf(from, SESSION);
		const aside = join(from, "..", "aside.done.json");
		const clock = fakeClock((now) => {
			if (now === 50_000) renameSync(file, aside);
			if (now === 70_000) renameSync(aside, file);
		});

		const { whole, told } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(
			clock.now(),
			"no look came on by a done file that didn't read, nor at once when it did",
		).toBe(130_000);
		expect(told).toEqual([NEVER_CAME]);
	});

	it("is waited for as any file while its session's file is still to come, and a minute from when that came", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const log: string = doneIn(from).sessionFile;
		const away = join(from, "..", log);
		renameSync(join(from, log), away);
		rmSync(join(from, ARCHIVE));
		const clock = fakeClock((now) => {
			if (now === 7 * 60_000) renameSync(away, join(from, log));
		});

		const { whole, told, said } = await arriving(from, clock);

		expect(whole, "the arrival ended whole").toBe(true);
		expect(
			said.flatMap((line) =>
				line.kind === "waiting" && line.waited === 6 * 60 ? [line.lacking] : [],
			),
			"six minutes on it still waits for both",
		).toEqual([[join(from, log), join(from, ARCHIVE)]]);
		expect(clock.now(), "a minute after its session's file came").toBe(
			8 * 60_000,
		);
		expect(told).toEqual([NEVER_CAME]);
	});

	it("is told as not laid, of a size nothing says, where its done file sizes none", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const { sizes: _, ...unsized } = doneIn(from);
		writeFileSync(doneFileOf(from, SESSION), JSON.stringify(unsized));
		rmSync(join(from, ARCHIVE));
		const clock = fakeClock();

		const { told } = await arriving(from, clock);

		expect(clock.now(), "it waited a minute for the archive alone").toBe(
			60_000,
		);
		expect(told).toMatchObject([
			{
				laid: false,
				stayed: [
					{
						path: ARCHIVE,
						why: "the archive isn't here, of a size its done file doesn't say, and where it lands later `pi-carry lays` lays it",
					},
				],
			},
		]);
	});

	it("is told nothing of where its done file says nothing of a scratch, or names an archive under another name", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const done = doneIn(from);
		const { scratch, ...older } = done;

		writeFileSync(doneFileOf(from, SESSION), JSON.stringify(older));
		expect((await arriving(from)).told).toEqual([]);
		writeFileSync(
			doneFileOf(from, SESSION),
			JSON.stringify({ ...done, scratch: { ...scratch, file: "other.tar" } }),
		);
		expect((await arriving(from)).told).toEqual([]);
		expect(existsSync(join(scratchOf(from), "labs")), "laid").toBe(false);
	});
});

/** Writes `scratch` over what the done file in `from` says of its own. */
function saysOfScratch(from: string, scratch: Record<string, unknown>): void {
	const done = doneIn(from);
	writeFileSync(
		doneFileOf(from, SESSION),
		JSON.stringify({ ...done, scratch: { ...done.scratch, ...scratch } }),
	);
}

/** What `laid` says stayed where its scratch was packed. */
const packedIn = (laid: unknown) =>
	(laid as { packed?: { stayed: unknown[]; more?: number } } | undefined)
		?.packed;

describe("what stayed where a scratch was packed, in its arrival's word", () => {
	it("is said on as its done file names it, and its needed are counted with those that stayed here", async () => {
		const { from } = await carried(undefined, { scratch: left() });

		const { told } = await arriving(from);

		expect(told).toEqual([LAID]);
	});

	it("counts the archive that never came with what its packing left", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		rmSync(join(from, ARCHIVE));

		const { told } = await arriving(from);

		expect(told).toEqual([NEVER_CAME]);
	});

	// A harness from before this wrote a done file that says of none
	// whether it is needed: none is taken as lost for nothing.
	it("counts as needed each a done file names without saying, and those it only counts", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		saysOfScratch(from, {
			stayed: [{ path: "tmp/", why: "the quest's temporary folder" }],
			more: 3,
			stayedNeeded: undefined,
		});

		const { told } = await arriving(from);

		expect(told[0]).toMatchObject({
			stayedNeeded: 4,
			packed: {
				stayed: [
					{ path: "tmp/", why: "the quest's temporary folder", needed: true },
				],
				more: 3,
			},
		});
	});

	it("counts no fewer needed than a done file names as needed, whatever count it says", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		saysOfScratch(from, { stayedNeeded: 0 });

		const { told } = await arriving(from);

		expect(told[0]).toMatchObject({ stayedNeeded: 1 });
	});

	it("counts needed each a done file names as needed or out of shape, past the sixty-four and beside a count of its own", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		saysOfScratch(from, {
			stayed: [
				"no record",
				{ path: "a why that is no text", why: 5 },
				...Array.from({ length: 70 }, (_, at) => ({
					path: `m-${String(at).padStart(2, "0")}`,
					why: "a link",
					needed: true,
				})),
			],
			stayedNeeded: 1,
		});

		const { told } = await arriving(from);

		expect(told[0]).toMatchObject({ stayedNeeded: 72 });
	});

	it("says on a name its packing wrote as codes as it is written there", async () => {
		const scratch = left();
		wrote(scratch, ".a\nb\\c", "odd\n");
		const { from } = await carried(undefined, { scratch });
		const packed = doneIn(from).scratch.stayed;

		const { told } = await arriving(from);

		expect(packed).toContainEqual({
			path: ".a\\x0ab\\\\c",
			why: "a hidden name",
			needed: true,
		});
		expect(packedIn(told[0])?.stayed).toEqual(packed);
	});

	// A done file lies where a fenced command can write one.
	it("takes a done file's word only as far as it is in shape: sixty-four names, each cut and on one line, the rest counted needed", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		const odd = [
			"no record",
			{ path: 5, why: "a path that is no text" },
			{
				path: `odd\n${"p".repeat(2000)}`,
				why: `why\nforged ${"y".repeat(300)}`,
			},
			{ path: "built/", why: "build output", needed: false },
		];
		const many = Array.from({ length: 70 }, (_, at) => ({
			path: `m-${String(at).padStart(2, "0")}`,
			why: "a link",
			needed: true,
		}));
		saysOfScratch(from, {
			stayed: [...odd, ...many],
			more: "many",
			stayedNeeded: -4,
		});

		const { told } = await arriving(from);
		const packed = packedIn(told[0]);

		expect(packed?.stayed).toHaveLength(64);
		expect(packed?.stayed.slice(0, 3)).toEqual([
			{
				path: `odd\\x0a${"p".repeat(1599)}...`,
				why: `why forged ${"y".repeat(109)}...`,
				needed: true,
			},
			{ path: "built/", why: "build output", needed: false },
			{ path: "m-00", why: "a link", needed: true },
		]);
		// Two out of shape and eight past the sixty-four are counted, and
		// all but the one named as not needed are needed.
		expect(packed).toHaveProperty("more", 10);
		expect(told[0]).toMatchObject({ stayedNeeded: 73 });
	});

	it("holds the names it says on to 24 KiB as they are written", async () => {
		const { from } = await carried(undefined, { scratch: left() });
		saysOfScratch(from, {
			stayed: Array.from({ length: 64 }, (_, at) => ({
				path: `${"\u0001".repeat(198)}${String(at).padStart(2, "0")}`,
				why: "a hidden name",
				needed: true,
			})),
			stayedNeeded: 64,
		});

		const { told } = await arriving(from);
		const packed = packedIn(told[0]);

		expect(
			Buffer.byteLength(JSON.stringify(packed?.stayed ?? null)),
			"the bytes its names take",
		).toBeLessThanOrEqual(24 * 1024);
		expect(packed?.stayed.length ?? 0, "names said on").toBeGreaterThan(8);
		expect(
			(packed?.stayed.length ?? 0) + (packed?.more ?? 0),
			"named and counted",
		).toBe(64);
		expect(told[0]).toMatchObject({ stayedNeeded: 64 });
	});
});
