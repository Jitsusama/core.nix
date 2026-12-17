/**
 * When work kept for a session that ended goes: past its days, never
 * while a hypha it names lives or that can't be read, a few a run.
 */

import { expect, it } from "vitest";
import {
	type KeptWork,
	keptWorkGoes,
	type LivingRead,
} from "../../../../lib/core/work/kept-work/goes.ts";
import { SWEEP_NUMBERS } from "../../../../lib/core/work/sweep-numbers.ts";

const DAY = 24 * 60 * 60 * 1000;
const NOW = Date.parse("2026-12-16T12:00:00Z");
const NONE: LivingRead = { living: [] };

/** A kept thing made `days` ago, and whether it was taken. */
function kept(
	name: string,
	days: number,
	more: Partial<KeptWork> = {},
): KeptWork & { gone: boolean } {
	const thing = {
		kind: "ref",
		name,
		madeAt: NOW - days * DAY,
		gone: false,
		take() {
			thing.gone = true;
		},
		...more,
	};
	return thing;
}

it("takes what is past its days, and keeps what is under them", async () => {
	const old = kept("old", 31, { commit: "c".repeat(40), bytes: 7, files: 2 });
	const young = kept("young", 29);

	const said = await keptWorkGoes({
		things: [young, old],
		living: () => NONE,
		now: NOW,
	});

	expect(said).toEqual({
		stands: 2,
		days: SWEEP_NUMBERS.keptWorkDays,
		due: 1,
		took: [
			{
				kind: "ref",
				name: "old",
				days: 31,
				commit: "c".repeat(40),
				bytes: 7,
				files: 2,
			},
		],
		kept: [],
	});
	expect([old.gone, young.gone]).toEqual([true, false]);
});

it("names what would go and takes none of it on a run that only lists", async () => {
	const old = kept("old", 31, { commit: "c".repeat(40) });
	const older = kept("older", 45);
	const lived = kept("lived", 40, { hyphae: ["QEST-1-AAAAAA"] });

	const said = await keptWorkGoes({
		things: [old, older, lived, kept("young", 2)],
		living: () => ({ living: [{ id: "QEST-1-AAAAAA", trees: [] }] }),
		now: NOW,
		lists: true,
	});

	expect(said).toEqual({
		stands: 4,
		days: SWEEP_NUMBERS.keptWorkDays,
		due: 3,
		took: [],
		listed: [
			{ kind: "ref", name: "older", days: 45 },
			{ kind: "ref", name: "old", days: 31, commit: "c".repeat(40) },
		],
		kept: [
			{
				name: "lived",
				why: "QEST-1-AAAAAA, which it was kept for, has a living session",
			},
		],
	});
	expect([old.gone, older.gone, lived.gone]).toEqual([false, false, false]);
});

it("names the first two hundred a listing run found and counts the rest", async () => {
	const many = Array.from({ length: 203 }, (_, at) => kept(`r${at}`, 31 + at));

	const said = await keptWorkGoes({
		things: many,
		living: () => NONE,
		now: NOW,
		lists: true,
	});

	expect(said.listed).toHaveLength(200);
	expect(said.listedMore).toBe(3);
	expect(many.filter((one) => one.gone)).toEqual([]);
});

it("reads which hyphae live only where something is past its days", async () => {
	let asked = 0;

	await keptWorkGoes({
		things: [kept("young", 29)],
		living: () => {
			asked += 1;
			return NONE;
		},
		now: NOW,
	});

	expect(asked, "nothing due, nothing read").toBe(0);
});

it("keeps a thing whose making can't be dated, or is dated ahead of now", async () => {
	const undated = kept("undated", 0, { madeAt: Number.NaN });
	const ahead = kept("ahead", -40);

	const said = await keptWorkGoes({
		things: [undated, ahead],
		living: () => NONE,
		now: NOW,
	});

	expect(said.due).toBe(0);
	expect([undated.gone, ahead.gone]).toEqual([false, false]);
});

it("keeps a thing while a hypha it was kept for has a living session", async () => {
	const theirs = kept("theirs", 40, { hyphae: ["QEST-1-AAAAAA"] });
	const ended = kept("ended", 40, { hyphae: ["QEST-1-BBBBBB"] });

	const said = await keptWorkGoes({
		things: [theirs, ended],
		living: () => ({ living: [{ id: "QEST-1-AAAAAA", trees: [] }] }),
		now: NOW,
	});

	expect(said.kept).toEqual([
		{
			name: "theirs",
			why: "QEST-1-AAAAAA, which it was kept for, has a living session",
		},
	]);
	expect([theirs.gone, ended.gone]).toEqual([false, true]);
});

it("keeps a thing a living hypha lists a tree of the same name as", async () => {
	const listed = kept("/kept/skiff-0a1b2c3d", 40, { tree: "skiff" });
	const unlisted = kept("/kept/tern-0a1b2c3d", 40, { tree: "tern" });

	const said = await keptWorkGoes({
		things: [listed, unlisted],
		living: () => ({
			living: [{ id: "QEST-1-AAAAAA", trees: ["/trees/skiff"] }],
		}),
		now: NOW,
	});

	expect(said.kept).toEqual([
		{
			name: "/kept/skiff-0a1b2c3d",
			why: "QEST-1-AAAAAA, which has a living session, lists a tree of its name",
		},
	]);
	expect([listed.gone, unlisted.gone]).toEqual([false, true]);
});

it("keeps every thing that names whose it was where the reading isn't whole, and takes one that names nobody", async () => {
	const named = kept("named", 40, { hyphae: ["QEST-1-AAAAAA"] });
	const byTree = kept("by-tree", 40, { tree: "skiff" });
	const nobodys = kept("nobodys", 40);

	const said = await keptWorkGoes({
		things: [named, byTree, nobodys],
		living: () => ({ unread: "a realm was passed over" }),
		now: NOW,
	});

	expect(said.unread).toBe("a realm was passed over");
	expect(said.kept.map((one) => one.name)).toEqual(["named", "by-tree"]);
	expect(said.kept[0]?.why).toBe(
		"which hyphae have a living session couldn't be read whole (a realm was passed over)",
	);
	expect([named.gone, byTree.gone, nobodys.gone]).toEqual([false, false, true]);
});

it("reads a reading that threw as one that isn't whole", async () => {
	const named = kept("named", 40, { hyphae: ["QEST-1-AAAAAA"] });

	const said = await keptWorkGoes({
		things: [named],
		living: () => {
			throw new Error("the store is locked");
		},
		now: NOW,
	});

	expect(said.unread).toBe("the store is locked");
	expect(named.gone, "it stays where who lives can't be read").toBe(false);
});

it("keeps a thing whose record names more hyphae than it lists", async () => {
	const many = kept("many", 40, {
		hyphae: ["QEST-1-BBBBBB"],
		hyphaeMore: true,
	});

	const said = await keptWorkGoes({
		things: [many],
		living: () => NONE,
		now: NOW,
	});

	expect(said.kept[0]?.why).toBe(
		"its record names more hyphae than it lists, so none can be read as ended",
	);
	expect(many.gone, "it stays").toBe(false);
});

it("takes its share a run, the oldest first, and says how many it left", async () => {
	const things = [35, 50, 45, 60, 40, 55, 65].map((days) =>
		kept(`aged-${days}`, days),
	);

	const said = await keptWorkGoes({
		things,
		living: () => NONE,
		now: NOW,
	});

	expect(SWEEP_NUMBERS.keptWorkTakes).toBe(5);
	expect(said.took.map((one) => one.name)).toEqual([
		"aged-65",
		"aged-60",
		"aged-55",
		"aged-50",
		"aged-45",
	]);
	expect(said.left).toBe(2);
});

it("keeps a thing its lister says something works in, and one that won't go", async () => {
	const busy = kept("busy", 40, { staysFor: () => "a process stands in it" });
	const stuck = kept("stuck", 40, {
		take() {
			throw new Error("rm said no");
		},
	});

	const said = await keptWorkGoes({
		things: [busy, stuck],
		living: () => NONE,
		now: NOW,
	});

	expect(said.took).toEqual([]);
	expect(said.kept).toEqual([
		{ name: "busy", why: "a process stands in it" },
		{ name: "stuck", why: "it wouldn't go (rm said no)" },
	]);
});

it("takes nothing more once told to stand down, and pauses before each take", async () => {
	const things = [kept("first", 50), kept("second", 40)];
	let pauses = 0;

	const said = await keptWorkGoes({
		things,
		living: () => NONE,
		now: NOW,
		between: async () => {
			pauses += 1;
		},
		standsDownFor: () => (pauses === 0 ? undefined : "a call"),
	});

	expect(said.took.map((one) => one.name)).toEqual(["first"]);
	expect(said.stoodDownFor).toBe("a call");
	expect(said.left).toBe(1);
	expect(things.map((one) => one.gone)).toEqual([true, false]);
});

it("names the first few that stay and counts the rest", async () => {
	const things = [1, 2, 3, 4, 5, 6, 7].map((n) =>
		kept(`theirs-${n}`, 40 + n, { hyphae: ["QEST-1-AAAAAA"] }),
	);

	const said = await keptWorkGoes({
		things,
		living: () => ({ living: [{ id: "QEST-1-AAAAAA", trees: [] }] }),
		now: NOW,
	});

	expect(said.kept).toHaveLength(5);
	expect(said.keptMore).toBe(2);
});

it("takes a thing made thirty days ago to the millisecond, and keeps one a millisecond younger", async () => {
	const days = SWEEP_NUMBERS.keptWorkDays;
	const due = kept("due", days);
	const under = kept("under", days, { madeAt: NOW - days * DAY + 1 });

	const said = await keptWorkGoes({
		things: [due, under],
		living: () => NONE,
		now: NOW,
	});

	expect(said.due).toBe(1);
	expect([due.gone, under.gone]).toEqual([true, false]);
});

it("keeps a thing whose record says it was claimed and lists no hypha at all", async () => {
	// As putting aside writes where a hypha was left out of the walk:
	// claimed, and none named.
	const unnamed = kept("unnamed", 40, { hyphae: [], hyphaeMore: true });

	const said = await keptWorkGoes({
		things: [unnamed],
		living: () => NONE,
		now: NOW,
	});

	expect(said.kept).toEqual([
		{
			name: "unnamed",
			why: "its record names more hyphae than it lists, so none can be read as ended",
		},
	]);
	expect(unnamed.gone, "it stays").toBe(false);
});

it("keeps a thing kept from the place a living hypha lists a tree at, and takes one from another", async () => {
	const theirs = kept("theirs", 40, {
		kind: "tree",
		keptFrom: (tree) => tree === "/room/trees/app/src",
	});
	const others = kept("others", 40, {
		kind: "tree",
		keptFrom: (tree) => tree === "/room/trees/lib/src",
	});

	const said = await keptWorkGoes({
		things: [theirs, others],
		living: () => ({
			living: [{ id: "QEST-1-AAAAAA", trees: ["/room/trees/app/src"] }],
		}),
		now: NOW,
	});

	expect(said.kept).toEqual([
		{
			name: "theirs",
			why: "QEST-1-AAAAAA, which has a living session, lists the tree at its place",
		},
	]);
	expect([theirs.gone, others.gone]).toEqual([false, true]);
});

it("names a thing no run has named and takes none of it, beside the one it takes", async () => {
	const unnamed = kept("unnamed", 50, { listsFirst: true });
	const named = kept("named", 40);

	const said = await keptWorkGoes({
		things: [unnamed, named],
		living: () => NONE,
		now: NOW,
	});

	expect(said.listed).toEqual([{ kind: "ref", name: "unnamed", days: 50 }]);
	expect(said.took.map((one) => one.name)).toEqual(["named"]);
	expect([unnamed.gone, named.gone]).toEqual([false, true]);
});

it("asks what works in a thing again after the pause, the moment before it goes", async () => {
	const heard: string[] = [];
	let paused = false;
	const taken = kept("taken", 50, {
		staysFor: () => {
			heard.push("taken asked");
			return undefined;
		},
	});
	const entered = kept("entered", 40, {
		staysFor: () => {
			heard.push("entered asked");
			// Something began to work in it while the run paused.
			return paused ? "a process works in it" : undefined;
		},
	});
	const busy = kept("busy", 45, { staysFor: () => "a process works in it" });

	const said = await keptWorkGoes({
		things: [taken, entered, busy],
		living: () => NONE,
		now: NOW,
		between: async () => {
			heard.push("paused");
			paused = taken.gone;
		},
		taking: (thing) => heard.push(`taking ${thing.name}`),
	});

	expect(heard).toEqual([
		"taken asked",
		"paused",
		"taken asked",
		"taking taken",
		// One that stays at the first asking costs the run no pause.
		"entered asked",
		"paused",
		"entered asked",
	]);
	expect(said.took.map((one) => one.name)).toEqual(["taken"]);
	expect(said.kept.map((one) => one.name)).toEqual(["busy", "entered"]);
	expect(entered.gone, "it stays").toBe(false);
});

it("says a folder that wouldn't go whole may be part gone, and a ref only that it wouldn't go", async () => {
	const stuck = (kind: string) =>
		kept(kind, 40, {
			kind,
			take() {
				throw new Error("rm said no");
			},
		});

	const said = await keptWorkGoes({
		things: [stuck("folder"), stuck("ref")],
		living: () => NONE,
		now: NOW,
	});

	expect(said.kept).toEqual([
		{
			name: "folder",
			why: "it wouldn't go whole, and part of it may be gone (rm said no)",
		},
		{ name: "ref", why: "it wouldn't go (rm said no)" },
	]);
});
