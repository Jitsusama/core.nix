/**
 * The keeps of folders set aside, taken once past their thirty days:
 * each by the day its folder went, the day it was kept where the
 * folder was given back, or the freshest keep's day beside it; named
 * a day before it goes, in its hypha's Journey and by a mark in it;
 * never taken while a folder of its name lies aside, with no mark a
 * day old, or where a note or a Journey fails; and nothing removed
 * but a keep's own folder.
 */

import {
	chmodSync,
	cpSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { WENT_NOTE } from "../../../../lib/internal/room/lane-aside.ts";
import { KEPT_FOR_MS } from "../../../../lib/internal/room/lane-aside-keep.ts";
import {
	GOES_NOTE,
	type KeepsGoing,
	keepsGo,
	keepsSaid,
	NAMED_FOR_MS,
} from "../../../../lib/internal/room/lane-aside-keep-goes.ts";
import { folderBytes } from "../../../../lib/internal/room/lane-aside-sums.ts";
import {
	KEEP_NOTE,
	workKept,
} from "../../../../lib/internal/room/lane-aside-work.ts";
import { commit, folder, lies, removeAll } from "../carry/support/machines.ts";
import { asideIn, keepOf, NAME, NOTE, NOW } from "./support/aside.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const DAY = 24 * 60 * 60 * 1000;
const iso = (ms: number) => new Date(ms).toISOString();

/** A folder set aside whose one repository holds a commit no remote has, kept at NOW, and its hypha's record. */
async function keptAside() {
	const aside = await asideIn(made);
	const head = await commit(aside.clone, "work.txt", "only here\n");
	const record = join(folder(made, "quests"), "QEST-20261205-ABC123");
	mkdirSync(record);
	writeFileSync(join(record, "README.md"), "# A hypha\n");
	const keep = keepOf(
		await workKept(aside.asking, aside.at, { ...NOTE, record }),
	);
	return { ...aside, head, record, keep, place: dirname(aside.at) };
}
type Kept = Awaited<ReturnType<typeof keptAside>>;

/** The folder goes at `when`, as the pass that takes it tells its keep. */
function folderWent(at: Kept, when: number, keep = at.keep.at) {
	writeFileSync(
		join(keep, WENT_NOTE),
		`${JSON.stringify({ folder: at.at, went: iso(when), noneBefore: iso(when + KEPT_FOR_MS), record: at.record })}\n`,
	);
	rmSync(at.at, { recursive: true, force: true });
}

/** A pass over the keeps at `now`, and the lines its hyphae's Journeys took. */
function going(at: Kept, now: number, over: Partial<KeepsGoing> = {}) {
	const lines: string[] = [];
	const ask: KeepsGoing = {
		kept: at.kept,
		lies: (name) =>
			existsSync(join(at.place, name)) ? join(at.place, name) : undefined,
		journal: (_record, line) => {
			lines.push(line);
			return true;
		},
		now: () => now,
		...over,
	};
	return { ask, lines };
}

/** What a pass at `now` did with the keeps, and what it said. */
async function passAt(at: Kept, now: number, over: Partial<KeepsGoing> = {}) {
	const { ask, lines } = going(at, now, over);
	return { went: await keepsGo(ask), lines };
}

const markOf = (keep: string) =>
	JSON.parse(readFileSync(join(keep, GOES_NOTE), "utf8"));

const BY_WENT = "the day its folder went";

describe("a keep whose folder went", () => {
	it("stands through the thirty days counted from the day its folder went, not the day it was kept", async () => {
		const at = await keptAside();
		const went = NOW + 8 * DAY;
		folderWent(at, went);

		const before = await passAt(at, went + KEPT_FOR_MS - 1);

		expect(before.went).toEqual({
			stand: 1,
			named: [],
			waiting: 0,
			gone: [],
			stayed: [],
		});
		expect(before.lines).toEqual([]);
		expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
	});

	it("is named at the first pass past them, in its hypha's Journey and by a mark in it, and is not taken", async () => {
		const at = await keptAside();
		const went = NOW + 8 * DAY;
		folderWent(at, went);
		const bytes = folderBytes(at.keep.at);
		const journal: string[] = [];

		const first = await passAt(at, went + KEPT_FOR_MS, {
			journal: (record, line) => journal.push(`${record}: ${line}`) > 0,
		});

		const heads = [`${at.head} refs/heads/main`, `${at.head} HEAD`];
		expect(first.went).toEqual({
			stand: 1,
			named: [{ at: at.keep.at, bytes, from: iso(went), by: BY_WENT, heads }],
			waiting: 0,
			gone: [],
			stayed: [],
		});
		expect(journal).toEqual([
			`${at.record}: The git work kept at ${at.keep.at}, of the folder ${NOTE.stood} on kestrel, which a spawn made for session ${NOTE.session}, is past the 30 days it is kept for, counted from ${iso(went)}, ${BY_WENT}: this machine's sweep names it now, ${bytes} bytes, and takes it whole at a pass a day or more after this one. Until then ${join(at.keep.at, KEEP_NOTE)} says how each repository in it comes back, and a copy of the keep made elsewhere stays. It holds its repositories' heads by their commits: ${heads.join(", ")}.`,
		]);
		expect(markOf(at.keep.at)).toEqual({
			named: iso(went + KEPT_FOR_MS),
			from: iso(went),
			by: BY_WENT,
			goesAfter: iso(went + KEPT_FOR_MS),
		});
		expect(readdirSync(at.keep.at).sort()).toEqual([
			GOES_NOTE,
			KEEP_NOTE,
			"repository-1.bundle",
			WENT_NOTE,
		]);
	});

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

	it("is taken whole by the first pass a day after it was named, its line naming its path, its bytes and its heads, and its name's empty folder goes with it", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const named = NOW + KEPT_FOR_MS;
		await passAt(at, named);
		const bytes = folderBytes(at.keep.at);

		const took = await passAt(at, named + NAMED_FOR_MS);

		const heads = [`${at.head} refs/heads/main`, `${at.head} HEAD`];
		expect(took.went).toEqual({
			stand: 1,
			named: [],
			waiting: 0,
			gone: [{ at: at.keep.at, bytes, from: iso(NOW), by: BY_WENT, heads }],
			stayed: [],
		});
		expect(took.lines).toEqual([
			`The git work kept at ${at.keep.at}, of the folder ${NOTE.stood} on kestrel, which a spawn made for session ${NOTE.session}, is taken whole now, ${bytes} bytes: it stood past the 30 days it is kept for, counted from ${iso(NOW)}, ${BY_WENT}, a pass of this machine's sweep named it on ${iso(named)}, and it lay there still a day or more after. It held its repositories' heads by their commits: ${heads.join(", ")}. Nothing of it is kept.`,
		]);
		expect(lies(at.keep.at)).toBe("gone");
		expect(lies(join(at.kept, NAME))).toBe("gone");
		expect(lies(at.kept)).toBe("there");
		expect(keepsSaid(took.went, at.kept)).toBe(
			`1 keeps of their git work stood in ${at.kept} (0 past the 30 days they are kept for named now, which a pass a day or more after this one takes; 0 named before, not yet a day ago; 1 taken now, holding ${bytes} bytes: ${at.keep.at}, ${bytes} bytes, counted from ${iso(NOW)}, ${BY_WENT}, its repositories' heads by their commits: ${heads.join(", ")}; 0 past them that stay)`,
		);
	});

	it("stands to the day its own note promises, where that is later than thirty days from its day", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const promised = NOW + KEPT_FOR_MS + 5 * DAY;
		writeFileSync(
			join(at.keep.at, WENT_NOTE),
			JSON.stringify({ went: iso(NOW), noneBefore: iso(promised) }),
		);

		const before = await passAt(at, promised - 1);
		const after = await passAt(at, promised);

		expect(before.went.named).toEqual([]);
		expect(after.went.named).toMatchObject([{ at: at.keep.at }]);
		expect(markOf(at.keep.at).goesAfter).toBe(iso(promised));
	});

	it("goes with what a history guard's folders let nothing be written in", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const locked = join(at.keep.at, "repository-1.kept-aside", "run");
		mkdirSync(locked, { recursive: true });
		writeFileSync(join(locked, "a"), "moved\n");
		chmodSync(locked, 0o555);
		await passAt(at, NOW + KEPT_FOR_MS);

		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS);

		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
		expect(lies(at.keep.at)).toBe("gone");
	});
});

describe("a keep whose folder was given back", () => {
	it("goes by the day it was kept: no pass told it its folder went, and the folder lies nowhere aside", async () => {
		const at = await keptAside();
		rmSync(at.at, { recursive: true, force: true });

		const before = await passAt(at, NOW + KEPT_FOR_MS - 1);
		const named = await passAt(at, NOW + KEPT_FOR_MS);
		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS);

		expect(before.went.named).toEqual([]);
		expect(named.went.named).toMatchObject([
			{
				at: at.keep.at,
				from: iso(NOW),
				by: "the day it was kept, no pass having taken its folder, which lies nowhere aside",
			},
		]);
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
		expect(lies(at.keep.at)).toBe("gone");
	});
});

describe("a keep while a folder of its name lies set aside", () => {
	it("is never named or taken, however old, whether or not a pass told it a folder went", async () => {
		const at = await keptAside();
		const year = NOW + 365 * DAY;

		const untold = await passAt(at, year);
		writeFileSync(
			join(at.keep.at, WENT_NOTE),
			JSON.stringify({ went: iso(NOW), noneBefore: iso(NOW + KEPT_FOR_MS) }),
		);
		const told = await passAt(at, year + 2 * DAY);

		const stands = { stand: 1, named: [], waiting: 0, gone: [], stayed: [] };
		expect(untold.went).toEqual(stands);
		expect(told.went).toEqual(stands);
		expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
	});

	it("is not taken where the folder came to lie there after it was named, and its mark goes: it is named afresh once past its days again", async () => {
		const at = await keptAside();
		rmSync(at.at, { recursive: true, force: true });
		await passAt(at, NOW + KEPT_FOR_MS);
		mkdirSync(at.at);

		const aside = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS);
		rmSync(at.at, { recursive: true, force: true });
		const again = await passAt(at, NOW + KEPT_FOR_MS + 2 * NAMED_FOR_MS);

		expect(aside.went.gone).toEqual([]);
		expect(aside.went.stayed).toEqual([]);
		expect(again.went.gone).toEqual([]);
		expect(again.went.named).toMatchObject([{ at: at.keep.at }]);
		expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
	});

	it("is not taken where the folder came to lie there under the very pass that would take it", async () => {
		const at = await keptAside();
		rmSync(at.at, { recursive: true, force: true });
		await passAt(at, NOW + KEPT_FOR_MS);

		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS, {
			standsDown: async () => {
				mkdirSync(at.at, { recursive: true });
				return undefined;
			},
		});

		expect(took.went.gone).toEqual([]);
		expect(took.went.stayed).toEqual([
			{
				at: at.keep.at,
				why: `it changed under the pass: a folder of its name lies at ${at.at}`,
			},
		]);
		expect(took.lines).toEqual([]);
		expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
	});
});

describe("a keep left beside a fresher one", () => {
	/** A second keep of the folder, made eight days on with one commit more, and the folder gone a day after. */
	async function twoKeeps() {
		const at = await keptAside();
		await commit(at.clone, "more.txt", "and this\n");
		const later = NOW + 8 * DAY;
		const fresher = keepOf(
			await workKept({ ...at.asking, now: () => later }, at.at, NOTE),
		);
		const went = later + DAY;
		folderWent(at, went, fresher.at);
		return { at, fresher, went };
	}

	it("goes by the fresher's day and never before it: both are named at one pass, thirty days from the day the folder went", async () => {
		const { at, fresher, went } = await twoKeeps();
		expect(fresher.at).not.toBe(at.keep.at);

		const before = await passAt(at, went + KEPT_FOR_MS - 1);
		const named = await passAt(at, went + KEPT_FOR_MS);

		expect(before.went).toMatchObject({ stand: 2, named: [] });
		expect(named.went.named).toMatchObject([
			{
				at: at.keep.at,
				from: iso(went),
				by: `the day the fresher keep beside it at ${fresher.at} goes by`,
			},
			{ at: fresher.at, from: iso(went), by: BY_WENT },
		]);
	});

	it("stays where the fresher one doesn't read, by whose day it goes", async () => {
		const { at, fresher, went } = await twoKeeps();
		writeFileSync(join(fresher.at, WENT_NOTE), "{half a note");

		const passed = await passAt(at, went + 2 * KEPT_FOR_MS);

		expect(passed.went.named).toEqual([]);
		expect(passed.went.stayed).toMatchObject([
			{ at: at.keep.at },
			{ at: fresher.at },
		]);
		expect(passed.went.stayed[0]?.why).toContain(
			"the freshest keep beside it, by whose day it goes, doesn't read",
		);
	});
});

describe("a keep whose note doesn't read", () => {
	it.each([
		[WENT_NOTE, "{half a note", "doesn't read ("],
		[WENT_NOTE, "[]", "doesn't read as a note"],
		[WENT_NOTE, '{"went":"soon"}', "names no day its folder went"],
		[KEEP_NOTE, "{half a note", "doesn't read ("],
		[KEEP_NOTE, '{"keptOn":7}', "names no day it was kept"],
		[
			KEEP_NOTE,
			`{"keptOn":"${iso(NOW)}","noneBefore":"never"}`,
			"promises a day nothing takes it before that doesn't read",
		],
	])(
		"stays for good, said with why, where its %s says %s",
		async (note, text, why) => {
			const at = await keptAside();
			folderWent(at, NOW);
			writeFileSync(join(at.keep.at, note), text);

			const passed = await passAt(at, NOW + 10 * KEPT_FOR_MS);

			expect(passed.went).toMatchObject({ stand: 1, named: [], gone: [] });
			expect(passed.went.stayed).toMatchObject([{ at: at.keep.at }]);
			expect(passed.went.stayed[0]?.why).toContain(why);
			expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
		},
	);
});

describe("a keep a pass cut short left, which holds no note of what was kept", () => {
	it("goes by the time it is named for, named first as any other, in the Journey of the hypha its folder was named for", async () => {
		const at = await keptAside();
		rmSync(at.at, { recursive: true, force: true });
		rmSync(join(at.keep.at, KEEP_NOTE));
		const asked: string[] = [];
		const recordOf = async (name: string) => {
			asked.push(name);
			return at.record;
		};

		const before = await passAt(at, NOW + KEPT_FOR_MS - 1, { recordOf });
		const named = await passAt(at, NOW + KEPT_FOR_MS, { recordOf });
		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS, {
			recordOf,
		});

		expect(before.went.named).toEqual([]);
		expect(named.went.named).toMatchObject([
			{
				at: at.keep.at,
				from: iso(NOW),
				by: "the time it is named for, since it holds no note of what was kept",
				heads: [],
			},
		]);
		expect(named.lines[0]).toContain(
			`The git work kept at ${at.keep.at}, of a folder named ${NAME}, is past the 30 days`,
		);
		expect(named.lines[0]).toContain(
			"It holds no head of a repository that its note names.",
		);
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
		expect(took.lines).toHaveLength(1);
		expect(asked).toEqual([NAME, NAME]);
		expect(lies(at.keep.at)).toBe("gone");
	});
});

describe("a keep whose hypha's Journey doesn't take its line", () => {
	it("is not named, and so never taken, while this machine keeps that record", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const journal = () => false;

		const first = await passAt(at, NOW + KEPT_FOR_MS, { journal });
		const later = await passAt(at, NOW + KEPT_FOR_MS + 9 * DAY, { journal });

		for (const passed of [first, later]) {
			expect(passed.went).toMatchObject({ named: [], gone: [] });
			expect(passed.went.stayed).toEqual([
				{
					at: at.keep.at,
					why: "its hypha's Journey didn't take the line that names it, so a pass after this one names it",
				},
			]);
		}
		expect(lies(join(at.keep.at, GOES_NOTE))).toBe("gone");
	});

	it("stays where the line that it goes isn't taken, though it was named a day ago", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		await passAt(at, NOW + KEPT_FOR_MS);

		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS, {
			journal: () => false,
		});

		expect(took.went.gone).toEqual([]);
		expect(took.went.stayed).toEqual([
			{
				at: at.keep.at,
				why: "its hypha's Journey didn't take the line that it goes",
			},
		]);
		expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
	});

	it("is named and taken by the pass's line alone where this machine keeps no record of its hypha", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		rmSync(at.record, { recursive: true });
		const journal = () => false;

		const named = await passAt(at, NOW + KEPT_FOR_MS, { journal });
		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS, {
			journal,
		});

		expect(named.went.named).toMatchObject([{ at: at.keep.at }]);
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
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

		const again = await passAt(at, named + NAMED_FOR_MS);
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
	])("lets no pass take the keep where it %s", async (_what, text) => {
		const at = await keptAside();
		folderWent(at, NOW);
		const due = NOW + KEPT_FOR_MS;
		writeFileSync(
			join(at.keep.at, GOES_NOTE),
			text.replace("GOES", iso(due)).replace("AHEAD", iso(due + 9 * DAY)),
		);

		const passed = await passAt(at, due + 2 * DAY);

		expect(passed.went.gone).toEqual([]);
		expect(passed.went.named).toMatchObject([{ at: at.keep.at }]);
		expect(markOf(at.keep.at).named).toBe(iso(due + 2 * DAY));
	});
});

describe("what lies among the keeps that is no keep's own folder", () => {
	it("is never removed: a clone made beside a keep, a folder of another name, and a link or a file named as a keep is", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const beside = join(at.kept, NAME);
		const old = "20260101T000000000Z";
		mkdirSync(join(beside, "clone-to-bring-it-back"));
		writeFileSync(join(beside, "20260102T000000000Z"), "a file\n");
		const elsewhere = join(folder(made, "elsewhere"), "theirs");
		mkdirSync(elsewhere);
		symlinkSync(elsewhere, join(beside, old));
		mkdirSync(join(at.kept, "a-persons-own", old), { recursive: true });
		mkdirSync(join(at.kept, old));
		await passAt(at, NOW + KEPT_FOR_MS);

		const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS);

		expect(took.went).toMatchObject({ stand: 1, stayed: [] });
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
		expect(readdirSync(beside).sort()).toEqual([
			old,
			"20260102T000000000Z",
			"clone-to-bring-it-back",
		]);
		expect(lies(elsewhere)).toBe("there");
		expect(lies(join(at.kept, "a-persons-own", old))).toBe("there");
		expect(lies(join(at.kept, old))).toBe("there");
	});
});

describe("a pass over many keeps", () => {
	const OTHER = "abc123-1206082752-0000aaaa";

	/** Two keeps of two folders, both named at their day and a day old. */
	async function twoNamed() {
		const at = await keptAside();
		folderWent(at, NOW);
		const other = join(at.kept, OTHER, "20261219T090000000Z");
		cpSync(at.keep.at, other, { recursive: true });
		await passAt(at, NOW + KEPT_FOR_MS);
		return { at, other, now: NOW + KEPT_FOR_MS + NAMED_FOR_MS };
	}

	it("takes only as many as it is told, and says why it took no more", async () => {
		const { at, other, now } = await twoNamed();

		const took = await passAt(at, now, { most: 1 });

		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
		expect(took.went.notTaken).toBe(
			"a pass takes 1 keeps at most, and a pass after this one goes on",
		);
		expect(lies(other)).toBe("there");
		expect(keepsSaid(took.went, at.kept)).toContain(
			"; took no more keeps: a pass takes 1 keeps at most",
		);
	});

	it("takes none while it stands down, asked before each", async () => {
		const { at, other, now } = await twoNamed();

		const took = await passAt(at, now, {
			standsDown: async () => "the person is on a call",
		});

		expect(took.went).toMatchObject({
			gone: [],
			notTaken: "the person is on a call",
		});
		expect(lies(at.keep.at)).toBe("there");
		expect(lies(other)).toBe("there");
	});

	it("takes each of them where nothing keeps it", async () => {
		const { at, other, now } = await twoNamed();

		const took = await passAt(at, now);

		expect(took.went.gone).toMatchObject([{ at: at.keep.at }, { at: other }]);
		expect(readdirSync(at.kept)).toEqual([]);
	});
});

describe("a machine that has kept nothing", () => {
	it("says none stood, and makes no folder", async () => {
		const at = await keptAside();
		const kept = join(at.kept, "never-made");

		const passed = await passAt(at, NOW, { kept });

		expect(passed.went).toEqual({
			stand: 0,
			named: [],
			waiting: 0,
			gone: [],
			stayed: [],
		});
		expect(lies(kept)).toBe("gone");
	});

	it("says why where the place for keeps can't be listed, and never throws", async () => {
		const at = await keptAside();
		const file = join(at.kept, "a-file");
		writeFileSync(file, "");

		const passed = await passAt(at, NOW, { kept: file });

		expect(passed.went.stayed).toMatchObject([{ at: file }]);
		expect(passed.went.stayed[0]?.why).toContain(
			"the keeps there couldn't be listed (ENOTDIR",
		);
	});
});
