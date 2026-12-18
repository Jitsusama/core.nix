/**
 * The day a keep stands named before a pass takes it: never taken
 * with no mark a day old, nor before twenty-four passes an hour or
 * more apart have found it named; the mark that names it, and what
 * a pass does where it says another day or doesn't read; and its
 * hypha's Journey, which takes the line that names it and the line
 * that it goes, or the keep stays.
 */

import {
	chmodSync,
	mkdirSync,
	renameSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { KEPT_FOR_MS } from "../../../../lib/internal/room/lane-aside-keep.ts";
import {
	GOES_NOTE,
	NAMED_FOR_MS,
	SEEN_EACH_MS,
} from "../../../../lib/internal/room/lane-aside-keep-goes.ts";
import { lies } from "../carry/support/machines.ts";
import { DAY, NOW } from "./support/aside.ts";
import {
	folderWent,
	iso,
	keepsKept,
	markOf,
	namedADay,
	passAt,
} from "./support/keeps-go.ts";

const { keptAside } = keepsKept();

describe("a keep named as past its days", () => {
	it("is never taken with no mark a day old: it stands through the day after it was named, said once", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const named = NOW + KEPT_FOR_MS;
		await passAt(at, named);

		const within = await passAt(at, named + NAMED_FOR_MS - 1);

		expect(within.went).toEqual({
			stand: 1,
			named: [],
			waiting: 1,
			gone: [],
			stayed: [],
		});
		expect(within.lines).toEqual([]);
		expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
	});

	it("is not taken at the first pass after its machine stood stopped through the day, nor until twenty-four passes an hour or more apart have found it named", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const named = NOW + KEPT_FOR_MS;
		await passAt(at, named);
		const back = named + 9 * DAY;

		const first = await passAt(at, back);
		const hourly: number[] = [];
		for (let hour = 1; hour < 23; hour += 1) {
			const passed = await passAt(at, back + hour * SEEN_EACH_MS);
			hourly.push(passed.went.waiting - passed.went.gone.length);
		}
		const took = await passAt(at, back + 23 * SEEN_EACH_MS);

		expect(first.went).toMatchObject({ waiting: 1, gone: [] });
		expect(hourly).toEqual(new Array(22).fill(1));
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
	});

	it("counts a pass once an hour at most, so with a pass each quarter of one it goes as the day ends and not before", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const named = NOW + KEPT_FOR_MS;
		await passAt(at, named);

		let waited = 0;
		for (let quarter = 1; quarter < 96; quarter += 1) {
			const passed = await passAt(at, named + (quarter * SEEN_EACH_MS) / 4);
			waited += passed.went.waiting - passed.went.gone.length;
		}
		const hours = markOf(at.keep.at).hours;
		const took = await passAt(at, named + NAMED_FOR_MS);

		expect(waited).toBe(95);
		expect(hours).toBe(23);
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
	});
});

describe("a keep whose hypha's Journey doesn't take its line", () => {
	it.each([
		["answers that it took none", () => false, ""],
		[
			"throws, said with what it threw",
			() => {
				throw new Error("no space left\non the device");
			},
			" (no space left on the device)",
		],
	])(
		"is not named, and so never taken, while this machine keeps that record and its Journey %s",
		async (_how, journal, cause) => {
			const at = await keptAside();
			folderWent(at, NOW);

			const first = await passAt(at, NOW + KEPT_FOR_MS, { journal });
			const later = await passAt(at, NOW + KEPT_FOR_MS + 9 * DAY, { journal });

			for (const passed of [first, later]) {
				expect(passed.went).toMatchObject({ named: [], gone: [] });
				expect(passed.went.stayed).toEqual([
					{
						at: at.keep.at,
						why: `its hypha's Journey didn't take the line that names it${cause}, so a pass after this one names it`,
					},
				]);
			}
			expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
		},
	);

	it.each([
		["isn't taken", () => false, ""],
		// What a Journey grown to answer later would: no yes, so it keeps.
		["is answered with what is no yes", () => JSON.parse('"later"'), ""],
		[
			"throws, said with what it threw",
			() => {
				throw new Error("the hypha is held by another writer");
			},
			" (the hypha is held by another writer)",
		],
	])(
		"stays where the line that it goes %s, though it was named a day ago",
		async (_how, journal, cause) => {
			const at = await keptAside();
			folderWent(at, NOW);
			await namedADay(at, NOW + KEPT_FOR_MS);

			const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS, {
				journal,
			});

			expect(took.went.gone).toEqual([]);
			expect(took.went.stayed).toEqual([
				{
					at: at.keep.at,
					why: `its hypha's Journey didn't take the line that it goes${cause}`,
				},
			]);
			expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
		},
	);

	it("is named and taken by the pass's line alone where this machine keeps no record of its hypha", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		rmSync(at.record, { recursive: true });
		const journal = () => false;

		const named = await namedADay(at, NOW + KEPT_FOR_MS, { journal });
		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS, {
			journal,
		});

		expect(named.went.named).toMatchObject([{ at: at.keep.at }]);
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
	});

	it("is named afresh in that Journey, not taken, where it was named while this machine kept no record of its hypha and it keeps one now", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const due = NOW + KEPT_FOR_MS;
		rmSync(at.record, { recursive: true });
		await namedADay(at, due);
		const unsaid = markOf(at.keep.at);
		mkdirSync(at.record);
		writeFileSync(join(at.record, "README.md"), "# A hypha\n");

		const again = await passAt(at, due + NAMED_FOR_MS);

		expect(unsaid).toMatchObject({ told: false });
		expect(again.went).toMatchObject({ gone: [], named: [{ at: at.keep.at }] });
		expect(again.lines).toHaveLength(1);
		expect(again.lines[0]).toContain("this machine's sweep names it now");
		expect(markOf(at.keep.at)).toMatchObject({
			named: iso(due + NAMED_FOR_MS),
			hours: 0,
			told: true,
		});
	});

	it("is neither named nor taken where whether this machine keeps its hypha's record can't be told", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const due = NOW + KEPT_FOR_MS;
		rmSync(at.record, { recursive: true });
		const recordOf = async () => {
			throw new Error("the hyphae can't be looked at");
		};
		const stays = [
			{
				at: at.keep.at,
				why: "whether this machine keeps its hypha's record can't be told (the hyphae can't be looked at)",
			},
		];

		const unnamed = await passAt(at, due, { recordOf });
		const marked = lies(join(at.keep.at, GOES_NOTE));
		await namedADay(at, due);
		const untaken = await passAt(at, due + NAMED_FOR_MS, { recordOf });

		expect(unnamed.went).toMatchObject({ named: [], gone: [], stayed: stays });
		expect(marked).toBe("gone");
		expect(untaken.went).toMatchObject({ named: [], gone: [], stayed: stays });
		expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
	});

	it("stays where its Journey took the line that names it and this machine keeps that hypha's record no more", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const due = NOW + KEPT_FOR_MS;
		await namedADay(at, due);
		renameSync(at.record, `${at.record}.away`);

		const took = await passAt(at, due + NAMED_FOR_MS);

		expect(took.went).toMatchObject({ gone: [], named: [] });
		expect(took.went.stayed).toEqual([
			{
				at: at.keep.at,
				why: "its hypha's Journey took the line that names it, and this machine keeps that hypha's record no more, so the line that it goes can't be written there: it stays until that record is kept here again, when a pass takes it, or goes.json in it is removed, when a pass names it afresh and one a day later takes it, by the pass's line alone unless that record is kept here by then",
			},
		]);
		expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
	});

	it.each([
		[
			"is taken by the pass that finds that record kept here again",
			(at: { record: string }) => renameSync(`${at.record}.away`, at.record),
			{ gone: 1, named: 0 },
		],
		[
			"is named afresh, with no record to tell, by the pass that finds its mark removed",
			(at: { keep: { at: string } }) => rmSync(join(at.keep.at, GOES_NOTE)),
			{ gone: 0, named: 1 },
		],
	])("stays so until released: it %s", async (_title, release, counts) => {
		const at = await keptAside();
		folderWent(at, NOW);
		const due = NOW + KEPT_FOR_MS;
		await namedADay(at, due);
		renameSync(at.record, `${at.record}.away`);
		await passAt(at, due + NAMED_FOR_MS);
		release(at);

		const { went } = await passAt(at, due + NAMED_FOR_MS + 1);

		expect({ gone: went.gone.length, named: went.named.length }).toEqual(
			counts,
		);
		expect(went.stayed).toEqual([]);
	});

	it("is told nothing of a keep whose mark can't be written: the line that names it waits for the mark", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		chmodSync(at.keep.at, 0o555);

		const passed = await passAt(at, NOW + KEPT_FOR_MS);
		chmodSync(at.keep.at, 0o755);

		expect(passed.lines).toEqual([]);
		expect(passed.went).toMatchObject({ named: [], gone: [] });
		expect(passed.went.stayed).toMatchObject([{ at: at.keep.at }]);
		expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
	});
});

describe("the mark a pass names a keep by", () => {
	it("lets no pass take the keep where it says another day than the keep goes by now: it is named again, and goes a day after that", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const named = NOW + KEPT_FOR_MS;
		await passAt(at, named);
		writeFileSync(
			join(at.keep.at, GOES_NOTE),
			JSON.stringify({ named: iso(named), goesAfter: iso(named - DAY) }),
		);

		const again = await namedADay(at, named + NAMED_FOR_MS);
		const within = await passAt(at, named + 2 * NAMED_FOR_MS - 1);
		const took = await passAt(at, named + 2 * NAMED_FOR_MS);

		expect(again.went).toMatchObject({ gone: [], waiting: 0 });
		expect(again.went.named).toMatchObject([{ at: at.keep.at }]);
		expect(within.went).toMatchObject({ gone: [], waiting: 1 });
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
	});

	it.each([
		["doesn't read", "{half a mark"],
		["says no time it was named", '{"goesAfter":"GOES"}'],
		["was named ahead of the clock", '{"named":"AHEAD","goesAfter":"GOES"}'],
		[
			"counts its passes to a time ahead of the clock",
			'{"named":"GOES","seen":"AHEAD","hours":99,"told":true,"goesAfter":"GOES"}',
		],
		[
			"counts its passes to no time that reads",
			'{"named":"GOES","seen":"lately","hours":99,"told":true,"goesAfter":"GOES"}',
		],
	])("lets no pass take the keep where it %s", async (_what, text) => {
		const at = await keptAside();
		folderWent(at, NOW);
		const due = NOW + KEPT_FOR_MS;
		writeFileSync(
			join(at.keep.at, GOES_NOTE),
			text.replaceAll("GOES", iso(due)).replace("AHEAD", iso(due + 9 * DAY)),
		);

		const passed = await passAt(at, due + 2 * DAY);

		expect(passed.went.gone).toEqual([]);
		expect(passed.went.named).toMatchObject([{ at: at.keep.at }]);
		expect(markOf(at.keep.at).named).toBe(iso(due + 2 * DAY));
	});

	it("earns no more passes than its own times allow: one that says ninety-nine, named two hours before, takes no keep", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const due = NOW + KEPT_FOR_MS;
		const named = iso(due + 23 * SEEN_EACH_MS);
		writeFileSync(
			join(at.keep.at, GOES_NOTE),
			JSON.stringify({ named, seen: named, hours: 99, goesAfter: iso(due) }),
		);

		const passed = await passAt(at, due + 25 * SEEN_EACH_MS);

		expect(passed.went).toMatchObject({ gone: [], named: [], waiting: 1 });
		expect(markOf(at.keep.at)).toMatchObject({ named, hours: 1 });
	});
});
