/**
 * A scratch sent ahead of its carry where something goes wrong on
 * the way (lib/internal/carry/scratch-ahead-packed.ts,
 * scratch-ahead-laid.ts, scratch-ahead-put.ts and
 * scratch-ahead-placed.ts): a file written while it is packed, a
 * clock that runs ahead, a numbering lost, a laying or a placing
 * stopped part-way, and what stands in the scratch where a file is
 * to be placed. Each either holds up or is said in a way asking
 * again mends, and none leaves the landing claiming a scratch it
 * doesn't hold.
 */

import {
	chmodSync,
	copyFileSync,
	existsSync,
	readdirSync,
	renameSync,
	rmSync,
	symlinkSync,
	truncateSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { aheadFileOf } from "../../../../lib/internal/carry/scratch-ahead.ts";
import { HELD_BY_ANOTHER } from "../../../../lib/internal/carry/scratch-ahead-held.ts";
import {
	folderHeld,
	keepStands,
	layPass,
	NOT_FLUSHED,
	standsIn,
	takenOut,
} from "../../../../lib/internal/carry/scratch-ahead-laid.ts";
import {
	packedLeaving,
	packsHeld,
	passAhead,
	passLanded,
} from "../../../../lib/internal/carry/scratch-ahead-packed.ts";
import {
	PLACING_CUT,
	placeAhead,
} from "../../../../lib/internal/carry/scratch-ahead-placed.ts";
import { recordOf } from "../../../../lib/internal/carry/scratch-parts-record.ts";
import { folder, removeAll } from "./support/machines.ts";
import { linked, writtenAt, wrote } from "./support/scratch-archive.ts";
import {
	brought,
	carried,
	crossed,
	ends as endsIn,
	filled as filledIn,
	heldUnder,
	how,
	LANDS,
	LEFT,
	laidIn,
	lastOf,
	leaving as leavingIn,
	ownIn,
	partsIn,
	passed,
	SESSION,
} from "./support/sent-ahead.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const ends = () => endsIn(made);
const filled = () => filledIn(made);
const leaving = () => leavingIn(made);

/** Whether this account's own files' modes hold it out, as root's don't. */
const modesHold = process.getuid?.() !== 0;

/** The name the carry's one archive of a scratch bears. */
const ARCHIVE = `${SESSION}.scratch.tar`;

/** A disk with room, which does `meanwhile` as a pass asks it of it. */
const roomyWhile = (meanwhile: () => void) => async () => {
	meanwhile();
	return { used: 1_000_000, free: 99_000_000 };
};

describe("a file written while a pass packs it", () => {
	it("is named gone once the scratch loses it, though no pass kept it as sent", async () => {
		const at = filled();
		await passed(at);
		const out = wrote(at.scratch, "out.tmp", "half\n");
		const disk = roomyWhile(() => writeFileSync(out, "written on\n"));

		await passAhead(at.passing, { ...how, limits: { ...how.limits, disk } });
		const second = brought(at);
		passLanded(at.passing, 2);
		rmSync(out);
		const { wrote: third, laid } = await passed(at);

		expect(second).toMatchObject({ pass: 2, whole: true });
		expect(third).toMatchObject({ pass: 3, after: 2, files: 0, gone: 1 });
		expect(laid).toMatchObject({ pass: 3, whole: true });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
	});

	it.skipIf(!modesHold)(
		"has the carry pack its scratch whole, where its last pass left one out",
		async () => {
			const at = filled();
			await passed(at);
			const note = wrote(at.scratch, "notes.md", "read at the last\n");
			chmodSync(note, 0);

			const last = await lastOf(at, 1);

			expect(last.packed).toBeUndefined();
			expect(last.why).toMatch(
				/^it left out 1 of what changed, notes\.md among them \(/,
			);
			expect(readdirSync(partsIn(at.scratch)), "its part").toEqual([]);
			expect(existsSync(join(at.into, ARCHIVE)), "its archive").toBe(false);
		},
	);
});

describe("a carry whose order names a pass it can't follow", () => {
	it("packs its scratch whole, and its done file says why", async () => {
		const at = filled();
		await passed(at);
		const ahead = { from: LEFT, to: LANDS, pass: 4 };
		const carrying = { ...at.passing, session: { id: SESSION }, ahead };

		const packed = await packedLeaving(carrying, at.into, [[], []], how.limits);

		expect(packed?.said).toMatchObject({
			file: ARCHIVE,
			files: 3,
			aheadNot:
				"pass 4, which its order says stands at osprey, is none this machine sent",
		});
		expect(packed?.said).not.toHaveProperty("ahead");
	});

	it("says no why where its order names none", async () => {
		const at = filled();
		const carrying = { ...at.passing, session: { id: SESSION } };

		const packed = await packedLeaving(carrying, at.into, [[], []], how.limits);

		expect(packed?.said).toMatchObject({ file: ARCHIVE, files: 3 });
		expect(packed?.said).not.toHaveProperty("aheadNot");
	});

	it("takes its part out where it can't be moved beside the carry's done file", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read at the last\n");
		rmSync(at.into, { recursive: true });

		const last = await lastOf(at, 1);

		expect(last.why).toMatch(/^it couldn't be packed \(/);
		expect(readdirSync(partsIn(at.scratch)), "its part").toEqual([]);
	});
});

describe("the parts a pass takes out before it writes its own", () => {
	it("are its session's earlier passes' alone", async () => {
		const at = filled();
		const carrys = wrote(at.scratch, `bulk/${LEFT}/${SESSION}.scratch.1.tar`);
		const others = wrote(
			at.scratch,
			`bulk/${LEFT}/${SESSION}.ahead.9.ahead.1.1.tar`,
		);

		await passAhead(at.passing, how);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passAhead(at.passing, how);

		expect(existsSync(carrys), "a carry's part of the session's").toBe(true);
		expect(existsSync(others), "a part of a session named after it").toBe(true);
	});

	it("leave no ahead file naming them where the pass is then refused", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		const disk = async () => ({ used: 99_000_000, free: 1_000_000 });

		const refused = await passAhead(at.passing, {
			...how,
			limits: { ...how.limits, disk },
		});

		expect(refused).toMatchObject({ failed: true });
		const file = join(at.scratch, "handover", LEFT, aheadFileOf(SESSION));
		expect(existsSync(file), "its ahead file").toBe(false);
	});
});

describe("a pass that holds nothing a later one builds on", () => {
	it("is written as none where nothing the scratch holds goes", async () => {
		const at = ends();
		wrote(at.scratch, "node_modules/made/again.js");

		const none = await passAhead(at.passing, how);

		expect(none).toEqual({ not: "nothing its scratch holds goes" });
		expect(existsSync(partsIn(at.scratch)), "parts").toBe(false);
	});

	it("is kept as landed where it named paths gone and sent no file", async () => {
		const at = ends();
		wrote(at.scratch, "node_modules/made/again.js");
		wrote(at.scratch, "notes.md", "read\n");
		await passed(at);
		rmSync(join(at.scratch, "notes.md"));

		const { wrote: second, laid } = await passed(at);

		expect(second).toMatchObject({ pass: 2, after: 1, files: 0, gone: 1 });
		expect(laid).toMatchObject({ pass: 2, whole: true });
		expect(passLanded(at.passing, 2), "kept as landed").toBe(true);
		expect(await passAhead(at.passing, how)).toEqual({ stands: 2 });
	});

	it("isn't kept as landed while another process packs a pass", async () => {
		const at = filled();
		await passAhead(at.passing, how);
		const letGo = packsHeld(at.passing);

		expect(passLanded(at.passing, 1)).toBe("held");
		letGo?.();
		expect(passLanded(at.passing, 1)).toBe(true);
	});
});

describe("a pass laid over what stands", () => {
	it("lays a changed file dated ahead of this clock over the copy that stands", async () => {
		const at = filled();
		await passed(at);
		const note = wrote(at.scratch, "notes.md", "written a second ago\n");
		writtenAt(note, Date.now() / 1000 + 3600);

		const { laid } = await passed(at);

		expect(laid).toMatchObject({ pass: 2, whole: true, stayed: [] });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
	});

	it("lays a pass that holds the scratch whole where its numbering began again", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passed(at);
		rmSync(recordOf(at.scratch, LANDS, SESSION, "carry-ahead"));
		wrote(at.scratch, "notes.md", "read thrice\n");

		const again = await passAhead(at.passing, how);
		const laid = brought(at);

		expect(again).toMatchObject({ pass: 1, after: 0 });
		expect(laid).toMatchObject({ pass: 1, whole: true, files: 3 });
		expect(standsIn(at.lands)).toMatchObject({ pass: 1, whole: true });
		expect(heldUnder(laidIn(at))).toEqual(ownIn(at.scratch));
	});

	it("lays only a pass that holds the scratch whole after a laying cut short", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		await passAhead(at.passing, how);
		keepStands(at.lands, { pass: 1, whole: false, cut: 2 });

		const after = brought(at);
		await passAhead(at.passing, { ...how, whole: true });
		const whole = brought(at);

		expect(after).toEqual({
			not: "a laying of pass 2 here was cut short, so only a pass that holds the scratch whole is laid",
			wholeNext: true,
		});
		expect(whole).toMatchObject({ pass: 3, whole: true, files: 3 });
		expect(standsIn(at.lands)).toMatchObject({ pass: 3, whole: true });
		expect(standsIn(at.lands)).not.toHaveProperty("cut");
	});

	it("is flushed to the disk once, after every part of it", async () => {
		const at = filled();
		await passAhead(at.passing, how);
		const asked: string[] = [];
		const synced = (lies: string) => {
			asked.push(lies);
			return true;
		};
		const said = crossed(at);

		const laid = layPass({ ...at.lands, said, now: Date.now(), synced });

		expect(said.parts).toHaveLength(2);
		expect(laid).toMatchObject({ pass: 1, whole: true });
		expect(asked).toEqual([laidIn(at)]);
	});

	it("doesn't stand where its flush fails, and only a whole pass is laid next", async () => {
		const at = filled();
		await passAhead(at.passing, how);
		const said = crossed(at);

		const laid = layPass({
			...at.lands,
			said,
			now: Date.now(),
			synced: () => false,
		});

		expect(laid).toEqual({ not: NOT_FLUSHED, wholeNext: true });
		expect(standsIn(at.lands)).toEqual({ pass: 0, whole: false, cut: 1 });
	});

	it.each([
		["as it is held open", true],
		["by where it stood, where it has no path of its own", false],
	])(
		"has what it names gone taken out of a folder %s, through no link",
		(_, by) => {
			const at = ends();
			const elsewhere = folder(made, "elsewhere");
			wrote(elsewhere, "kept.md", "another's\n");
			const into = join(at.landing, "into");
			const gone = wrote(into, "deep/gone.md");
			linked(into, "labs", elsewhere);

			const kept = takenOut(into, ["labs/kept.md", "deep/gone.md", "deep"], by);

			expect(kept).toEqual([]);
			expect(existsSync(join(elsewhere, "kept.md")), "another's").toBe(true);
			expect(existsSync(dirname(gone)), "the folder gone").toBe(false);
		},
	);
});

describe("a placing a fault stops", () => {
	it("places on a second asking what the first couldn't lay", async () => {
		const { at, placing } = await leaving();
		const archive = placing.archive ?? "";
		copyFileSync(archive, `${archive}.whole`);
		truncateSync(archive, 600);

		const first = placeAhead(placing);
		renameSync(`${archive}.whole`, archive);
		const second = placeAhead(placing);

		expect(first).toMatchObject({ laid: false, files: 0, stayedNeeded: 1 });
		expect(first.stayed[0]?.path).toBe(ARCHIVE);
		expect(first.stayed[0]?.why).toMatch(/wasn't laid whole over it/);
		expect(second).toMatchObject({ laid: true, files: 3, stayed: [] });
		expect(ownIn(at.landing)).toEqual(ownIn(at.scratch));
	});

	it.skipIf(!modesHold)(
		"goes on, asked again, with a move that was stopped part-way",
		async () => {
			const { at, placing } = await leaving();
			wrote(at.landing, "labs/here.md", "another session's\n");
			chmodSync(join(at.landing, "labs"), 0o500);

			const first = placeAhead(placing);
			const stood = standsIn(at.lands);
			chmodSync(join(at.landing, "labs"), 0o700);
			const second = placeAhead(placing);

			expect(first).toMatchObject({ laid: false, files: 0, stayedNeeded: 1 });
			expect(first.stayed[0]?.path).toBe(ARCHIVE);
			expect(first.stayed[0]?.why).toContain(PLACING_CUT);
			expect(stood).toMatchObject({
				whole: false,
				cut: 2,
				placing: placing.said.sha256,
			});
			expect(second).toMatchObject({
				laid: true,
				files: 3,
				stayed: [],
				counted: { files: 3 },
			});
			expect(ownIn(at.landing)).toEqual({
				...ownIn(at.scratch),
				"labs/here.md": "another session's\n",
			});
			expect(standsIn(at.lands)).toEqual({ pass: 0, whole: false });
			expect(placeAhead(placing), "asked a third time").toEqual(second);
		},
	);

	it("goes on with a move stopped part-way for its own carry alone", async () => {
		const { at, placing } = await leaving();
		const cut = { pass: 1, whole: false, cut: 2, placing: "another's sum" };
		keepStands(at.lands, cut);

		const laid = placeAhead(placing);

		expect(laid).toMatchObject({ laid: false, stayedNeeded: 1 });
		expect(laid.stayed[0]).toMatchObject({ path: "./" });
		expect(ownIn(at.landing)).toEqual({});
	});

	it("says another process holds the folder as an asking again mends", async () => {
		const { at, placing } = await leaving();
		const letGo = folderHeld(at.lands);

		const laid = placeAhead(placing);

		letGo?.();
		expect(laid.stayed).toEqual([
			{
				path: ARCHIVE,
				why: `${HELD_BY_ANOTHER}; what came lies in bulk/${LEFT}/${SESSION}.ahead/`,
				needed: true,
			},
		]);
		expect(standsIn(at.lands)).toMatchObject({ pass: 1, whole: true });
	});

	it.skipIf(!modesHold)(
		"answers, and throws nothing, where its hold can't be written",
		async () => {
			const { at, placing } = await leaving();
			const state = dirname(
				recordOf(at.landing, LEFT, SESSION, "carry-ahead-laid"),
			);
			chmodSync(state, 0o500);

			const laid = placeAhead(placing);
			chmodSync(state, 0o700);

			expect(laid).toMatchObject({ laid: false, stayedNeeded: 1 });
			expect(laid.stayed[0]?.why).toMatch(/couldn't be placed \(/);
			expect(ownIn(at.landing)).toEqual({});
		},
	);
});

describe("what stands in the scratch where a file is to be placed", () => {
	it("keeps a newer file, the one that came staying in the passes' folder, and says no count", async () => {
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
		expect(laid).not.toHaveProperty("counted");
		expect(heldUnder(laidIn(at))).toEqual({ "notes.md": "read\n" });
	});

	it("says nothing of a newer file that holds the same bytes, and counts", async () => {
		const at = filled();
		writtenAt(join(at.scratch, "notes.md"), 1_000_000);
		await passed(at);
		wrote(at.landing, "notes.md", "read\n");

		const { laid } = await carried(at, 1);

		expect(laid).toMatchObject({
			laid: true,
			files: 3,
			stayed: [],
			counted: { files: 3 },
		});
		expect(existsSync(laidIn(at)), "the passes' folder").toBe(false);
	});

	it("keeps a newer file of the same size that holds other bytes", async () => {
		const at = filled();
		writtenAt(join(at.scratch, "notes.md"), 1_000_000);
		await passed(at);
		wrote(at.landing, "notes.md", "raed\n");

		const { laid } = await carried(at, 1);

		expect(laid?.stayed).toEqual([
			{ path: "notes.md", why: "newer here", needed: true },
		]);
		expect(ownIn(at.landing)["notes.md"]).toBe("raed\n");
	});

	it.each([
		[
			"a file where a folder comes",
			(landing: string) => void wrote(landing, "labs", "a file here\n"),
			{ path: "labs/", why: "what stands at its name here is no folder" },
			1,
		],
		[
			"a link where a folder comes",
			(landing: string, elsewhere: string) =>
				linked(landing, "labs", elsewhere),
			{ path: "labs/", why: "what stands at its name here is no folder" },
			1,
		],
		[
			"a folder where a file comes",
			(landing: string) => void wrote(landing, "notes.md/in.md"),
			{ path: "notes.md", why: "a folder stands at its name here" },
			2,
		],
		[
			"a link where a file comes",
			(landing: string, elsewhere: string) =>
				symlinkSync(join(elsewhere, "kept.md"), join(landing, "notes.md")),
			{ path: "notes.md", why: "a link stands at its name here" },
			2,
		],
	])("leaves %s, and what lies elsewhere", async (_, stands, stayed, files) => {
		const at = filled();
		await passed(at);
		const elsewhere = folder(made, "elsewhere");
		wrote(elsewhere, "kept.md", "another's\n");
		stands(at.landing, elsewhere);

		const { laid } = await carried(at, 1);

		expect(laid).toMatchObject({ laid: true, files });
		expect(laid?.stayed).toEqual([{ ...stayed, needed: true }]);
		expect(heldUnder(elsewhere)).toEqual({ "kept.md": "another's\n" });
	});
});

describe("a folder that isn't what its carry's done file counts", () => {
	it.each([
		[
			"a file under another name",
			(laid: string) =>
				renameSync(join(laid, "notes.md"), join(laid, "noted.md")),
		],
		[
			"a file more, of no bytes",
			(laid: string) => void wrote(laid, "more", ""),
		],
		[
			"a link beside its files",
			(laid: string) => symlinkSync("notes.md", join(laid, "linked.md")),
		],
	])(
		"is not placed where it holds %s, and stands as it stood",
		async (_, alter) => {
			const at = filled();
			await passed(at);
			alter(laidIn(at));

			const { laid } = await carried(at, 1);

			expect(laid).toMatchObject({ laid: false, files: 0, stayedNeeded: 1 });
			expect(laid?.stayed[0]?.path).toBe("./");
			expect(laid?.stayed[0]?.why).toMatch(
				/where its done file says 3 and 10005/,
			);
			expect(ownIn(at.landing)).toEqual({});
			expect(standsIn(at.lands)).toMatchObject({ pass: 1, whole: true });
			expect(standsIn(at.lands)).not.toHaveProperty("cut");
		},
	);

	it("is placed where it stands at a later pass than its carry follows", async () => {
		const at = filled();
		await passed(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		wrote(at.scratch, "labs/c.bin", "c".repeat(100));
		await passAhead(at.passing, how);
		const second = brought(at);
		rmSync(join(at.scratch, "labs/c.bin"));

		const { laid } = await carried(at, 1);

		expect(second).toMatchObject({ pass: 2, whole: true });
		expect(laid).toMatchObject({ laid: true, files: 3, stayed: [] });
		expect(ownIn(at.landing)).toEqual(ownIn(at.scratch));
	});
});
