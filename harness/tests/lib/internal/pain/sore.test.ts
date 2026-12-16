/**
 * A pain met five times in a day on a machine is sore, and one session
 * is told of it: the one whose call makes it so. What that session
 * then does, put it or end with nothing put, is kept in the pain's
 * mark, and decides who is told next. Sessions that meet the pain in
 * the same moment never both get one telling, and none writes over
 * what another kept.
 */

import { writeFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { keepPain, type Pain } from "../../../../lib/internal/pain/kept.ts";
import {
	countPain,
	markKept,
	PUT_WITHIN_MS,
	painPut,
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
	HOUR,
	NOON,
	pain,
} from "../../../support/pain-scratch.ts";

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
		const first = { at: "2026-12-16T12:02:00.000Z", session: "a", to: [] };
		await painPut(folder(), BODY_SIGN, first);

		await painPut(folder(), BODY_SIGN, {
			...first,
			at: "2026-12-16T13:00:00Z",
		});

		expect((await markKept(folder(), BODY_SIGN))?.put).toEqual(first);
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
