/**
 * The marks that keep a settle and an arrival of one session from
 * working one machine at once: a settle lets nothing go while an
 * arrival is under way, and an arrival waits for a settle to end,
 * each seen by its mark's time and by no pid.
 */

import {
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import {
	type Apart,
	apartDir,
	arrivalUnderWay,
	arrivesApart,
	marked,
	settlesApart,
	shedApart,
	underWay,
	unmarked,
	type Work,
} from "../../../../lib/internal/carry/settle-arrive-apart.ts";
import type { LandedWays } from "../../../../lib/internal/carry/settle-scratch-here.ts";
import { folder, removeAll } from "./support/machines.ts";

const HYPHA = "QEST-20261218-APART";
const SESSION = "01a19111-apart";
/** Long enough ago that no mark of then stands, and not so long that it is swept. */
const MINUTES_AGO = new Date(Date.now() - 600_000);
/** Longer ago than a mark is left lying. */
const HOURS_AGO = new Date(Date.now() - 7_200_000);

const made: string[] = [];
afterEach(() => removeAll(made));

/** One session's marks in a folder of their own. */
function apartHere(session: string = SESSION): Apart {
	return { dir: join(folder(made, "state"), "apart"), hypha: HYPHA, session };
}

/** The marks of `work` lying in `apart`'s folder, by name. */
function lying(apart: Apart, work: Work): string[] {
	if (!existsSync(apart.dir)) return [];
	return readdirSync(apart.dir).filter((name) => name.includes(`.${work}.`));
}

/** A mark of `work` as another process left it at `when`, freshened by nothing. */
function leftAt(apart: Apart, work: Work, when: Date): string {
	mkdirSync(apart.dir, { recursive: true });
	const mark = join(apart.dir, `${HYPHA}.${apart.session}.${work}.another`);
	writeFileSync(mark, "4242");
	utimesSync(mark, when, when);
	return mark;
}

/** A settle that says it ran and counts how often. */
function settling() {
	const ran: string[] = [];
	const settles = () => {
		ran.push("settled");
		return Promise.resolve("settled" as const);
	};
	return { ran, settles };
}

describe("where the marks lie", () => {
	it("is this machine's state, beside what its settles keep, and not a handover", () => {
		expect(apartDir()).toMatch(/[/\\]carry-settle[/\\]apart$/);
		expect(apartDir()).not.toContain("handover");
	});
});

describe("a settle's mark", () => {
	it("stands while the settle runs and is gone once it ended", async () => {
		const apart = apartHere();
		let during = false;

		const ended = await settlesApart(apart, () => {
			during = underWay(apart, "settling");
			return Promise.resolve("settled");
		});

		expect(ended).toBe("settled");
		expect(during, "under way as it ran").toBe(true);
		expect(lying(apart, "settling"), "marks left once it ended").toEqual([]);
	});

	it("is taken away where the settle throws", async () => {
		const apart = apartHere();

		const ended = settlesApart(apart, () => Promise.reject(new Error("no")));

		await expect(ended).rejects.toThrow("no");
		expect(lying(apart, "settling"), "marks left once it threw").toEqual([]);
	});

	it("is kept fresh while it is held, however long ago it was laid", async () => {
		const apart = apartHere();
		const mark = marked(apart, "settling", 10);
		const [name] = lying(apart, "settling");
		utimesSync(join(apart.dir, name ?? "none"), MINUTES_AGO, MINUTES_AGO);

		await later(150);
		const stands = underWay(apart, "settling");
		mark?.away();

		expect(stands, "still under way once freshened").toBe(true);
	});
});

describe("a settle asked while an arrival of its session is under way", () => {
	it("runs nothing and says why, ending on how it is asked again", async () => {
		const apart = apartHere();
		const arrival = await arrivesApart(apart);
		const { ran, settles } = settling();

		const ended = await settlesApart(apart, settles);

		expect(ended).toEqual({
			untold: `This machine has an arrival of session ${SESSION} under way, so nothing its carry left here is let go by this ask; it is asked again once that arrival has ended.`,
		});
		expect(arrivalUnderWay(SESSION)).toBe((ended as { untold: string }).untold);
		expect(ran, "what the settle ran").toEqual([]);
		expect(lying(apart, "settling"), "its own mark, left behind").toEqual([]);
		if ("ends" in arrival) arrival.ends();
	});

	it("runs nothing for the minute after that arrival ended, while its pi is yet to say it runs", async () => {
		const apart = apartHere();
		const arrival = await arrivesApart(apart);
		if ("ends" in arrival) arrival.ends();
		const { ran, settles } = settling();

		const ended = await settlesApart(apart, settles);

		expect(ended).toEqual({ untold: arrivalUnderWay(SESSION) });
		expect(ran, "what the settle ran").toEqual([]);
	});

	it("runs once nothing has freshened the arrival's mark for its while", async () => {
		const apart = apartHere();
		const arrival = await arrivesApart(apart);
		if ("ends" in arrival) arrival.ends();
		const [name] = lying(apart, "arriving");
		utimesSync(join(apart.dir, name ?? "none"), MINUTES_AGO, MINUTES_AGO);
		const { ran, settles } = settling();

		const ended = await settlesApart(apart, settles);

		expect(ended).toBe("settled");
		expect(ran).toEqual(["settled"]);
	});

	it("runs where the only mark is one a killed arrival left", async () => {
		const apart = apartHere();
		leftAt(apart, "arriving", MINUTES_AGO);
		const { ran, settles } = settling();

		const ended = await settlesApart(apart, settles);

		expect(ended).toBe("settled");
		expect(ran).toEqual(["settled"]);
	});

	it("runs beside an arrival of another session, or of this one in another hypha", async () => {
		const apart = apartHere();
		const others = [
			await arrivesApart({ ...apart, session: "01a19111-beside" }),
			await arrivesApart({ ...apart, hypha: "QEST-20261218-OTHER" }),
		];
		const { ran, settles } = settling();

		const ended = await settlesApart(apart, settles);

		expect(ended).toBe("settled");
		expect(ran).toEqual(["settled"]);
		for (const other of others) if ("ends" in other) other.ends();
	});

	it("lets nothing go where its own mark can't be written, and says where", async () => {
		const state = folder(made, "state");
		writeFileSync(join(state, "apart"), "a file where the folder would lie");
		const apart = { dir: join(state, "apart"), hypha: HYPHA, session: SESSION };
		const { ran, settles } = settling();

		const ended = await settlesApart(apart, settles);

		expect(ended).toEqual({ untold: unmarked(SESSION, apart.dir) });
		expect(unmarked(SESSION, apart.dir)).toBe(
			`This machine couldn't write, in ${apart.dir}, the mark that keeps a settle and an arrival of session ${SESSION} apart, so nothing its carry left here is let go; ask again once that folder can be written.`,
		);
		expect(ran, "what the settle ran").toEqual([]);
	});
});

describe("the letting-go of a scratch asked with its landing's word", () => {
	const asking = {
		hypha: HYPHA,
		session: SESSION,
		handed: { on: "kestrel", arrival: {} },
		say: () => {},
	};

	/** Ways whose letting-go answers `became` and counts its runs. */
	function waysThat(became: Awaited<ReturnType<LandedWays["shed"]>>) {
		const ran: string[] = [];
		const ways: LandedWays = {
			read: () => Promise.resolve(undefined),
			shed: ({ session }) => {
				ran.push(session);
				return Promise.resolve(became);
			},
		};
		return { ran, ways };
	}

	it("is not run while an arrival of the session is under way, and answers why untold", async () => {
		const apart = apartHere();
		const arrival = await arrivesApart(apart);
		const { ran, ways } = waysThat(true);

		const became = await shedApart(ways, apart.dir).shed(asking);

		expect(became).toEqual({ untold: arrivalUnderWay(SESSION) });
		expect(ran, "the sessions whose scratch it let go").toEqual([]);
		if ("ends" in arrival) arrival.ends();
	});

	it("runs under a settle's mark and answers what it did where no arrival is", async () => {
		const apart = apartHere();
		let during = false;
		const ways: LandedWays = {
			read: () => Promise.resolve("handed"),
			shed: () => {
				during = underWay(apart, "settling");
				return Promise.resolve("kept" as const);
			},
		};
		const apartWays = shedApart(ways, apart.dir);

		const became = await apartWays.shed(asking);

		expect(became).toBe("kept");
		expect(during, "a settle under way as it ran").toBe(true);
		expect(await apartWays.read(), "what it reads").toBe("handed");
	});
});

describe("an arrival asked while a settle of its session is under way", () => {
	it("waits for that settle to end, saying once that it waits, then goes on", async () => {
		const apart = apartHere();
		const settle = marked(apart, "settling");
		const waited: string[] = [];
		let came = false;

		const arriving = arrivesApart(apart, { pauseMs: 5 }, () =>
			waited.push("waits"),
		).then((arrival) => {
			came = true;
			return arrival;
		});
		await later(120);
		const before = came;
		settle?.away();
		const arrival = await arriving;

		expect(before, "gone on while the settle ran").toBe(false);
		expect(waited, "what it said of waiting").toEqual(["waits"]);
		expect("ends" in arrival, "gone on once the settle ended").toBe(true);
		if ("ends" in arrival) arrival.ends();
	});

	it("lays its own mark before it waits, so a second settle lets nothing go meanwhile", async () => {
		const apart = apartHere();
		const settle = marked(apart, "settling");
		const arriving = arrivesApart(apart, { pauseMs: 5 });
		await later(50);
		const { ran, settles } = settling();

		const second = await settlesApart(apart, settles);
		settle?.away();
		const arrival = await arriving;

		expect(second).toEqual({ untold: arrivalUnderWay(SESSION) });
		expect(ran, "what the second settle ran").toEqual([]);
		if ("ends" in arrival) arrival.ends();
	});

	it("is given up, with no mark of its own left, where the settle outlasts its wait", async () => {
		const apart = apartHere();
		const settle = marked(apart, "settling");

		const arrival = await arrivesApart(apart, { pauseMs: 5, waitsMs: 60 });
		settle?.away();

		expect(arrival).toEqual({
			held: `This machine has had a settle of session ${SESSION} under way for the 0 s this arrival waited, so nothing of the arrival was laid; carry the session here again once that settle has ended.`,
		});
		expect(lying(apart, "arriving"), "its marks left").toEqual([]);
	});

	it("goes on at once where the only mark is one a killed settle left", async () => {
		const apart = apartHere();
		leftAt(apart, "settling", MINUTES_AGO);
		const waited: string[] = [];

		const arrival = await arrivesApart(apart, {}, () => waited.push("waits"));

		expect("ends" in arrival, "gone on").toBe(true);
		expect(waited, "what it said of waiting").toEqual([]);
		if ("ends" in arrival) arrival.ends();
	});

	it("goes on unmarked where its mark can't be written, and still waits on a settle's", async () => {
		const state = folder(made, "state");
		writeFileSync(join(state, "apart"), "a file where the folder would lie");
		const apart = { dir: join(state, "apart"), hypha: HYPHA, session: SESSION };

		const arrival = await arrivesApart(apart);

		expect("ends" in arrival, "gone on").toBe(true);
		if ("ends" in arrival) expect(() => arrival.ends()).not.toThrow();
	});

	it("leaves its mark standing from its end, freshened no more", async () => {
		const apart = apartHere();
		const arrival = await arrivesApart(apart, { everyMs: 10 });
		const [name] = lying(apart, "arriving");
		const mark = join(apart.dir, name ?? "none");
		utimesSync(mark, MINUTES_AGO, MINUTES_AGO);

		if ("ends" in arrival) arrival.ends();
		const ended = lstatSync(mark).mtimeMs;
		await later(150);

		expect(Date.now() - ended, "milliseconds since its end").toBeLessThan(
			5_000,
		);
		expect(lstatSync(mark).mtimeMs, "its time once nothing freshens it").toBe(
			ended,
		);
	});
});

describe("a mark left lying", () => {
	it("is taken away by whoever reads it once it is hours old, and stands no more before that", () => {
		const apart = apartHere();
		const old = leftAt(apart, "arriving", HOURS_AGO);
		const newer = leftAt(
			{ ...apart, session: "01a19111-beside" },
			"arriving",
			MINUTES_AGO,
		);

		const stands = [
			underWay(apart, "arriving"),
			underWay({ ...apart, session: "01a19111-beside" }, "arriving"),
		];

		expect(stands, "either under way").toEqual([false, false]);
		expect(existsSync(old), "the hours-old mark").toBe(false);
		expect(existsSync(newer), "the mark of minutes ago").toBe(true);
	});

	it("is read as none where no folder of marks was ever made", () => {
		expect(underWay(apartHere(), "settling"), "a settle under way").toBe(false);
	});
});
