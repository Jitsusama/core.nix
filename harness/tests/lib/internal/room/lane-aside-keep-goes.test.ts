/**
 * The keeps of folders set aside, taken once past their thirty days:
 * each by the day its folder went, the day it was kept where the
 * folder was given back, or the latest day a keep beside it goes by;
 * named at one pass and taken by a later one, which says what went;
 * never taken while a folder of its name lies aside or where a note
 * fails; a removal that fails said and tried no further; and nothing
 * removed but a keep's own folder. The day a keep stands named has
 * its own file, `lane-aside-keep-named.test.ts`.
 */

import {
	chmodSync,
	cpSync,
	mkdirSync,
	readdirSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { WENT_NOTE } from "../../../../lib/internal/room/lane-aside.ts";
import { KEPT_FOR_MS } from "../../../../lib/internal/room/lane-aside-keep.ts";
import {
	GOES_NOTE,
	keepsSaid,
	NAMED_FOR_MS,
	SEEN_EACH_MS,
} from "../../../../lib/internal/room/lane-aside-keep-goes.ts";
import { folderBytes } from "../../../../lib/internal/room/lane-aside-sums.ts";
import {
	KEEP_NOTE,
	workKept,
} from "../../../../lib/internal/room/lane-aside-work.ts";
import { commit, folder, lies } from "../carry/support/machines.ts";
import { DAY, keepOf, NAME, NOTE, NOW } from "./support/aside.ts";
import {
	BY_WENT,
	folderWent,
	iso,
	type Kept,
	keepsKept,
	markOf,
	namedADay,
	passAt,
} from "./support/keeps-go.ts";

const { made, keptAside } = keepsKept();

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
			`${at.record}: The git work kept at ${at.keep.at}, of the folder ${NOTE.stood} on kestrel, which a spawn made for session ${NOTE.session}, is past the 30 days it is kept for, counted from ${iso(went)}, ${BY_WENT}: this machine's sweep names it now, ${bytes} bytes, and takes it whole at a pass a day or more after this one, once 24 passes of this machine's sweep, each an hour or more after the last, have found it named. Until then ${join(at.keep.at, KEEP_NOTE)} says how each repository in it comes back, and a copy of the keep made elsewhere stays. It holds its repositories' heads by their commits: ${heads.join(", ")}.`,
		]);
		expect(markOf(at.keep.at)).toEqual({
			named: iso(went + KEPT_FOR_MS),
			seen: iso(went + KEPT_FOR_MS),
			hours: 0,
			told: true,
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

	it("is taken whole by the first pass a day after it was named, its line naming its path, its bytes and its heads, and its name's empty folder goes with it", async () => {
		const at = await keptAside();
		folderWent(at, NOW);
		const named = NOW + KEPT_FOR_MS;
		await namedADay(at, named);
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
			`The git work kept at ${at.keep.at}, of the folder ${NOTE.stood} on kestrel, which a spawn made for session ${NOTE.session}, is taken whole now, ${bytes} bytes: it stood past the 30 days it is kept for, counted from ${iso(NOW)}, ${BY_WENT}, a pass of this machine's sweep named it on ${iso(named)}, and it lay there still a day or more after, through 24 passes of this machine's sweep an hour or more apart. It held its repositories' heads by their commits: ${heads.join(", ")}. Nothing of it is kept.`,
		]);
		expect(lies(at.keep.at)).toBe("gone");
		expect(lies(join(at.kept, NAME))).toBe("gone");
		expect(lies(at.kept)).toBe("there");
		expect(keepsSaid(took.went, at.kept)).toBe(
			`1 keeps of their git work stood in ${at.kept} (0 past the 30 days they are kept for named now, which a pass a day or more after this one takes; 0 named before, not yet a day and 24 hourly passes ago; 1 taken now, holding ${bytes} bytes: ${at.keep.at}, ${bytes} bytes, counted from ${iso(NOW)}, ${BY_WENT}, its repositories' heads by their commits: ${heads.join(", ")}; 0 past them that stay)`,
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
		await namedADay(at, NOW + KEPT_FOR_MS);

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
		const named = await namedADay(at, NOW + KEPT_FOR_MS);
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

	it.each([
		[
			"the folder came to lie there",
			(at: Kept) => mkdirSync(at.at, { recursive: true }),
			(at: Kept) => `a folder of its name lies at ${at.at}`,
		],
		[
			"its mark came to say another pass named it",
			(at: Kept) => {
				const named = iso(NOW + KEPT_FOR_MS - SEEN_EACH_MS);
				const mark = { ...markOf(at.keep.at), named };
				writeFileSync(join(at.keep.at, GOES_NOTE), JSON.stringify(mark));
			},
			() =>
				`it is past ${iso(NOW + KEPT_FOR_MS)}, and a pass named it on ${iso(NOW + KEPT_FOR_MS - SEEN_EACH_MS)}`,
		],
		[
			"it came to go by another day, its mark saying that day too",
			(at: Kept) => {
				const went = NOW + SEEN_EACH_MS;
				const goesAfter = iso(went + KEPT_FOR_MS);
				writeFileSync(
					join(at.keep.at, WENT_NOTE),
					JSON.stringify({ went: iso(went), noneBefore: goesAfter }),
				);
				const mark = { ...markOf(at.keep.at), goesAfter };
				writeFileSync(join(at.keep.at, GOES_NOTE), JSON.stringify(mark));
			},
			() =>
				`it is past ${iso(NOW + SEEN_EACH_MS + KEPT_FOR_MS)}, and a pass named it on ${iso(NOW + KEPT_FOR_MS)}`,
		],
	])(
		"is not taken where %s under the very pass that would take it",
		async (_what, changes, says) => {
			const at = await keptAside();
			rmSync(at.at, { recursive: true, force: true });
			await namedADay(at, NOW + KEPT_FOR_MS);

			const took = await passAt(at, NOW + KEPT_FOR_MS + NAMED_FOR_MS, {
				standsDown: async () => {
					changes(at);
					return undefined;
				},
			});

			expect(took.went.gone).toEqual([]);
			expect(took.went.stayed).toEqual([
				{ at: at.keep.at, why: `it changed under the pass: ${says(at)}` },
			]);
			expect(took.lines).toEqual([]);
			expect(lies(join(at.keep.at, "repository-1.bundle"))).toBe("there");
		},
	);
});

describe("a keep left beside a fresher one", () => {
	/**
	 * A second keep of the folder, made eight days on with one commit
	 * more, and the folder gone a day after, as the pass that took it
	 * told the fresher keep, or the older where it answered that one.
	 */
	async function twoKeeps(told: "fresher" | "older" = "fresher") {
		const at = await keptAside();
		await commit(at.clone, "more.txt", "and this\n");
		const later = NOW + 8 * DAY;
		const fresher = keepOf(
			await workKept({ ...at.asking, now: () => later }, at.at, NOTE),
		);
		const went = later + DAY;
		folderWent(at, went, told === "fresher" ? fresher.at : at.keep.at);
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
				by: `the later day the keep beside it at ${fresher.at} goes by`,
			},
			{ at: fresher.at, from: iso(went), by: BY_WENT },
		]);
	});

	it("goes by the older keep's day where the pass that took the folder told the older one: the fresher is not named thirty days from the day it was kept", async () => {
		const { at, fresher, went } = await twoKeeps("older");

		const before = await passAt(at, went + KEPT_FOR_MS - 1);
		const named = await passAt(at, went + KEPT_FOR_MS);

		expect(before.went).toMatchObject({ stand: 2, named: [] });
		expect(named.went.named).toMatchObject([
			{
				at: fresher.at,
				from: iso(went),
				by: `the later day the keep beside it at ${at.keep.at} goes by`,
			},
			{ at: at.keep.at, from: iso(went), by: BY_WENT },
		]);
	});

	it.each(["fresher", "older"] as const)(
		"is taken with the other at one pass, the one by whose day both go last, where the pass that took the folder told the %s one",
		async (told) => {
			const { at, fresher, went } = await twoKeeps(told);
			const [first, last] =
				told === "fresher"
					? [at.keep.at, fresher.at]
					: [fresher.at, at.keep.at];
			await namedADay(at, went + KEPT_FOR_MS);

			const took = await passAt(at, went + KEPT_FOR_MS + NAMED_FOR_MS);

			expect(took.went.stayed).toEqual([]);
			expect(took.went.gone).toMatchObject([{ at: first }, { at: last }]);
			expect(lies(join(at.kept, NAME))).toBe("gone");
		},
	);

	it.each(["fresher", "older"] as const)(
		"stays, as does the other, where the %s one doesn't read: either may go by the other's day",
		async (which) => {
			const { at, fresher, went } = await twoKeeps();
			const [unread, beside] =
				which === "fresher"
					? [fresher.at, at.keep.at]
					: [at.keep.at, fresher.at];
			writeFileSync(join(unread, KEEP_NOTE), "{half a note");

			const passed = await passAt(at, went + 2 * KEPT_FOR_MS);

			const why = (keep: string) =>
				passed.went.stayed.find((one) => one.at === keep)?.why;
			expect(passed.went).toMatchObject({ named: [], gone: [] });
			expect(passed.went.stayed).toHaveLength(2);
			expect(why(unread)).toContain("doesn't read (");
			expect(why(beside)).toContain(
				"a keep beside it, by whose day it may go, doesn't read: ",
			);
		},
	);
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
		const named = await namedADay(at, NOW + KEPT_FOR_MS, { recordOf });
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
		await namedADay(at, NOW + KEPT_FOR_MS);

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
		await namedADay(at, NOW + KEPT_FOR_MS);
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

	it("tries no more where one can't be removed whole, tells its Journey it lies there still, and names what is left of it afresh", async () => {
		const { at, other, now } = await twoNamed();
		chmodSync(join(at.kept, NAME), 0o555);

		const took = await passAt(at, now);
		chmodSync(join(at.kept, NAME), 0o755);
		const untried = lies(join(other, "repository-1.bundle"));
		const again = await passAt(at, now + 1);

		expect(took.went.gone).toEqual([]);
		expect(took.went.notTaken).toBe(
			"a keep couldn't be removed whole, and this pass tries no more",
		);
		expect(took.went.stayed).toMatchObject([{ at: at.keep.at }]);
		const why = took.went.stayed[0]?.why;
		expect(why).toMatch(
			/^it couldn't be removed whole \(.+\), and a pass after this one names what is left of it$/,
		);
		expect(took.lines).toHaveLength(2);
		expect(took.lines[0]).toContain("is taken whole now");
		expect(took.lines[1]).toBe(
			`The git work kept at ${at.keep.at} lies there still, in part or whole: ${why}.`,
		);
		expect(untried).toBe("there");
		expect(again.went.named).toMatchObject([{ at: at.keep.at }]);
	});

	it("says in the pass's line where its Journey, told it went whole, didn't take the line that it lies there still", async () => {
		const { at, now } = await twoNamed();
		chmodSync(join(at.kept, NAME), 0o555);

		const took = await passAt(at, now, {
			journal: (_record, line) => {
				if (line.includes("lies there still")) {
					throw new Error("the hypha is held by another writer");
				}
				return true;
			},
		});
		chmodSync(join(at.kept, NAME), 0o755);

		expect(took.went.stayed[0]?.why).toMatch(
			/^it couldn't be removed whole \(.+\), and a pass after this one names what is left of it, and its hypha's Journey, which says it went whole, didn't take the line that it lies there still \(the hypha is held by another writer\)$/,
		);
	});

	it("judges the rest where the keeps of one folder can't be read, which stay, said with why", async () => {
		const { at, other, now } = await twoNamed();
		chmodSync(join(at.kept, OTHER), 0o000);

		const took = await passAt(at, now);
		chmodSync(join(at.kept, OTHER), 0o755);

		expect(took.went.stand).toBe(2);
		expect(took.went.gone).toMatchObject([{ at: at.keep.at }]);
		expect(took.went.stayed).toMatchObject([{ at: join(at.kept, OTHER) }]);
		expect(took.went.stayed[0]?.why).toContain(
			"the keeps in it couldn't be read (EACCES",
		);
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
