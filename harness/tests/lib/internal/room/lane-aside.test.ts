/**
 * An ended session's folder set aside whole with its note: listed as
 * waiting until its quiet days have passed and never by its own age,
 * taken only by its note, its days begun again where something stands
 * in it, and given back to where the note says it stood for a living
 * session that asks. And the work its repositories hold that no
 * remote has, kept before it goes: where it is kept written in its
 * note and its hypha's Journey, and the folder kept aside, said with
 * why and its bytes, where it can't be.
 */

import {
	mkdirSync,
	readdirSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type AsideGoing,
	asideGoes,
	asideKept,
	asidesRead,
	givenBack,
	type LaneNote,
	noteAt,
	noteRead,
	QUIET_FOR_MS,
	quietAgain,
	quietDayCounted,
	setAside,
	WENT_NOTE,
} from "../../../../lib/internal/room/lane-aside.ts";
import { KEPT_FOR_MS } from "../../../../lib/internal/room/lane-aside-keep.ts";
import { folder, lies, removeAll } from "../carry/support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const NAME = "abc123-1205082752-3b885b54";
const SESSION = "01a24551-25de-7528-af05-ab00eba482f1";
const ASKER = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const MOVED = Date.parse("2026-12-18T12:00:00Z");
const DAY = 24 * 60 * 60 * 1000;

/** A room with one ended session's folder set aside at MOVED, and its hypha's record. */
function room() {
	const root = folder(made, "room");
	const trees = join(root, "trees");
	const stood = join(trees, NAME);
	mkdirSync(stood, { recursive: true });
	writeFileSync(join(stood, "build.bin"), "more than a capture keeps\n");
	const place = join(trees, ".pi-work", ".lanes-aside");
	const record = join(folder(made, "quests"), "QEST-20261205-ABC123");
	mkdirSync(record);
	writeFileSync(join(record, "README.md"), "# A hypha\n");
	const note: LaneNote = {
		stood,
		machine: "kestrel",
		session: SESSION,
		whose: "its hypha has ended",
		record,
		why: "more than 400 files lie in it",
		movedAt: new Date(MOVED).toISOString(),
		quietSince: new Date(MOVED).toISOString(),
		quietDays: 7,
		bytes: 4096,
		back: "Ask for it by its name.",
	};
	const set = setAside(stood, place, NAME, note);
	if ("why" in set) throw new Error(set.why);
	return { trees, stood, place, record, note, at: set.at };
}
type Room = ReturnType<typeof room>;

/** The going of the room's folders set aside at `now`, and the lines a Journey took. */
function going(at: Room, now: number, over: Partial<AsideGoing> = {}) {
	const lines: string[] = [];
	const ask: AsideGoing = {
		place: at.place,
		standsIn: async () => undefined,
		work: async () => ({ files: 1, bytes: 27, repositories: 0 }),
		journal: (_record, line) => {
			lines.push(line);
			return true;
		},
		remove: (place, name) =>
			rmSync(join(place, name), { recursive: true, force: true }),
		now: () => now,
		...over,
	};
	return { lines, ask };
}

/** A keep of the room's folder, as keeping its git work answers one: work of two repositories, 512 bytes. */
function keepIn(at: Room) {
	const keep = join(at.trees, ".pi-work", ".lanes-kept", NAME, "a-keep");
	mkdirSync(keep, { recursive: true });
	return {
		at: keep,
		held: 2,
		bytes: 512,
		noneBefore: "2027-01-17T13:00:00.000Z",
	};
}

/** The room's one folder set aside, as a pass at `now` reads it. */
function rowAt(at: Room, now: number) {
	const [row] = asidesRead(at.place, now);
	if (row === undefined) throw new Error("no folder is set aside");
	return row;
}

describe("an ended session's folder set aside whole", () => {
	it("lies whole in the place with a note of where it stood and whose it was", () => {
		const at = room();

		expect(lies(at.stood)).toBe("gone");
		expect(readFileSync(join(at.at, "build.bin"), "utf8")).toBe(
			"more than a capture keeps\n",
		);
		expect(noteRead(noteAt(at.place, NAME))).toEqual(at.note);
	});

	it("is not moved where something lies already at its name there, and leaves no note of its own", () => {
		const at = room();
		mkdirSync(at.stood);

		const set = setAside(at.stood, at.place, NAME, {
			...at.note,
			why: "a second move",
		});

		expect(set).toEqual({
			why: `something lies already at ${at.at}, where it is set aside`,
		});
		expect(lies(at.stood)).toBe("there");
		expect(noteRead(noteAt(at.place, NAME))?.why).toBe(at.note.why);
	});

	it("waits until seven days have passed since it was moved, and is due after", () => {
		const at = room();

		expect(rowAt(at, MOVED + QUIET_FOR_MS - 1).is).toBe("waits");
		expect(rowAt(at, MOVED + QUIET_FOR_MS)).toMatchObject({
			is: "due",
			says: `quiet 7 of the 7 days it goes after, since ${at.note.quietSince}`,
		});
		expect(QUIET_FOR_MS).toBe(7 * DAY);
	});

	it("is never due where no note names it, however old it is", async () => {
		const at = room();
		rmSync(noteAt(at.place, NAME));
		const long = new Date("2020-01-01T00:00:00Z");
		utimesSync(at.at, long, long);
		const { ask } = going(at, MOVED + 400 * DAY);

		const row = rowAt(at, MOVED + 400 * DAY);
		const went = await asideGoes(ask, { ...row, is: "due" });

		expect(row.is).toBe("unnoted");
		expect(went).toMatchObject({ went: false });
		expect(lies(at.at)).toBe("there");
	});

	it("is never due by a note that says it stood under another name", () => {
		const at = room();
		writeFileSync(
			noteAt(at.place, NAME),
			JSON.stringify({ ...at.note, stood: join(at.trees, "another") }),
		);

		expect(rowAt(at, MOVED + 400 * DAY).is).toBe("unnoted");
	});
});

describe("a folder set aside that a pass comes to take", () => {
	it("goes whole once its quiet days have passed, the line that it goes written in its hypha's Journey first", async () => {
		const at = room();
		const now = MOVED + QUIET_FOR_MS;
		const seen: string[] = [];
		const { ask, lines } = going(at, now, {
			journal: (record, line) => {
				seen.push(`${record} ${lies(at.at)}`);
				lines.push(line);
				return true;
			},
		});

		const went = await asideGoes(ask, rowAt(at, now));

		expect(went).toMatchObject({ went: true });
		expect(
			readdirSync(at.place).filter((name) => name.startsWith("abc")),
		).toEqual([]);
		expect(seen).toEqual([`${at.record} there`]);
		expect(lines[0]).toContain(`The folder ${at.stood} on kestrel`);
		expect(lines[0]).toContain(
			"No repository lies in it. Outside any repository it holds 27 bytes in files numbering 1, which go unkept. Nothing else of it is kept.",
		);
	});

	it("goes only after the work its repositories hold is kept afresh: the keep said in its hypha's Journey before the line that it goes, and told when its folder went", async () => {
		const at = room();
		const now = MOVED + QUIET_FOR_MS;
		const keep = keepIn(at);
		const asked: string[] = [];
		const { ask, lines } = going(at, now, {
			work: async (folder, note) => {
				asked.push(`${folder} ${note.stood} ${lies(at.at)}`);
				return { files: 1, bytes: 27, repositories: 3, keep };
			},
		});
		const thirty = new Date(now + KEPT_FOR_MS).toISOString();

		const first = await asideGoes(ask, rowAt(at, now));
		const stood = lies(at.at);
		const went = await asideGoes(ask, rowAt(at, now));

		// The keep its note first names is written as it comes to go, so
		// it stays that pass: its line stands a pass before it goes.
		expect(first).toEqual({
			went: false,
			came: `its git work is kept whole at ${keep.at}, 512 bytes; that keep was written now, unlike any before, so it goes at a pass after this one`,
		});
		expect(stood).toBe("there");
		expect(went).toEqual({
			went: true,
			came: `gone: quiet 7 of the 7 days it goes after, since ${at.note.quietSince}, and nobody asked for it back; its git work is kept at ${keep.at}, which nothing takes before ${thirty}`,
		});
		const asking = `${at.at} ${at.stood} there`;
		expect(asked).toEqual([asking, asking]);
		expect(lies(at.at)).toBe("gone");
		expect(lines).toHaveLength(2);
		expect(lines[0]).toContain(
			`is kept whole at ${keep.at} and read back: 2 of its 3 repositories held work no remote has`,
		);
		expect(lines[1]).toContain(
			`Every repository in it was asked, 3 in all: 2 held work no remote has, which is kept whole and read back at ${keep.at}, 512 bytes that nothing takes before ${thirty}. Outside any repository`,
		);
		expect(JSON.parse(readFileSync(join(keep.at, WENT_NOTE), "utf8"))).toEqual({
			folder: at.at,
			went: new Date(now).toISOString(),
			noneBefore: thirty,
			// Where its hypha's record is kept, for the line that the keep goes.
			record: at.record,
		});
	});

	it("stays whole, said with why and its bytes, where the work its repositories hold can't be kept, and no line says it goes", async () => {
		const at = room();
		const now = MOVED + QUIET_FOR_MS;
		const why =
			"the repository at clone couldn't be asked for a stash (fatal: bad object)";
		const { ask, lines } = going(at, now, { work: async () => why });

		const went = await asideGoes(ask, rowAt(at, now));

		expect(went).toEqual({
			went: false,
			came: `kept aside: its git work isn't kept: ${why}; it holds 4096 bytes`,
		});
		expect(lies(at.at)).toBe("there");
		expect(lines).toEqual([]);
	});

	it("stays where its note says its days haven't passed, whatever the pass read before", async () => {
		const at = room();
		const now = MOVED + QUIET_FOR_MS - 1;
		const { ask, lines } = going(at, now);

		const went = await asideGoes(ask, { ...rowAt(at, now), is: "due" });

		expect(went).toMatchObject({ went: false });
		expect(lies(at.at)).toBe("there");
		expect(lines).toEqual([]);
	});

	it("stays where something stands in it, and its quiet days begin again", async () => {
		const at = room();
		const now = MOVED + QUIET_FOR_MS;
		const { ask } = going(at, now, {
			standsIn: async () => "a process stands in it",
		});

		const went = await asideGoes(ask, rowAt(at, now));

		expect(went).toEqual({
			went: false,
			came: "kept aside: a process stands in it, so its quiet days begin again",
		});
		expect(lies(at.at)).toBe("there");
		expect(rowAt(at, now + QUIET_FOR_MS)).toMatchObject({
			is: "waits",
			says: expect.stringContaining("quiet 0 of the 7 days it goes after"),
		});
	});

	it("stays where who stands in it can't be asked", async () => {
		const at = room();
		const now = MOVED + QUIET_FOR_MS;
		const { ask } = going(at, now, {
			standsIn: async () => {
				throw new Error("the records wouldn't open");
			},
		});

		expect(await asideGoes(ask, rowAt(at, now))).toEqual({
			went: false,
			came: "kept aside: the records wouldn't open",
		});
		expect(lies(at.at)).toBe("there");
	});

	it("stays where its hypha's Journey doesn't take the line that it goes, its keep not told that it went", async () => {
		const at = room();
		const now = MOVED + QUIET_FOR_MS;
		const keep = keepIn(at);
		const work = async () => ({ files: 1, bytes: 27, repositories: 3, keep });
		await asideGoes(going(at, now, { work }).ask, rowAt(at, now));
		const { ask } = going(at, now, { journal: () => false, work });

		const went = await asideGoes(ask, rowAt(at, now));

		expect(lies(join(keep.at, WENT_NOTE))).toBe("gone");
		expect(went).toEqual({
			went: false,
			came: "kept aside: its hypha's Journey didn't take the line that it goes",
		});
		expect(lies(at.at)).toBe("there");
		expect(noteRead(noteAt(at.place, NAME))).toMatchObject(at.note);
	});
});

describe("the git work of a folder set aside, kept by a pass", () => {
	const now = MOVED + 3_600_000;

	it("is said in its note and in its hypha's Journey where a keep was made, the folder left where it lies", async () => {
		const at = room();
		const keep = keepIn(at);
		const { ask, lines } = going(at, now, {
			work: async () => ({ files: 1, bytes: 27, repositories: 3, keep }),
		});

		const kept = await asideKept(ask, rowAt(at, now));

		const noted = { on: new Date(now).toISOString(), repositories: 3, ...keep };
		expect(kept).toMatchObject({
			fresh: true,
			work: { keep },
			row: {
				note: { kept: noted },
				came: `its git work is kept whole at ${keep.at}, 512 bytes`,
			},
		});
		expect(noteRead(noteAt(at.place, NAME))).toEqual({
			...at.note,
			kept: noted,
		});
		expect(lines).toEqual([
			`The git work in the folder ${at.stood} on kestrel, which a spawn made for session ${SESSION} and this machine's sweep set aside whole at ${at.at}, is kept whole at ${keep.at} and read back: 2 of its 3 repositories held work no remote has, each one's commits no remote's branch it views holds, of every ref of its own and its stash, as a bundle whose pack git read whole, its uncommitted changes, files never added included, as a patch git read back, and the files a history guard moved aside in it as files, 512 bytes in all. ${join(keep.at, "keep.json")} names each with how it comes back. Nothing takes the keep before ${keep.noneBefore}.`,
		]);
		expect(lies(at.at)).toBe("there");
	});

	it("is said in its note alone where no repository held any", async () => {
		const at = room();
		const { ask, lines } = going(at, now, {
			work: async () => ({ files: 1, bytes: 27, repositories: 3 }),
		});

		const kept = await asideKept(ask, rowAt(at, now));

		expect(kept.fresh).toBeUndefined();
		expect(kept.row.came).toBeUndefined();
		expect(noteRead(noteAt(at.place, NAME))?.kept).toEqual({
			on: new Date(now).toISOString(),
			repositories: 3,
			held: 0,
		});
		expect(lines).toEqual([]);
	});

	it("is said once: a keep its note names already is neither noted nor said again", async () => {
		const at = room();
		const keep = keepIn(at);
		const work = async () => ({ files: 1, bytes: 27, repositories: 3, keep });
		await asideKept(going(at, now, { work }).ask, rowAt(at, now));
		const { ask, lines } = going(at, now + DAY, { work });

		const again = await asideKept(ask, rowAt(at, now + DAY));

		expect(again.fresh).toBeUndefined();
		expect(again.work?.keep).toEqual(keep);
		expect(noteRead(noteAt(at.place, NAME))?.kept?.on).toBe(
			new Date(now).toISOString(),
		);
		expect(lines).toEqual([]);
	});

	it("leaves the note as it was, the row saying why with the folder's bytes, where it can't be kept", async () => {
		const at = room();
		const { ask, lines } = going(at, now, {
			work: async () => {
				throw new Error("the disk wouldn't take the keep");
			},
		});

		const kept = await asideKept(ask, rowAt(at, now));

		expect(kept.work).toBeUndefined();
		expect(kept.row.came).toBe(
			"kept aside: its git work isn't kept: the disk wouldn't take the keep; it holds 4096 bytes",
		);
		expect(noteRead(noteAt(at.place, NAME))).toEqual(at.note);
		expect(lines).toEqual([]);
	});

	it("is read from a note as not kept where the note says work was held and names no keep", () => {
		const at = room();
		const kept = { on: at.note.movedAt, repositories: 3, held: 2 };
		writeFileSync(noteAt(at.place, NAME), JSON.stringify({ ...at.note, kept }));

		expect(noteRead(noteAt(at.place, NAME))).toEqual(at.note);
	});
});

describe("the quiet days of a folder set aside, counted by its machine's passes", () => {
	/** Has the room's note say `days` were counted. */
	function countedIs(at: Room, days: number) {
		writeFileSync(
			noteAt(at.place, NAME),
			JSON.stringify({ ...at.note, quietDays: days }),
		);
	}

	/** The days the room's note counts once a pass at each of `times` found nothing standing in it. */
	const countedAt = (at: Room, times: number[]) =>
		times.map((now) => {
			quietDayCounted(at.place, rowAt(at, now), now);
			return noteRead(noteAt(at.place, NAME))?.quietDays ?? 0;
		});

	it("waits by a note seven days old by the clock with two counted days", () => {
		const at = room();
		countedIs(at, 2);

		expect(rowAt(at, MOVED + QUIET_FOR_MS)).toMatchObject({
			is: "waits",
			says: `quiet 2 of the 7 days it goes after, since ${at.note.quietSince}`,
		});
	});

	it("counts a day once a calendar day, and none on the day it was moved", () => {
		const at = room();
		countedIs(at, 0);

		const counts = countedAt(at, [
			MOVED + 60_000,
			MOVED + DAY,
			MOVED + DAY + 60_000,
			MOVED + 2 * DAY,
		]);

		expect(counts).toEqual([0, 1, 1, 2]);
	});

	it("is due once a pass counts its seventh day", () => {
		const at = room();
		countedIs(at, 6);
		const now = MOVED + QUIET_FOR_MS;

		const row = quietDayCounted(at.place, rowAt(at, now), now);

		expect(row).toMatchObject({ is: "due" });
	});

	it("has its count put back to none where something stands in it, that day counting for none", () => {
		const at = room();
		const now = MOVED + 3 * DAY;

		quietAgain(at.place, rowAt(at, now), now);
		const counts = countedAt(at, [now + 60_000, now + DAY]);

		expect(counts).toEqual([0, 1]);
		expect(noteRead(noteAt(at.place, NAME))).toMatchObject({
			quietSince: new Date(now).toISOString(),
			countedOn: "2026-12-22",
		});
	});
});

describe("a folder set aside that a session asks for back", () => {
	/** The asking for the room's folder by ASKER, who lives unless said. */
	const asking = (at: Room, dead?: string) => {
		const lines: string[] = [];
		const asked: string[] = [];
		return {
			lines,
			asked,
			ask: {
				place: at.place,
				trees: at.trees,
				name: NAME,
				asker: ASKER,
				lives: async () => dead,
				asked: (session: string) => {
					asked.push(`${session} ${lies(at.stood)}`);
				},
				journal: (_record: string, line: string) => {
					lines.push(line);
					return true;
				},
			},
		};
	};

	it("goes back whole to where its note says it stood, for a living session, and its note goes", async () => {
		const at = room();
		const { ask, lines, asked } = asking(at);

		const back = await givenBack(ask);

		expect(back).toMatchObject({ back: at.stood });
		expect(readFileSync(join(at.stood, "build.bin"), "utf8")).toBe(
			"more than a capture keeps\n",
		);
		expect(
			readdirSync(at.place).filter((name) => name.startsWith("abc")),
		).toEqual([]);
		expect(asked).toEqual([`${ASKER} gone`]);
		expect(lines[0]).toContain(`session ${ASKER} asked for it`);
	});

	it("stays aside where the session asking doesn't live", async () => {
		const at = room();
		const { ask, asked } = asking(at, "the node says it ended here");

		const back = await givenBack(ask);

		expect(back).toEqual({
			why: `session ${ASKER} is no living session here (the node says it ended here), and only a living session is given a folder back`,
		});
		expect(lies(at.at)).toBe("there");
		expect(lies(at.stood)).toBe("gone");
		expect(asked).toEqual([]);
	});

	it("stays aside with its note where something lies at its name now", async () => {
		const at = room();
		mkdirSync(at.stood);
		writeFileSync(join(at.stood, "newer.md"), "made since\n");

		const back = await givenBack(asking(at).ask);

		expect(back).toHaveProperty(
			"why",
			expect.stringContaining("something lies at its name now"),
		);
		expect(readdirSync(at.stood)).toEqual(["newer.md"]);
		expect(noteRead(noteAt(at.place, NAME))).toEqual(at.note);
	});

	it("stays aside where no note says where it stood", async () => {
		const at = room();
		rmSync(noteAt(at.place, NAME));

		const back = await givenBack(asking(at).ask);

		expect(back).toHaveProperty(
			"why",
			expect.stringContaining("so where it goes back isn't known"),
		);
		expect(lies(at.at)).toBe("there");
	});
});
