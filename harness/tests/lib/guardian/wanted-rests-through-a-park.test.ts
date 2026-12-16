/**
 * A row that holds an act for the person's word rests through a park
 * of its session, named, and stands again as the session wakes.
 *
 * A parked session's process is gone, so its row is lowered as it
 * parks, and the person's daemon lets an ask go as soon as a presence
 * is heard without it: a park took the row off their list with no key
 * of theirs, so a session was kept awake half a day for each row
 * instead. Joel, 11 December: "we can't have things waiting on me that
 * i can't interact with". So the park names each row first, by the id
 * its want went by and the count of its raising, while the row still
 * stands, and only then lowers it: every record of the session that
 * lacks the ask names it, and the daemon keeps the row on their list.
 * Their pick wakes the session, which raises the row again as the ask
 * it was and takes the pick.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { keptRowsDir, readKeptRows } from "../../../lib/guardian/kept-rows.ts";
import {
	forgetWanted,
	noteWanted,
	raiseKeptRows,
	restingAsks,
	restRows,
	rowsHoldPark,
	tellHeldThrough,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import type { HeldAsk } from "../../../lib/internal/session/held-asks.ts";
import {
	createWants,
	forgetWants,
	onWants,
	sessionWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const NOON = 1_800_000_000_000;
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-1" },
} as unknown as ExtensionContext;

/** What the session was told of a pick. */
const heardOfPick: string[] = [];

/** The time a pick is taken at, and a start looks at its rows. */
let clock = NOON + MINUTE;

/**
 * A process's wants, made at the clock's time and bound to a bus as
 * the mesh binds them: the row that stands, and a pick of the answer
 * it offers as `label`.
 */
function rows() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(clock);
	wants.bind(bus);
	const standing = () => {
		const last = heard.at(-1);
		return last?.kind === "approval" && last.said !== null ? last : undefined;
	};
	const pick = (label: string) => {
		const row = standing();
		const choice = row?.ask?.choices.find((one) => one.label === label);
		if (row === undefined || choice === undefined) return false;
		return wants.answer?.(wantId("approval", row.since), {
			value: choice.value,
		});
	};
	return { wants, standing, pick };
}

/** Hold the close of a hypha on a row of `wants`, since noon. */
const holdsClose = (wants: ReturnType<typeof createWants>) =>
	noteWanted(SESSION, "seal:conclude:H1", "concluding Calm Water", NOON, {
		yes: "Conclude It",
		leave: "Keep It Open",
		typed: false,
		wants,
		now: () => clock,
	});

/** Hold the merge of a#1 on a row of `wants`, a minute after noon. */
const holdsMerge = (wants: ReturnType<typeof createWants>) =>
	noteWanted(SESSION, "merge:a#1", "merging a#1", NOON + MINUTE, {
		yes: "Merge a#1",
		typed: false,
		wants,
		now: () => clock,
	});

/** A row as its want says it while it stands. */
type Row = ReturnType<ReturnType<typeof rows>["standing"]>;

/** How a reader of presences knows the row `standing` says. */
const nameOf = (standing: Row): HeldAsk => ({
	want: wantId("approval", standing?.since ?? ""),
	raised: standing?.ask?.raised ?? Number.NaN,
});

/** The session parks: its rows are named, then lowered. Answers the names. */
function parks(whileNamed: () => void = () => {}): HeldAsk[] {
	let named: HeldAsk[] = [];
	restRows(SESSION, (held) => {
		named = [...held];
		whileNamed();
	});
	return named;
}

/**
 * The parked session's process is gone and another starts on the
 * same session, as their pick wakes it. Answers its rows, raised as a
 * start raises them.
 */
function wakes(session: ExtensionContext | string = SESSION) {
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:held-for-the-persons-word")
	];
	clock += 10_000;
	const next = rows();
	tellHeldThrough(session, (text) => heardOfPick.push(text));
	raiseKeptRows(session, { wants: next.wants, now: () => clock });
	return next;
}

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	heardOfPick.length = 0;
	clock = NOON + MINUTE;
	tellHeldThrough(SESSION, (text) => heardOfPick.push(text));
});

describe("a row held for the person's word, through a park of its session", () => {
	it("is named by its want's id and its count while it still stands, and only then lowered", () => {
		const { wants, standing } = rows();
		holdsClose(wants);
		const was = standing();
		let stoodAsNamed: Row;

		const named = parks(() => {
			stoodAsNamed = standing();
		});

		expect(named).toEqual([nameOf(was)]);
		expect(named[0]?.raised, "it named no count").toBeGreaterThan(0);
		expect(stoodAsNamed, "it was lowered before it was named").toEqual(was);
		expect(standing(), "a parked session's row stood on").toBeUndefined();
	});

	it("rests, named, until something raises it", () => {
		const { wants, standing } = rows();
		holdsClose(wants);
		const was = standing();
		expect(restingAsks(SESSION), "while it stood").toEqual([]);

		parks();

		expect(restingAsks(SESSION)).toEqual([nameOf(was)]);
	});

	it("comes back as the ask it was as their pick wakes its session, and takes the pick", () => {
		const before = rows();
		holdsClose(before.wants);
		const was = before.standing();
		parks();

		const { wants, standing } = wakes();

		expect(standing(), "the wake raised another ask").toEqual(was);
		expect(restingAsks(SESSION), "it was named on").toEqual([]);
		const taken = wants.answer?.(
			nameOf(was).want,
			{ value: was?.ask?.choices[0]?.value ?? "" },
			nameOf(was).raised,
		);
		expect(taken, "the pick that woke it was taken by nothing").toBe(true);
		expect(yesTo(SESSION, "seal:conclude:H1", clock)).toContain("Conclude It");
		expect(heardOfPick.at(-1)).toContain("do it now");
	});

	it("comes back by its session's id alone, as an answer that outruns the session's start asks", () => {
		const before = rows();
		holdsClose(before.wants);
		const was = before.standing();
		parks();

		const { standing, pick } = wakes("s-1");

		expect(standing(), "the wake raised another ask").toEqual(was);
		expect(pick("Conclude It"), "the pick was taken").toBe(true);
		expect(heardOfPick.at(-1)).toContain("do it now");
	});

	// A shared host runs many sessions, and an answer is read off an
	// inbox by a watcher that stands in none of them.
	it("comes back on its own session's wants where a host runs it and nothing says which session asks", () => {
		const before = rows();
		holdsClose(before.wants);
		const was = before.standing();
		parks();
		const uninstall = installHost({ kind: "pi-durable" } as unknown as Host);

		try {
			const heard: WantEvent[] = [];
			const bus = createEventBus();
			onWants(bus, (want) => heard.push(want));
			withSession("s-1", () => sessionWants().bind(bus));

			raiseKeptRows("s-1");

			expect(heard.at(-1), "no row was raised").toMatchObject({
				kind: "approval",
				since: was?.since,
				said: was?.said,
			});
			expect(restingAsks("s-1"), "it was named on").toEqual([]);
			expect(readKeptRows("s-1"), "its file lost it").toHaveLength(1);
		} finally {
			forgetWanted(SESSION);
			withSession("s-1", () => forgetWants());
			uninstall();
		}
	});

	it("stands again as the ask it was where the park was taken back", () => {
		const { wants, standing } = rows();
		holdsClose(wants);
		const was = standing();
		parks();

		raiseKeptRows(SESSION, { wants, now: () => clock });

		expect(standing(), "it was counted or dated anew").toEqual(was);
		expect(restingAsks(SESSION), "it was named on").toEqual([]);
	});

	it("holds the next park no longer for a park taken back", () => {
		const { wants } = rows();
		holdsClose(wants);
		clock = NOON + 12 * HOUR + MINUTE;
		parks();

		raiseKeptRows(SESSION, { wants, now: () => clock });

		const ask = { session: "s-1", refusals: [] as string[] };
		rowsHoldPark(SESSION, () => clock + MINUTE)(ask);
		expect(ask.refusals, "it held the session half a day more").toEqual([]);
	});

	it("is named beside each other row of its session, under one want and by its own count", () => {
		const { wants, standing } = rows();
		holdsClose(wants);
		const first = standing();
		holdsMerge(wants);
		const second = standing();

		const named = parks();

		expect(named).toEqual([nameOf(first), nameOf(second)]);
		expect(named[0]?.want, "two rows went by two wants").toBe(named[1]?.want);
		expect(named[0]?.raised).not.toBe(named[1]?.raised);
	});

	it("is kept in its file as the ask it was, so the wake finds it", () => {
		const { wants, standing } = rows();
		holdsClose(wants);
		const was = standing();

		parks();

		expect(readKeptRows("s-1")).toMatchObject([
			{
				key: "seal:conclude:H1",
				raised: nameOf(was).raised,
				began: new Date(NOON).toISOString(),
			},
		]);
	});

	it("is named no more once they left it, and never where the act was held on no row", () => {
		const { wants, pick } = rows();
		holdsClose(wants);
		pick("Keep It Open");
		noteWanted(SESSION, "merge:a#1", "merging a#1", NOON);

		expect(parks()).toEqual([]);
		expect(restingAsks(SESSION)).toEqual([]);
	});

	it("is named again by a second park, having rested since the first", () => {
		const { wants, standing } = rows();
		holdsClose(wants);
		const was = standing();
		parks();

		expect(parks()).toEqual([nameOf(was)]);
	});

	it("is lowered by no ask to park, which only says whether the session may", () => {
		const { wants, standing } = rows();
		holdsClose(wants);
		const was = standing();
		const asked = (at: number) => {
			const ask = { session: "s-1", refusals: [] as string[] };
			rowsHoldPark(SESSION, () => at)(ask);
			return ask.refusals;
		};

		expect(asked(NOON + HOUR), "an hour on").toEqual([
			"an act waits on a row for the person's word",
		]);
		expect(asked(NOON + 12 * HOUR), "half a day on").toEqual([]);

		expect(standing(), "an ask that parked nothing lowered it").toEqual(was);
		expect(restingAsks(SESSION)).toEqual([]);
	});
});
