/**
 * A pain met five times in a day on a machine is sore, and one session
 * is told of it: the one whose call makes it so. What that session
 * then does, put it or end with nothing put, is kept in the pain's
 * mark, and decides who is told next. Sessions that meet the pain in
 * the same moment never both get one telling, and none writes over
 * what another kept.
 *
 * A program's own pain has no session in it: the program says it, the
 * fifth alike in a day leaves a mark that names nobody told, and the
 * next session to look is told in a meeting session's place. The
 * seeded program is a machine's update whose first copy failed, which
 * a standing watcher read off one laptop for a week of December 2026.
 */

import { rmSync, writeFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
	keepPain,
	type Pain,
	painsFile,
} from "../../../../lib/internal/pain/kept.ts";
import { signOf } from "../../../../lib/internal/pain/met.ts";
import {
	countPain,
	countProgramPain,
	markKept,
	PROGRAM_LINES_AN_HOUR,
	PROGRAM_SORE_A_DAY,
	PUT_WITHIN_MS,
	painPut,
	programPainFor,
	SAID_FOR_MS,
	SORE_AFTER,
	soreMark,
	sorenessOf,
	TOLD_AT_MOST,
	tellingBack,
} from "../../../../lib/internal/pain/sore.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import {
	BODY_SIGN,
	BODY_WORDS,
	COPY_PROGRAM,
	COPY_SIGN,
	COPY_WORDS,
	copyFailed,
	HOUR,
	NOON,
	pain,
	painsIn,
	saidBy,
} from "./support/seeded.ts";

const folder = scratchFolder("pain-sore-");

/** Four of the seeded pain kept in three sessions, so the next makes it sore. */
async function nearlySore(): Promise<void> {
	for (const [hoursAgo, session] of [
		[5, "session-a"],
		[4, "session-b"],
		[3, "session-b"],
		[2, "session-c"],
	] as const) {
		await keepPain(folder(), pain(hoursAgo, { session }));
	}
}

/** The seeded pain met `minutes` after noon by `session`. */
const later = (minutes: number, session: string): Pain =>
	pain(-minutes / 60, { session });

/** The seeded program's pain said five times, the last at noon. */
async function programSore() {
	for (const hoursAgo of [4, 3, 2, 1]) {
		await countProgramPain(folder(), copyFailed(hoursAgo));
	}
	return countProgramPain(folder(), copyFailed(0));
}

/** How many of `sessions`, meeting the pain together at `minutes`, are told. */
async function toldOf(
	minutes: number,
	sessions: readonly string[],
): Promise<number> {
	const told = await Promise.all(
		sessions.map((session) =>
			countPain(folder(), later(minutes, session), true),
		),
	);
	return told.filter((sore) => sore !== undefined).length;
}

describe("whether a pain is sore", () => {
	it("takes five of one signature in a day as sore, whoever met them", () => {
		const rows = [
			pain(5),
			pain(4, { session: "session-b" }),
			pain(3, { session: "session-b" }),
			pain(2, { session: "session-c" }),
			pain(0),
		];

		expect(SORE_AFTER).toBe(5);
		expect(sorenessOf(rows, BODY_SIGN, NOON)).toEqual({
			sign: BODY_SIGN,
			kind: "refused",
			tool: "review_offer",
			words: BODY_WORDS,
			met: 5,
			sessions: 3,
			since: rows[0]?.at,
			lines: rows,
		});
	});

	it("takes fewer as none", () => {
		expect(
			sorenessOf([pain(3), pain(2), pain(1), pain(0)], BODY_SIGN, NOON),
		).toBeUndefined();
	});

	it("counts only its own signature, and only the last day", () => {
		const other = pain(1, { sign: "pain-0000000000" });
		const rows = [pain(30), pain(4), pain(3), pain(2), other, pain(0)];

		expect(sorenessOf(rows, BODY_SIGN, NOON)).toBeUndefined();
	});

	it("carries the newest eight of the lines behind it", () => {
		const rows = Array.from({ length: 11 }, (_, at) => pain(11 - at));

		expect(sorenessOf(rows, BODY_SIGN, NOON)?.lines).toEqual(rows.slice(3));
	});
});

describe("who is told of a sore pain", () => {
	it("tells the session whose call makes it sore, and keeps a mark", async () => {
		await nearlySore();

		const sore = await countPain(folder(), pain(0), true);

		expect(sore).toMatchObject({ sign: BODY_SIGN, met: 5, sessions: 3 });
		expect(await markKept(folder(), BODY_SIGN)).toEqual({
			sign: BODY_SIGN,
			kind: "refused",
			tool: "review_offer",
			words: BODY_WORDS,
			since: "2026-12-16T07:00:00.000Z",
			soreAt: "2026-12-16T12:00:00.000Z",
			met: 5,
			sessions: 3,
			told: [{ at: "2026-12-16T12:00:00.000Z", session: "session-a" }],
		});
	});

	it("tells nobody before the pain is sore", async () => {
		await keepPain(folder(), pain(2));

		expect(await countPain(folder(), pain(0), true)).toBeUndefined();
		expect(await markKept(folder(), BODY_SIGN)).toBeUndefined();
	});

	it("tells no second session while the first has its time to put it", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);

		expect(
			await countPain(folder(), later(10, "session-d"), true),
		).toBeUndefined();
	});

	it("leaves a pain for a session that can put it", async () => {
		await nearlySore();

		expect(await countPain(folder(), pain(0), false)).toBeUndefined();
		expect(await markKept(folder(), BODY_SIGN)).toBeUndefined();
		expect(
			await countPain(folder(), later(1, "session-d"), true),
		).toMatchObject({ met: 6 });
	});

	it("tells one session of many that meet it in the same moment", async () => {
		await nearlySore();
		for (const session of ["session-d", "session-e"]) {
			await keepPain(folder(), pain(0, { session }));
		}

		expect(await toldOf(0, ["session-f", "session-g", "session-h"])).toBe(1);
		expect((await markKept(folder(), BODY_SIGN))?.told).toHaveLength(1);
	});

	it("tells one of many that meet a pain given back in the same moment", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		await tellingBack(folder(), BODY_SIGN, "session-a");

		expect(await toldOf(5, ["session-f", "session-g", "session-h"])).toBe(1);
		expect((await markKept(folder(), BODY_SIGN))?.told).toHaveLength(2);
	});

	it("tells one of many that meet a pain together once its mark's week is out", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		const week = SAID_FOR_MS / HOUR;
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(folder(), pain(hoursAgo - week, { session: "session-x" }));
		}

		expect(
			await toldOf(week * 60, ["session-f", "session-g", "session-h"]),
		).toBe(1);
		expect((await markKept(folder(), BODY_SIGN))?.told).toHaveLength(1);
	});

	it("tells a session of a pain once while its mark lasts", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		await tellingBack(folder(), BODY_SIGN, "session-a");

		expect(
			await countPain(folder(), later(5, "session-a"), true),
		).toBeUndefined();
		expect(
			await countPain(folder(), later(45, "session-a"), true),
		).toBeUndefined();
		expect(
			await countPain(folder(), later(46, "session-d"), true),
		).toBeDefined();
	});
});

describe("what a told session does with it", () => {
	it("keeps the send that put it, and says no more of the pain", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		const put = {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: ["PPXNM0"],
		};

		expect(
			await painPut(folder(), BODY_SIGN, put),
			"whether a mark now says it was put",
		).toBe(true);

		expect((await markKept(folder(), BODY_SIGN))?.put).toEqual(put);
		// Still sore, and past the told session's time: only the put is left.
		expect(
			await countPain(
				folder(),
				later(PUT_WITHIN_MS / 60_000 + 1, "session-d"),
				true,
			),
		).toBeUndefined();
	});

	it("keeps a put that lands as another session is told", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		const put = {
			at: "2026-12-16T12:40:00.000Z",
			session: "session-a",
			to: ["PPXNM0"],
		};

		await Promise.all([
			painPut(folder(), BODY_SIGN, put),
			countPain(folder(), later(40, "session-d"), true),
			countPain(folder(), later(40, "session-e"), true),
		]);

		expect((await markKept(folder(), BODY_SIGN))?.put).toEqual(put);
	});

	it("keeps the first send where the pain is put twice", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		const first = {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: [],
		};
		await painPut(folder(), BODY_SIGN, first);

		await painPut(folder(), BODY_SIGN, {
			...first,
			at: "2026-12-16T13:00:00Z",
		});

		expect((await markKept(folder(), BODY_SIGN))?.put).toEqual(first);
	});

	it("keeps a put by a session told before the one told last", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		await tellingBack(folder(), BODY_SIGN, "session-a");
		await countPain(folder(), later(40, "session-d"), true);
		expect(
			(await markKept(folder(), BODY_SIGN))?.told.map((one) => one.session),
			"the sessions the mark told, in order",
		).toEqual(["session-a", "session-d"]);
		const put = {
			at: "2026-12-16T12:50:00.000Z",
			session: "session-a",
			to: ["PPXNM0"],
		};

		expect(
			await painPut(folder(), BODY_SIGN, put),
			"whether the first told session's send is kept as the put",
		).toBe(true);
		expect((await markKept(folder(), BODY_SIGN))?.put, "the put kept").toEqual(
			put,
		);
	});

	it("keeps nothing of a send by a session the pain was never told to", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);

		expect(
			await painPut(folder(), BODY_SIGN, {
				at: "2026-12-16T12:02:00.000Z",
				session: "session-z",
				to: ["PPXNM0"],
			}),
			"whether a mark says a session talking of the pain put it",
		).toBe(false);

		expect(
			(await markKept(folder(), BODY_SIGN))?.put,
			"the put the mark keeps",
		).toBeUndefined();
	});

	it("keeps nothing of a send that names a pain never found sore", async () => {
		const put = { at: "2026-12-16T12:02:00.000Z", session: "a", to: [] };

		expect(
			await painPut(folder(), BODY_SIGN, put),
			"whether a mark says it was put",
		).toBe(false);
		expect(
			await painPut(folder(), "../elsewhere", put),
			"whether a mark says a signature that is none was put",
		).toBe(false);
	});

	it("tells the next session to meet a pain its session gave back", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);

		await tellingBack(folder(), BODY_SIGN, "session-a");

		expect(
			await countPain(folder(), later(5, "session-d"), true),
		).toMatchObject({ met: 6 });
		expect((await markKept(folder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "session-a", back: true },
			{ at: "2026-12-16T12:05:00.000Z", session: "session-d" },
		]);
	});

	it("unmakes a telling its session never read, which uses none of the three", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);

		await tellingBack(folder(), BODY_SIGN, "session-a", "unread");

		expect((await markKept(folder(), BODY_SIGN))?.told).toEqual([]);
		expect(
			await countPain(folder(), later(5, "session-a"), true),
		).toMatchObject({ met: 6 });
	});

	it("takes nothing back for a session that was not the one told", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);

		await tellingBack(folder(), BODY_SIGN, "session-z");

		expect((await markKept(folder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "session-a" },
		]);
	});

	it("tells the next once a told session's time to put it runs out", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		const minutes = PUT_WITHIN_MS / 60_000;

		expect(
			await countPain(folder(), later(minutes - 1, "session-d"), true),
		).toBeUndefined();
		expect(
			await countPain(folder(), later(minutes, "session-e"), true),
		).toBeDefined();
	});

	it("leaves a pain three sessions were told of and none put", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		await tellingBack(folder(), BODY_SIGN, "session-a");
		await countPain(folder(), later(5, "session-d"), true);
		await tellingBack(folder(), BODY_SIGN, "session-d");
		await countPain(folder(), later(10, "session-e"), true);
		await tellingBack(folder(), BODY_SIGN, "session-e");

		expect(TOLD_AT_MOST).toBe(3);
		expect(
			await countPain(folder(), later(15, "session-f"), true),
		).toBeUndefined();
		expect((await markKept(folder(), BODY_SIGN))?.told).toHaveLength(3);
	});

	it("finds a pain afresh that is still sore once its mark's week is out", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		await painPut(folder(), BODY_SIGN, {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: ["PPXNM0"],
		});
		const week = SAID_FOR_MS / HOUR;
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(folder(), pain(hoursAgo - week, { session: "session-x" }));
		}

		const sore = await countPain(
			folder(),
			pain(-week, { session: "session-y" }),
			true,
		);

		expect(sore).toMatchObject({ met: 5, sessions: 2 });
		expect(await markKept(folder(), BODY_SIGN)).toMatchObject({
			soreAt: "2026-12-23T12:00:00.000Z",
			told: [{ at: "2026-12-23T12:00:00.000Z", session: "session-y" }],
		});
		expect((await markKept(folder(), BODY_SIGN))?.put).toBeUndefined();
	});

	it("writes a finding over a file there that reads as no mark", async () => {
		await nearlySore();
		for (const none of ["", "half a ma"]) {
			writeFileSync(soreMark(folder(), BODY_SIGN), none);
			expect(await markKept(folder(), BODY_SIGN), none).toBeUndefined();
		}

		expect(await countPain(folder(), pain(0), true)).toMatchObject({ met: 5 });
		expect((await markKept(folder(), BODY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:00:00.000Z", session: "session-a" },
		]);
	});
});

describe("a pain a program says of itself", () => {
	it("is sore at the fifth alike in a day, with no session told", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			expect(
				await countProgramPain(folder(), copyFailed(hoursAgo)),
				`the saying ${hoursAgo} hours before noon`,
			).toEqual({ kept: true });
		}

		expect(await countProgramPain(folder(), copyFailed(0))).toMatchObject({
			kept: true,
			sore: {
				sign: COPY_SIGN,
				tool: COPY_PROGRAM,
				met: 5,
				sessions: 0,
				program: true,
				fresh: true,
			},
		});
		expect(await markKept(folder(), COPY_SIGN)).toEqual({
			sign: COPY_SIGN,
			kind: "failed",
			tool: COPY_PROGRAM,
			words: COPY_WORDS,
			since: "2026-12-16T08:00:00.000Z",
			soreAt: "2026-12-16T12:00:00.000Z",
			met: 5,
			sessions: 0,
			told: [],
			program: true,
		});
	});

	it("is sore at its one line where its program counted it to its own bar", async () => {
		expect(
			await countProgramPain(folder(), copyFailed(0), true),
			"what became of the one line",
		).toMatchObject({
			kept: true,
			sore: { sign: COPY_SIGN, met: 1, program: true, counted: true },
		});

		expect(await markKept(folder(), COPY_SIGN)).toMatchObject({
			met: 1,
			told: [],
			program: true,
			counted: true,
		});
		expect(
			await programPainFor(folder(), "session-a", NOON),
			"what the next session to look is told of",
		).toMatchObject({ sign: COPY_SIGN, met: 1, counted: true });
	});

	it("is marked once where its program says it counted a second time", async () => {
		await countProgramPain(folder(), copyFailed(0), true);

		expect(
			await countProgramPain(folder(), copyFailed(-1), true),
			"what became of the second line",
		).toEqual({ kept: true });
		expect(await markKept(folder(), COPY_SIGN)).toMatchObject({
			soreAt: "2026-12-16T12:00:00.000Z",
			stillAt: "2026-12-16T13:00:00.000Z",
			told: [],
			counted: true,
		});
	});

	it("is told at its next day's line where nobody looked on its first", async () => {
		await countProgramPain(folder(), copyFailed(0), true);
		await countProgramPain(folder(), copyFailed(-25), true);

		expect(
			await programPainFor(folder(), "session-b", NOON + 30 * HOUR),
			"what a session looking on the second day is told of",
		).toMatchObject({ sign: COPY_SIGN, met: 1, counted: true });
	});

	it("is said as counted from the line its program comes to count it at", async () => {
		await programSore();

		await countProgramPain(folder(), copyFailed(-1), true);

		expect(
			(await markKept(folder(), COPY_SIGN))?.counted,
			"whether the living mark now says its program counted it",
		).toBe(true);
	});

	it("is found sore once while its mark lasts, and the mark told it is sore still", async () => {
		await programSore();

		expect(await countProgramPain(folder(), copyFailed(-1))).toEqual({
			kept: true,
		});
		expect(painsIn(folder())).toHaveLength(6);
		expect(await markKept(folder(), COPY_SIGN)).toMatchObject({
			soreAt: "2026-12-16T12:00:00.000Z",
			stillAt: "2026-12-16T13:00:00.000Z",
			met: 6,
		});
	});

	it("is found sore by one of two sayings that make it so together", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await countProgramPain(folder(), copyFailed(hoursAgo));
		}

		const said = await Promise.all([
			countProgramPain(folder(), copyFailed(0)),
			countProgramPain(folder(), copyFailed(0)),
		]);

		expect(said.map((one) => one.kept)).toEqual([true, true]);
		expect(said.filter((one) => one.sore !== undefined)).toHaveLength(1);
	});

	it("takes no line at the program's door that a session is named in", async () => {
		expect(
			await countProgramPain(folder(), pain(0, { session: "session-a" })),
		).toEqual({ kept: false });
		expect(painsIn(folder())).toEqual([]);
	});

	it("keeps thirty lines an hour of all the machine's programs, and no more", async () => {
		for (let said = PROGRAM_LINES_AN_HOUR; said > 0; said--) {
			await countProgramPain(folder(), saidBy(`unit-${said % 7}`, said / 100));
		}

		expect(await countProgramPain(folder(), copyFailed(0))).toEqual({
			kept: false,
			paced: true,
		});
		expect(painsIn(folder())).toHaveLength(PROGRAM_LINES_AN_HOUR);
		expect(
			await countProgramPain(folder(), copyFailed(-1)),
			"a line said once the hour has passed",
		).toMatchObject({ kept: true });
	});

	it("marks three programs' pains sore in a day, and keeps a fourth unmarked", async () => {
		const sore = async (named: string) => {
			let said = await countProgramPain(folder(), saidBy(named, 6));
			for (const hoursAgo of [5, 4, 3, 2]) {
				said = await countProgramPain(folder(), saidBy(named, hoursAgo));
			}
			return said;
		};
		for (const named of ["unit-a", "unit-b", "unit-c"]) {
			expect((await sore(named)).sore, named).toBeDefined();
		}

		expect(await sore("unit-d")).toEqual({ kept: true, unmarked: true });
		expect(await markKept(folder(), saidBy("unit-d", 0).sign)).toBeUndefined();
		expect(
			await countProgramPain(folder(), saidBy("unit-e", 0), true),
			"a fifth program's one line, counted to its own bar",
		).toEqual({ kept: true, unmarked: true });
		expect(
			await markKept(folder(), saidBy("unit-e", 0).sign),
			"the mark of the counted line the day turned away",
		).toBeUndefined();
		expect(PROGRAM_SORE_A_DAY).toBe(3);
	});

	it("counts no line of a program toward a tool's pain of the same words", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await countProgramPain(folder(), copyFailed(hoursAgo));
		}

		const met = pain(0, {
			kind: "failed",
			tool: "machine-update",
			words: COPY_WORDS,
			sign: signOf("failed", "machine-update", COPY_WORDS),
		});

		expect(await countPain(folder(), met, true)).toBeUndefined();
	});

	it("is told to the next session that looks, and to no other meanwhile", async () => {
		await programSore();

		expect(
			await programPainFor(folder(), "session-b", NOON + 60_000),
		).toMatchObject({ sign: COPY_SIGN, met: 5, program: true });
		expect(
			await programPainFor(folder(), "session-c", NOON + 2 * 60_000),
			"what a second session is told while the first has its time",
		).toBeUndefined();
		expect((await markKept(folder(), COPY_SIGN))?.told).toEqual([
			{ at: "2026-12-16T12:01:00.000Z", session: "session-b" },
		]);
	});

	it("is told to one of the sessions that look in the same moment", async () => {
		await programSore();

		const told = await Promise.all(
			["session-b", "session-c", "session-d"].map((session) =>
				programPainFor(folder(), session, NOON + 60_000),
			),
		);

		expect(told.filter((sore) => sore !== undefined)).toHaveLength(1);
	});

	it("is told to another once the first gave it back, and to none once put", async () => {
		await programSore();
		await programPainFor(folder(), "session-b", NOON + 60_000);
		await tellingBack(folder(), COPY_SIGN, "session-b");

		expect(
			await programPainFor(folder(), "session-c", NOON + 2 * 60_000),
		).toMatchObject({ sign: COPY_SIGN });
		await painPut(folder(), COPY_SIGN, {
			at: "2026-12-16T12:03:00.000Z",
			session: "session-c",
			to: ["PPXNM0"],
		});
		expect(
			await programPainFor(folder(), "session-d", NOON + 4 * 60_000),
			"what a session is told of a pain already put",
		).toBeUndefined();
	});

	it("is told to nobody once its program has not said it sore for a day", async () => {
		await programSore();

		expect(
			await programPainFor(folder(), "session-b", NOON + 24 * HOUR),
			"what a session is told a day after the program last said it",
		).toBeUndefined();
		expect((await markKept(folder(), COPY_SIGN))?.told).toEqual([]);
	});

	it("is told for as long as its program goes on saying it sore", async () => {
		await programSore();
		await countProgramPain(folder(), copyFailed(-20));

		expect(
			await programPainFor(folder(), "session-b", NOON + 30 * HOUR),
		).toMatchObject({ sign: COPY_SIGN, met: 6, sessions: 0 });
	});

	it("is told by its mark alone, though its lines have left the file", async () => {
		await programSore();
		rmSync(painsFile(folder()));

		expect(
			await programPainFor(folder(), "session-b", NOON + 60_000),
		).toMatchObject({ sign: COPY_SIGN, met: 5, lines: [] });
	});

	it("takes away at a look a mark found sore a fortnight before", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);

		await programPainFor(folder(), "session-z", NOON + 2 * SAID_FOR_MS - 1);
		expect(
			await markKept(folder(), BODY_SIGN),
			"the mark a moment short of a fortnight",
		).toBeDefined();

		await programPainFor(folder(), "session-z", NOON + 2 * SAID_FOR_MS);
		expect(await markKept(folder(), BODY_SIGN)).toBeUndefined();
	});

	it("leaves a session's own sore pain to the sessions that meet it", async () => {
		await nearlySore();
		await countPain(folder(), pain(0), true);
		await tellingBack(folder(), BODY_SIGN, "session-a");

		expect(
			await programPainFor(folder(), "session-z", NOON + 60_000),
		).toBeUndefined();
	});

	it("says a session's pain found afresh as fresh, and one told again as not", async () => {
		await nearlySore();

		expect(await countPain(folder(), pain(0), true)).toMatchObject({
			fresh: true,
		});
		await tellingBack(folder(), BODY_SIGN, "session-a");
		expect(
			(await countPain(folder(), later(5, "session-d"), true))?.fresh,
			"whether a pain told a second session is fresh",
		).toBeUndefined();
	});
});
