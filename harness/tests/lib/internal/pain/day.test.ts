/**
 * One UTC day of a machine's pains, counted from its file and its
 * marks: what was met, what went sore, and how much of that the
 * session that met it put to the network, in how many minutes.
 */

import { describe, expect, it } from "vitest";
import { painDay } from "../../../../lib/internal/pain/day.ts";
import { keepPain } from "../../../../lib/internal/pain/kept.ts";
import { signOf } from "../../../../lib/internal/pain/met.ts";
import {
	countPain,
	countProgramPain,
	painOwn,
	painPut,
} from "../../../../lib/internal/pain/sore.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import {
	BODY_SIGN,
	BODY_WORDS,
	COPY_SIGN,
	copyFailed,
	pain,
} from "./support/seeded.ts";

const folder = scratchFolder("pain-day-");

const GATEWAY_WORDS = "The search index is not reachable:";
const GATEWAY_SIGN = signOf("failed", "search", GATEWAY_WORDS);

/** The second seeded pain, a tool that failed, met `hoursAgo` before noon. */
const gateway = (hoursAgo: number, session: string) =>
	pain(hoursAgo, {
		kind: "failed",
		tool: "search",
		words: GATEWAY_WORDS,
		sign: GATEWAY_SIGN,
		session,
	});

describe("a day of a machine's pains", () => {
	it("counts what was met, what went sore and what was put", async () => {
		// The day before: read by no count of the 16th.
		await keepPain(folder(), pain(20));
		for (const hoursAgo of [5, 4, 3, 2]) {
			await keepPain(folder(), pain(hoursAgo, { session: "session-b" }));
		}
		await countPain(folder(), pain(0), true);
		await painPut(folder(), BODY_SIGN, {
			at: "2026-12-16T12:03:00.000Z",
			session: "session-a",
			to: ["PPXNM0"],
		});
		for (const hoursAgo of [4, 3.5, 3, 2.5]) {
			await keepPain(folder(), gateway(hoursAgo, "session-c"));
		}
		await countPain(folder(), gateway(1, "session-d"), true);
		await painPut(folder(), GATEWAY_SIGN, {
			at: "2026-12-16T11:10:00.000Z",
			session: "session-d",
			to: ["XL4N3E"],
		});
		// Met once more after it was put: counted, and said to nobody.
		await countPain(folder(), pain(-0.5, { session: "session-b" }), true);

		expect(await painDay(folder(), "2026-12-16")).toEqual({
			day: "2026-12-16",
			met: 11,
			refused: 6,
			failed: 5,
			sessions: 4,
			programs: 0,
			signatures: 2,
			// The most met first.
			kinds: [
				{
					sign: BODY_SIGN,
					kind: "refused",
					tool: "review_offer",
					words: BODY_WORDS,
					met: 6,
					sessions: 2,
				},
				{
					sign: GATEWAY_SIGN,
					kind: "failed",
					tool: "search",
					words: GATEWAY_WORDS,
					met: 5,
					sessions: 2,
				},
			],
			found: [
				{
					sign: GATEWAY_SIGN,
					tool: "search",
					words: GATEWAY_WORDS,
					since: "2026-12-16T08:00:00.000Z",
					soreAt: "2026-12-16T11:00:00.000Z",
					told: 1,
					putAt: "2026-12-16T11:10:00.000Z",
					to: ["XL4N3E"],
					minutes: 3 * 60 + 10,
				},
				{
					sign: BODY_SIGN,
					tool: "review_offer",
					words: BODY_WORDS,
					// The window that made it sore opens the day before.
					since: "2026-12-15T16:00:00.000Z",
					soreAt: "2026-12-16T12:00:00.000Z",
					told: 1,
					putAt: "2026-12-16T12:03:00.000Z",
					to: ["PPXNM0"],
					minutes: 20 * 60 + 3,
				},
			],
			put: 2,
			held: 0,
			heldAlone: 0,
			own: 0,
			// The mean of the two, there being no middle one.
			medianMinutes: (3 * 60 + 10 + 20 * 60 + 3) / 2,
		});
	});

	it("counts a pain found sore on another day in that day alone", async () => {
		for (const hoursAgo of [5, 4, 3, 2])
			await keepPain(folder(), pain(hoursAgo));
		await countPain(folder(), pain(0), true);

		expect((await painDay(folder(), "2026-12-17"))?.found).toEqual([]);
		expect((await painDay(folder(), "2026-12-17"))?.met).toBe(0);
	});

	it("reads a machine that met nothing as a day of nothing", async () => {
		expect(await painDay(folder(), "2026-12-16")).toEqual({
			day: "2026-12-16",
			met: 0,
			refused: 0,
			failed: 0,
			sessions: 0,
			programs: 0,
			signatures: 0,
			kinds: [],
			found: [],
			put: 0,
			held: 0,
			heldAlone: 0,
			own: 0,
		});
	});

	it("counts a pain its told session said was its own doing apart from one put", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(folder(), pain(hoursAgo));
		}
		await countPain(folder(), pain(0), true);
		await painOwn(folder(), BODY_SIGN, {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			why: "A clock of my own",
		});

		expect(await painDay(folder(), "2026-12-16")).toMatchObject({
			found: [
				{
					sign: BODY_SIGN,
					told: 1,
					ownAt: "2026-12-16T12:02:00.000Z",
					why: "A clock of my own",
				},
			],
			put: 0,
			own: 1,
		});

		// The session went on to put it after all: a put outranks the word.
		await painPut(folder(), BODY_SIGN, {
			at: "2026-12-16T12:10:00.000Z",
			session: "session-a",
			to: ["PPXNM0"],
		});

		const day = await painDay(folder(), "2026-12-16");
		expect(day).toMatchObject({ put: 1, own: 0 });
		expect(day?.found[0]?.ownAt, "when a pain put was said its own").toBe(
			undefined,
		);
	});

	it("counts a pain a hypha held already apart from one put, with no minutes", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(folder(), pain(hoursAgo));
		}
		await countPain(folder(), pain(0), true);
		await painPut(folder(), BODY_SIGN, {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: [],
			held: "0AB12C",
			cell: "0CD34E",
		});

		const day = await painDay(folder(), "2026-12-16");
		expect(day, "the day's sums").toMatchObject({
			put: 0,
			held: 1,
			heldAlone: 0,
			own: 0,
		});
		const [found] = day?.found ?? [];
		expect(found, "what became of the pain").toMatchObject({
			sign: BODY_SIGN,
			held: "0AB12C",
			heldAt: "2026-12-16T12:02:00.000Z",
			heldBy: "0CD34E",
		});
		expect(found?.putAt, "when it was put").toBeUndefined();
		expect(found?.to, "whom it was put to").toBeUndefined();
		expect(found?.minutes, "its minutes to a put").toBeUndefined();
		expect(day?.medianMinutes, "the day's median").toBeUndefined();
	});

	it("counts apart a pain held by a hypha no live cell was on, and reads no tag that isn't one", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(folder(), pain(hoursAgo));
		}
		await countPain(folder(), pain(0), true);
		await painPut(folder(), BODY_SIGN, {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: [],
			held: "0AB12C",
			cell: "a cell, as some line said",
		});

		const day = await painDay(folder(), "2026-12-16");
		expect(day, "the day's sums").toMatchObject({ held: 1, heldAlone: 1 });
		expect(day?.found[0]?.heldBy, "the cell on it").toBeUndefined();
	});

	it("reads a mark that names a holding hypha by no tag as neither held nor put", async () => {
		for (const hoursAgo of [4, 3, 2, 1]) {
			await keepPain(folder(), pain(hoursAgo));
		}
		await countPain(folder(), pain(0), true);
		await painPut(folder(), BODY_SIGN, {
			at: "2026-12-16T12:02:00.000Z",
			session: "session-a",
			to: [],
			held: "a hypha",
		});

		const day = await painDay(folder(), "2026-12-16");
		expect(day, "the day's sums").toMatchObject({ put: 0, held: 0 });
		expect(day?.medianMinutes, "the day's median").toBeUndefined();
	});

	it("counts what a program said of itself apart from any session", async () => {
		await keepPain(folder(), pain(1));
		for (const hoursAgo of [4, 3, 2, 1, 0]) {
			await countProgramPain(folder(), copyFailed(hoursAgo));
		}

		expect(await painDay(folder(), "2026-12-16")).toMatchObject({
			met: 6,
			sessions: 1,
			programs: 5,
			kinds: [
				{ sign: COPY_SIGN, met: 5, sessions: 0 },
				{ sign: BODY_SIGN, met: 1, sessions: 1 },
			],
			found: [{ sign: COPY_SIGN, tool: "program:machine-update", told: 0 }],
			put: 0,
		});
	});

	it("answers nothing for a day that names none", async () => {
		expect(await painDay(folder(), "yesterday")).toBeUndefined();
		expect(await painDay(folder(), "2026-13-45")).toBeUndefined();
	});
});
