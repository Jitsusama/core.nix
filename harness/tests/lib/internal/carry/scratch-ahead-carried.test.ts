/**
 * A scratch sent ahead of its carry, from the machine its session
 * runs on to the one it would land on
 * (lib/internal/carry/scratch-ahead-packed.ts, scratch-ahead-laid.ts
 * and scratch-ahead-placed.ts): each pass sends what changed since
 * the last that landed, the landing lays it in a folder of the
 * harness's own, and the carry brings only the last of them, which
 * the arrival counts and places.
 */

import {
	cpSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	rmSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	aheadFileOf,
	aheadNamedIn,
} from "../../../../lib/internal/carry/scratch-ahead.ts";
import {
	HELD_BY_ANOTHER,
	heldAlone,
} from "../../../../lib/internal/carry/scratch-ahead-held.ts";
import {
	folderHeld,
	layPass,
	standsIn,
	takenOut,
} from "../../../../lib/internal/carry/scratch-ahead-laid.ts";
import {
	lastPass,
	packedAfter,
	passAhead,
	passLanded,
} from "../../../../lib/internal/carry/scratch-ahead-packed.ts";
import {
	aheadPlaced,
	lastNamedIn,
	layCarried,
	placeAhead,
} from "../../../../lib/internal/carry/scratch-ahead-placed.ts";
import { wholeOf } from "../../../../lib/internal/carry/scratch-counted.ts";
import { recordOf } from "../../../../lib/internal/carry/scratch-parts-record.ts";
import { folder, removeAll } from "./support/machines.ts";
import {
	heldIn,
	linked,
	placesIn,
	writtenAt,
	wrote,
} from "./support/scratch-archive.ts";

const SESSION = "01a19111-ahead";
const QUEST = "QEST-20261218-AHEAD";

/** The machine the session runs on, and the one it would land on. */
const LEFT = "skiff";
const LANDS = "osprey";

/** What a part is closed at here, so a few thousand bytes make two. */
const PART = { bytes: 8192, entries: 16 };

/** A disk with room for any case's parts. */
const ROOMY = async () => ({ used: 1_000_000, free: 99_000_000 });

/** Every scratch here is worth a pass, whatever it holds. */
const how = { limits: { part: PART, disk: ROOMY }, worth: () => true };

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch on the machine left, and the same hypha's on the landing. */
function ends() {
	const left = placesIn(folder(made, "left"), QUEST);
	const landing = join(folder(made, "landing"), QUEST);
	mkdirSync(landing);
	const passing = {
		scratch: left.scratch,
		quest: QUEST,
		session: SESSION,
		machine: LEFT,
		to: LANDS,
	};
	const lands = { scratch: landing, from: LEFT, session: SESSION };
	return { ...left, landing, passing, lands };
}

type Ends = ReturnType<typeof ends>;

/** A scratch of two files past a part's bytes together, and a note. */
function filled(): Ends {
	const at = ends();
	wrote(at.scratch, "labs/a.bin", "a".repeat(5000));
	wrote(at.scratch, "labs/b.bin", "b".repeat(5000));
	wrote(at.scratch, "notes.md", "read\n");
	return at;
}

/** The folder the passes are laid in at the landing. */
const laidIn = (at: Ends) => join(at.landing, "bulk", LEFT, `${SESSION}.ahead`);

/** The parts' folder of the machine left, under `scratch`. */
const partsIn = (scratch: string) => join(scratch, "bulk", LEFT);

/** Each file under `at` by its path, with what it holds. */
function heldUnder(at: string, path = ""): Record<string, string> {
	const held: Record<string, string> = {};
	for (const entry of readdirSync(join(at, path), { withFileTypes: true })) {
		const said = path === "" ? entry.name : `${path}/${entry.name}`;
		if (entry.isDirectory()) Object.assign(held, heldUnder(at, said));
		else held[said] = readFileSync(join(at, said), "utf8");
	}
	return held;
}

/** What a scratch holds of its session's own, the harness's names apart. */
function ownIn(scratch: string): Record<string, string> {
	const own = Object.entries(heldUnder(scratch)).filter(
		([path]) => !/^(bulk|handover|arrivals)\//.test(path),
	);
	return Object.fromEntries(own);
}

/**
 * Brings the pass the machine left last wrote to the landing, as a
 * node's road does, and lays it there; what the laying answers.
 */
function brought(at: Ends) {
	const file = join(at.scratch, "handover", LEFT, aheadFileOf(SESSION));
	const said = aheadNamedIn(JSON.parse(readFileSync(file, "utf8")), SESSION);
	if (typeof said === "string") throw new Error(said);
	cpSync(partsIn(at.scratch), partsIn(at.landing), { recursive: true });
	return layPass({ ...at.lands, said, now: Date.now() });
}

/** Asks a pass, brings it, and tells the machine left that it landed. */
async function passed(at: Ends) {
	const wrote = await passAhead(at.passing, how);
	if (!("pass" in wrote)) throw new Error(JSON.stringify(wrote));
	const laid = brought(at);
	if ("pass" in laid && laid.whole) passLanded(at.passing, laid.pass);
	return { wrote, laid };
}

/**
 * Carries the scratch as its session leaves, after the pass
 * numbered `stands`, and arrives with it: what the carry packed and
 * what the arrival says.
 */
async function carried(at: Ends, stands: number) {
	const packed = await lastPass(at.passing, at.into, stands, how.limits);
	if (packed === undefined) return { packed, laid: undefined };
	return { packed, laid: placeAhead(placingOf(at, packed)) };
}

/** When the carry of every case here left, as its done file says it. */
const LEFT_AT = "2026-12-18T06:00:00.000Z";

/** What the last pass `packed` says, as the done file of its carry. */
function doneOf(packed: Awaited<ReturnType<typeof lastPass>>) {
	const scratch = packed?.said;
	return { session: SESSION, quest: QUEST, cwd: "", trees: [], scratch };
}

/** What an arrival places `packed` by: its done file's word, and its archive. */
function placingOf(at: Ends, packed: Awaited<ReturnType<typeof lastPass>>) {
	const said = lastNamedIn(doneOf(packed));
	if (said === undefined || typeof said === "string") throw new Error(said);
	const [name] = packed?.placed ?? [];
	const archive = name === undefined ? undefined : join(at.into, name);
	return { ...at.lands, said, archive, now: Date.now(), carry: LEFT_AT };
}

describe("a first pass", () => {
	it("sends the scratch whole, in parts its ahead file names", async () => {
		const at = filled();

		const wrote = await passAhead(at.passing, how);

		expect(wrote).toMatchObject({ pass: 1, after: 0, files: 3, gone: 0 });
		expect(readdirSync(partsIn(at.scratch)).sort()).toEqual([
			`${SESSION}.ahead.1.1.tar`,
			`${SESSION}.ahead.1.2.tar`,
		]);
		const file = join(at.scratch, "handover", LEFT, aheadFileOf(SESSION));
		const said = JSON.parse(readFileSync(file, "utf8"));
		expect(said.ahead).toEqual({ pass: 1, after: 0, to: LANDS, gone: [] });
		expect(said.scratch.parts).toEqual("parts" in wrote ? wrote.parts : []);
	});

	it("is none for a scratch that goes with its carry in under two seconds", async () => {
		const at = filled();

		const wrote = await passAhead(at.passing, { limits: how.limits });

		expect(wrote).toEqual({
			not: "it packs and lays within two seconds of a move",
		});
		expect(existsSync(partsIn(at.scratch)), "parts").toBe(false);
	});

	it("is laid in a folder of the harness's own, and not in the scratch", async () => {
		const at = filled();

		const { laid } = await passed(at);

		expect(laid).toMatchObject({ pass: 1, whole: true, files: 3 });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
		expect(ownIn(at.landing)).toEqual({});
		expect(readdirSync(partsIn(at.landing))).toEqual([`${SESSION}.ahead`]);
		expect(standsIn(at.lands)).toEqual({ pass: 1, whole: true });
	});
});

describe("a pass after one that landed", () => {
	it("sends what was written since, and names what is gone", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		wrote(at.scratch, "labs/c.bin", "c".repeat(100));
		rmSync(join(at.scratch, "labs/a.bin"));

		const wrote2 = await passAhead(at.passing, how);

		expect(wrote2).toMatchObject({ pass: 2, after: 1, files: 2, gone: 1 });
		const [part] = readdirSync(partsIn(at.scratch));
		expect(part).toBe(`${SESSION}.ahead.2.1.tar`);
		const held = heldIn(join(partsIn(at.scratch), part ?? ""));
		expect(Object.keys(held).sort()).toEqual(["labs/c.bin", "notes.md"]);
	});

	it("leaves the folder at the landing holding what the scratch holds", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		wrote(at.scratch, "deep/er/new.md", "new\n");
		rmSync(join(at.scratch, "labs"), { recursive: true });

		const { laid } = await passed(at);

		expect(laid).toMatchObject({ pass: 2, whole: true });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
		expect(existsSync(join(laidIn(at), "labs")), "the folder gone").toBe(false);
	});

	it("lays a file whose time went back over the one that stands", async () => {
		const at = filled();
		await passed(at);
		const note = wrote(at.scratch, "notes.md", "an older one, put back\n");
		writtenAt(note, 1_000_000);

		await passed(at);

		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
	});

	it("lays a folder where a file stood, and a file where a folder did", async () => {
		const at = filled();
		await passed(at);
		rmSync(join(at.scratch, "labs"), { recursive: true });
		rmSync(join(at.scratch, "notes.md"));
		wrote(at.scratch, "labs", "a file now\n");
		wrote(at.scratch, "notes.md/inside.md", "a folder now\n");

		const { laid } = await passed(at);

		expect(laid).toMatchObject({ whole: true });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
	});

	it("writes none where nothing changed, and says which pass stands", async () => {
		const at = filled();
		await passed(at);

		expect(await passAhead(at.passing, how)).toEqual({ stands: 1 });
	});

	it("takes out the parts of the pass before it", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");

		await passAhead(at.passing, how);

		expect(readdirSync(partsIn(at.scratch))).toEqual([
			`${SESSION}.ahead.2.1.tar`,
		]);
	});
});

describe("a pass after one that never landed", () => {
	it("sends again what that one sent", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passAhead(at.passing, how);
		wrote(at.scratch, "labs/c.bin", "c".repeat(100));

		const { wrote: third, laid } = await passed(at);

		expect(third).toMatchObject({ pass: 3, after: 1, files: 2 });
		expect(laid).toMatchObject({ pass: 3, whole: true });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
	});

	it("sends the scratch whole again while the first hasn't landed", async () => {
		const at = filled();
		await passAhead(at.passing, how);

		const again = await passAhead(at.passing, how);

		expect(again).toMatchObject({ pass: 2, after: 0, files: 3 });
	});
});

describe("a pass the landing can't lay over what stands", () => {
	it("is refused where it follows a pass that doesn't stand there", async () => {
		const at = filled();
		await passAhead(at.passing, how);
		passLanded(at.passing, 1);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passAhead(at.passing, how);

		const laid = brought(at);

		expect(laid).toEqual({
			not: "it follows pass 1, and none stands here",
			wholeNext: true,
		});
		expect(existsSync(laidIn(at)), "its folder").toBe(false);
	});

	it("is sent whole when asked so, and laid", async () => {
		const at = filled();
		await passAhead(at.passing, how);
		passLanded(at.passing, 1);

		const whole = await passAhead(at.passing, { ...how, whole: true });
		const laid = brought(at);

		expect(whole).toMatchObject({ pass: 2, after: 0, files: 3 });
		expect(laid).toMatchObject({ pass: 2, whole: true });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
	});

	it("is not laid twice", async () => {
		const at = filled();
		await passed(at);

		expect(brought(at)).toMatchObject({ pass: 1, whole: true, files: 0 });
	});
});

describe("taking out what a pass names gone", () => {
	it("goes through no link to what lies elsewhere", () => {
		const at = ends();
		const elsewhere = folder(made, "elsewhere");
		wrote(elsewhere, "kept.md", "another's\n");
		const into = join(at.landing, "into");
		mkdirSync(into);
		linked(into, "labs", elsewhere);

		takenOut(into, ["labs/kept.md"]);

		expect(readFileSync(join(elsewhere, "kept.md"), "utf8")).toBe(
			"another's\n",
		);
	});

	it("says a folder that holds what no pass brought", () => {
		const at = ends();
		const into = join(at.landing, "into");
		wrote(into, "labs/unknown.md");

		const kept = takenOut(into, ["labs"]);

		expect(kept).toHaveLength(1);
		expect(kept[0]?.why).toMatch(/holds what no pass brought/);
	});
});

describe("a carry after the passes sent ahead", () => {
	it("brings only what changed since the pass that stands", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read at the last\n");
		rmSync(join(at.scratch, "labs/b.bin"));

		const { packed } = await carried(at, 1);

		expect(packed?.placed).toEqual([`${SESSION}.scratch.tar`]);
		expect(packed?.said).toMatchObject({ files: 1, bytes: 17, stayed: [] });
		expect(packed?.said.ahead).toMatchObject({
			after: 1,
			gone: ["labs/b.bin"],
			files: 2,
			bytes: 5017,
		});
		const archive = join(at.into, `${SESSION}.scratch.tar`);
		expect(Object.keys(heldIn(archive))).toEqual(["notes.md"]);
	});

	it("is placed as the scratch its session left, and counted", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read at the last\n");
		wrote(at.scratch, "new/one.md", "new\n");
		rmSync(join(at.scratch, "labs/b.bin"));

		const { laid } = await carried(at, 1);

		const own = ownIn(at.scratch);
		const sizes = Object.entries(own).map(
			([path, holds]) => [path, holds.length] as const,
		);
		expect(laid).toEqual({
			laid: true,
			files: 3,
			bytes: 5021,
			stayed: [],
			stayedNeeded: 0,
			counted: wholeOf(sizes),
		});
		expect(ownIn(at.landing)).toEqual(own);
		expect(existsSync(laidIn(at)), "its folder").toBe(false);
		expect(standsIn(at.lands)).toEqual({ pass: 0, whole: false });
	});

	it("brings no archive where nothing changed, and is placed all the same", async () => {
		const at = filled();
		await passed(at);

		const { packed, laid } = await carried(at, 1);

		expect(packed?.placed).toEqual([]);
		expect(laid).toMatchObject({ laid: true, files: 3, stayed: [] });
		expect(ownIn(at.landing)).toEqual(ownIn(at.scratch));
	});

	it("is placed beside what the scratch here already holds", async () => {
		const at = filled();
		await passed(at);
		wrote(at.landing, "labs/here.md", "another session's\n");
		wrote(at.landing, "other/x.md", "x\n");

		const { laid } = await carried(at, 1);

		expect(laid).toMatchObject({ laid: true, files: 3, stayed: [] });
		expect(ownIn(at.landing)).toEqual({
			...ownIn(at.scratch),
			"labs/here.md": "another session's\n",
			"other/x.md": "x\n",
		});
	});

	it("keeps a file that stands newer in the scratch here, and says so", async () => {
		const at = filled();
		writtenAt(join(at.scratch, "notes.md"), 1_000_000);
		await passed(at);
		wrote(at.landing, "notes.md", "written here since\n");

		const { laid } = await carried(at, 1);

		expect(laid).toMatchObject({
			laid: true,
			files: 2,
			stayed: [{ path: "notes.md", why: "newer here", needed: true }],
		});
		expect(ownIn(at.landing)["notes.md"]).toBe("written here since\n");
	});

	it("is not placed where the folder holds other than its done file counts", async () => {
		const at = filled();
		await passed(at);
		wrote(laidIn(at), "notes.md", "tampered with\n");

		const { laid } = await carried(at, 1);

		expect(laid).toMatchObject({ laid: false, files: 0, stayedNeeded: 1 });
		expect(laid?.stayed[0]?.why).toMatch(/holds 3 files and 10014 bytes here/);
		expect(ownIn(at.landing)).toEqual({});
		expect(existsSync(laidIn(at)), "its folder").toBe(true);
	});

	it("is not placed where another pass stands than the one it follows", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passAhead(at.passing, how);

		const { laid } = await carried(at, 2);

		expect(laid).toMatchObject({ laid: false, stayedNeeded: 1 });
		expect(laid?.stayed[0]?.why).toMatch(
			/follows pass 2 of those sent ahead, and pass 1 stands here/,
		);
		expect(ownIn(at.landing)).toEqual({});
	});

	it.each([
		["no pass was sent", async () => 1],
		[
			"the pass named is none it wrote",
			async (at: Ends) => (await passed(at)).wrote.pass + 1,
		],
		[
			"a later pass is known to have landed",
			async (at: Ends) => {
				await passed(at);
				wrote(at.scratch, "notes.md", "read twice\n");
				await passed(at);
				return 1;
			},
		],
	])("packs no last pass where %s, so it goes whole", async (_, before) => {
		const at = filled();
		const stands = await before(at);

		const { packed } = await carried(at, stands);

		expect(packed).toBeUndefined();
	});

	it("packs no last pass where what changed is past one archive", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "labs/large.bin", "l".repeat(9000));
		const one = { archiveBytes: 4096, fileBytes: 2048, entries: 64 };

		const packed = await lastPass(at.passing, at.into, 1, {
			...how.limits,
			one,
		});

		expect(packed).toBeUndefined();
	});

	it("packs its last pass on a disk past the line a pass's parts are held to", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read at the last\n");
		const disk = async () => ({ used: 99_000_000, free: 1_000_000 });

		const packed = await lastPass(at.passing, at.into, 1, {
			...how.limits,
			disk,
		});

		expect(packed?.said.ahead).toMatchObject({ after: 1 });
	});
});

/** A scratch whose first pass landed, changed since, and its last pass packed. */
async function leaving() {
	const at = filled();
	await passed(at);
	wrote(at.scratch, "notes.md", "read at the last\n");
	const packed = await lastPass(at.passing, at.into, 1, how.limits);
	return { at, packed, placing: placingOf(at, packed) };
}

describe("a carry that arrives again, or before its archive", () => {
	it("says what the first arrival placed where the same carry arrives again", async () => {
		const { placing } = await leaving();
		const first = placeAhead(placing);

		const again = placeAhead(placing);

		expect(first).toMatchObject({ laid: true, files: 3 });
		expect(again).toEqual(first);
	});

	it("says nothing placed for another carry, with no pass standing", async () => {
		const { placing } = await leaving();
		placeAhead(placing);

		const later = placeAhead({ ...placing, carry: "2026-12-18T07:00:00.000Z" });

		expect(later).toMatchObject({ laid: false, stayedNeeded: 1 });
		expect(later.stayed[0]?.why).toMatch(
			/follows pass 1 of those sent ahead, and none stands here/,
		);
	});

	it("leaves the folder as it stands until its archive has come", async () => {
		const { at, placing } = await leaving();
		const archive = placing.archive ?? "";
		renameSync(archive, `${archive}.late`);
		const absent = "the archive isn't here, 17 bytes by its done file";

		const early = placeAhead({ ...placing, absent });

		expect(early).toEqual({
			laid: false,
			files: 0,
			bytes: 0,
			stayed: [{ path: `${SESSION}.scratch.tar`, why: absent, needed: true }],
			stayedNeeded: 1,
		});
		expect(standsIn(at.lands)).toEqual({ pass: 1, whole: true });
		expect(ownIn(at.landing)).toEqual({});

		renameSync(`${archive}.late`, archive);
		expect(placeAhead(placing)).toMatchObject({ laid: true, files: 3 });
		expect(ownIn(at.landing)).toEqual(ownIn(at.scratch));
	});
});

describe("one process at a time", () => {
	it("lays no pass while another holds the folder", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passAhead(at.passing, how);
		const letGo = folderHeld(at.lands);

		const held = brought(at);

		expect(held).toEqual({ not: HELD_BY_ANOTHER });
		expect(standsIn(at.lands)).toEqual({ pass: 1, whole: true });
		letGo?.();
		expect(brought(at)).toMatchObject({ pass: 2, whole: true });
	});

	it("places nothing while another holds the folder", async () => {
		const { at, placing } = await leaving();
		const letGo = folderHeld(at.lands);

		const held = placeAhead(placing);

		expect(held).toMatchObject({ laid: false, stayedNeeded: 1 });
		expect(held.stayed[0]?.why).toContain(HELD_BY_ANOTHER);
		expect(ownIn(at.landing)).toEqual({});
		letGo?.();
		expect(placeAhead(placing)).toMatchObject({ laid: true, files: 3 });
	});

	it("packs no pass while another packs one, and its carry then goes whole", async () => {
		const at = filled();
		await passed(at);
		const letGo = heldAlone(
			recordOf(at.scratch, LANDS, SESSION, "carry-ahead"),
		);

		const pass = await passAhead(at.passing, how);
		const last = await lastPass(at.passing, at.into, 1, how.limits);

		expect(pass).toEqual({ not: HELD_BY_ANOTHER, failed: true });
		expect(last).toBeUndefined();
		letGo?.();
		expect(await passAhead(at.passing, how)).toEqual({ stands: 1 });
	});

	it("takes over a hold nothing let go for ten minutes", () => {
		const record = join(folder(made, "state"), "kept.json");
		const minutes = (count: number) => Date.now() + count * 60_000;

		expect(heldAlone(record)).toBeTypeOf("function");

		expect(heldAlone(record, minutes(9)), "held").toBeUndefined();
		const after = heldAlone(record, minutes(11));
		expect(after).toBeTypeOf("function");
		after?.();
		expect(heldAlone(record), "let go").toBeTypeOf("function");
	});
});

describe("a pass said landed that is earlier than one kept as landed", () => {
	it("has the next pass send the scratch whole", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passed(at);

		expect(passLanded(at.passing, 1), "pass 1 is kept as landed").toBe(true);
		wrote(at.scratch, "notes.md", "read thrice\n");
		const next = await passAhead(at.passing, how);

		expect(next).toMatchObject({ pass: 3, after: 0, files: 3 });
	});
});

describe("a carry's scratch as its done file says it went", () => {
	it("is packed after the pass its order names", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read at the last\n");
		const ahead = { from: LEFT, to: LANDS, pass: 1 };
		const carrying = { ...at.passing, session: { id: SESSION }, ahead };

		const packed = await packedAfter(carrying, at.into, [[], []], how.limits);

		expect(packed?.placed).toEqual([`${SESSION}.scratch.tar`]);
		expect(packed?.said).toMatchObject({ files: 1, ahead: { after: 1 } });
	});

	it.each([
		["its order names no pass", undefined],
		["its order names a pass this machine never sent", 4],
	])("is packed after none where %s", async (_, pass) => {
		const at = filled();
		await passed(at);
		const ahead =
			pass === undefined ? undefined : { from: LEFT, to: LANDS, pass };
		const carrying = { ...at.passing, session: { id: SESSION }, ahead };

		const packed = await packedAfter(carrying, at.into, [[], []], how.limits);

		expect(packed).toBeUndefined();
	});

	it("is placed by its arrival where its done file says it follows a pass", async () => {
		const { at, packed, placing } = await leaving();
		const handover = { ...doneOf(packed), at: LEFT_AT };
		const came = { scratch: at.landing, from: LEFT, now: Date.now() };

		const laid = aheadPlaced({ ...came, handover, archive: placing.archive });

		expect(laid).toMatchObject({ laid: true, files: 3, counted: { files: 3 } });
		expect(ownIn(at.landing)).toEqual(ownIn(at.scratch));
		expect(aheadPlaced({ ...came, handover }), "asked again").toEqual(laid);
	});

	it("is laid as it always was where its done file names no pass", async () => {
		const { at, packed, placing } = await leaving();
		const { ahead: _, ...scratch } = packed?.said ?? { ahead: undefined };
		const handover = { ...doneOf(packed), scratch };
		const came = { scratch: at.landing, from: LEFT, now: Date.now() };
		const archive = placing.archive ?? "";

		expect(aheadPlaced({ ...came, handover, archive })).toBeUndefined();
		const laid = layCarried({ ...came, handover, archive });

		expect(laid).toMatchObject({ laid: true, files: 1 });
		expect(ownIn(at.landing)).toEqual({ "notes.md": "read at the last\n" });
		expect(existsSync(laidIn(at)), "the passes' folder").toBe(true);
	});

	it.each([
		[
			"its done file numbers no pass it follows",
			{ after: 0 },
			"",
			/names no pass its scratch follows, so what was sent ahead wasn't placed/,
		],
		[
			"its done file says no sum of the scratch",
			{ sha256: "none" },
			"",
			/says no count or no sum of what its scratch holds/,
		],
		["its archive crossed gzipped", {}, ".gz", /names a gzipped archive/],
	])("is not placed where %s", async (_, wrong, ends, why) => {
		const { at, packed, placing } = await leaving();
		const ahead = { ...packed?.said.ahead, ...wrong };
		const handover = { ...doneOf(packed), scratch: { ...packed?.said, ahead } };
		const archive = `${placing.archive}${ends}`;
		const came = { scratch: at.landing, from: LEFT, now: Date.now() };

		const laid = aheadPlaced({ ...came, handover, archive });

		expect(laid).toMatchObject({ laid: false, files: 0, stayedNeeded: 1 });
		expect(laid?.stayed[0]?.why).toMatch(why);
		expect(ownIn(at.landing)).toEqual({});
		expect(standsIn(at.lands)).toEqual({ pass: 1, whole: true });
	});
});
