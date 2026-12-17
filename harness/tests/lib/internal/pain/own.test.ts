/**
 * A session told of a sore pain may say it was its own doing and no
 * cell's to mend, as one on a cloud machine did of five calls its own
 * clock cut short on 16 December 2026. The word is kept in the pain's
 * mark, and nothing more is said of the pain while the mark lasts.
 *
 * It is one session's word of its own calls: kept only from the
 * session last told, only where every line of the pain is that
 * session's, and never of a program's pain or one already put.
 */

import { chmodSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { keepPain, type Pain } from "../../../../lib/internal/pain/kept.ts";
import {
	countPain,
	countProgramPain,
	markKept,
	PUT_WITHIN_MS,
	painOwn,
	painPut,
	programPainFor,
	SAID_FOR_MS,
	tellingBack,
} from "../../../../lib/internal/pain/sore.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import {
	BODY_SIGN,
	COPY_SIGN,
	copyFailed,
	NOON,
	pain,
} from "./support/seeded.ts";

const folder = scratchFolder("pain-own-");

/** The seeded pain met five times by one session, which is told at noon. */
async function soreAlone(): Promise<void> {
	for (const hoursAgo of [4, 3, 2, 1]) await keepPain(folder(), pain(hoursAgo));
	await countPain(folder(), pain(0), true);
}

/** The told session's word, two minutes on, that the pain was its own. */
const OWN = {
	at: "2026-12-16T12:02:00.000Z",
	session: "session-a",
	why: "A clock of my own",
};

/** The seeded pain met `minutes` after noon by `session`. */
const later = (minutes: number, session: string): Pain =>
	pain(-minutes / 60, { session });

describe("a told session's word that a pain was its own doing", () => {
	it("is kept in the pain's mark, and no more is said of the pain", async () => {
		await soreAlone();

		expect(
			await painOwn(folder(), BODY_SIGN, OWN),
			"what became of the word",
		).toBe("kept");

		expect((await markKept(folder(), BODY_SIGN))?.own).toEqual(OWN);
		// Still sore, and past the told session's time: its word stands.
		expect(
			await countPain(
				folder(),
				later(PUT_WITHIN_MS / 60_000 + 1, "session-d"),
				true,
			),
		).toBeUndefined();
	});

	it("stands as first said, and gives no telling back", async () => {
		await soreAlone();
		await painOwn(folder(), BODY_SIGN, OWN);

		expect(
			await tellingBack(folder(), BODY_SIGN, "session-a"),
			"whether a telling was given back",
		).toBe(false);
		expect(
			await painOwn(folder(), BODY_SIGN, {
				...OWN,
				at: "2026-12-16T12:09:00.000Z",
				why: "Said again",
			}),
			"what became of a second word",
		).toBe("said");

		expect(await markKept(folder(), BODY_SIGN)).toMatchObject({
			told: [{ at: "2026-12-16T12:00:00.000Z", session: "session-a" }],
			own: OWN,
		});
	});

	it("leaves a put of the same session after it to be kept beside it", async () => {
		await soreAlone();
		await painOwn(folder(), BODY_SIGN, OWN);
		const put = {
			at: "2026-12-16T12:10:00.000Z",
			session: OWN.session,
			to: ["PPXNM0"],
		};

		await painPut(folder(), BODY_SIGN, put);

		expect(await markKept(folder(), BODY_SIGN)).toMatchObject({
			own: OWN,
			put,
		});
	});

	it("is kept from no session but the one last told", async () => {
		await soreAlone();

		expect(
			await painOwn(folder(), BODY_SIGN, { ...OWN, session: "session-z" }),
			"of a session never told",
		).toBe("untold");

		expect((await markKept(folder(), BODY_SIGN))?.own).toBeUndefined();
	});

	it("is not kept once another session has met the pain and been told", async () => {
		await soreAlone();
		await tellingBack(folder(), BODY_SIGN, "session-a");
		await countPain(folder(), later(5, "session-d"), true);

		expect(
			await painOwn(folder(), BODY_SIGN, OWN),
			"of the first session, told no longer",
		).toBe("untold");
		expect(
			await painOwn(folder(), BODY_SIGN, {
				...OWN,
				at: "2026-12-16T12:06:00.000Z",
				session: "session-d",
			}),
			"of the second, which met one of the six",
		).toBe("shared");
	});

	it("is not kept of a pain other sessions met too", async () => {
		for (const [hoursAgo, session] of [
			[4, "session-b"],
			[3, "session-b"],
			[2, "session-c"],
			[1, "session-a"],
		] as const) {
			await keepPain(folder(), pain(hoursAgo, { session }));
		}
		await countPain(folder(), pain(0), true);

		expect(await painOwn(folder(), BODY_SIGN, OWN)).toBe("shared");

		expect((await markKept(folder(), BODY_SIGN))?.own).toBeUndefined();
	});

	it("is not kept of a pain never sore, a program's, or one put", async () => {
		expect(
			await painOwn(folder(), BODY_SIGN, OWN),
			"of a pain never found sore",
		).toBe("unmarked");
		for (const hoursAgo of [4, 3, 2, 1, 0]) {
			await countProgramPain(folder(), copyFailed(hoursAgo));
		}
		await programPainFor(folder(), "session-a", NOON);
		expect(
			await painOwn(folder(), COPY_SIGN, OWN),
			"of a program's pain this session was told of",
		).toBe("program");
		await soreAlone();
		await painPut(folder(), BODY_SIGN, {
			at: "2026-12-16T12:01:00.000Z",
			session: "session-a",
			to: ["PPXNM0"],
		});

		expect(await painOwn(folder(), BODY_SIGN, OWN), "of a pain put").toBe(
			"put",
		);

		expect((await markKept(folder(), BODY_SIGN))?.own).toBeUndefined();
		expect((await markKept(folder(), COPY_SIGN))?.own).toBeUndefined();
	});

	it("is not kept once the pain's mark is past its week", async () => {
		await soreAlone();

		expect(
			await painOwn(folder(), BODY_SIGN, {
				...OWN,
				at: new Date(NOON + SAID_FOR_MS).toISOString(),
			}),
		).toBe("unmarked");
	});

	it("is said as not kept where its mark could not take it", async () => {
		await soreAlone();
		// A folder that takes no write, as a fenced command finds it.
		chmodSync(folder(), 0o500);

		try {
			expect(await painOwn(folder(), BODY_SIGN, OWN)).toBe("unkept");
		} finally {
			chmodSync(folder(), 0o700);
		}
		expect((await markKept(folder(), BODY_SIGN))?.own).toBeUndefined();
	});
});
