/**
 * A row that says what it asks, apart from why, is one ask however
 * often its act is tried.
 *
 * On 17 December a retire held for the person's word raised three
 * rows in four minutes, and two rang. A row was raised anew wherever
 * its words differed, and the words held the session's reason; and a
 * line they typed that was no yes lowered the row and forgot the
 * act, so the next try was a new ask. So an act tried again asking
 * the same keeps its row, its start and its first words, and a line
 * that takes it by no yes is kept as their answer, as leaving it on
 * its row is.
 */

import { rmSync } from "node:fs";
import {
	createEventBus,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { keptRowsDir, readKeptRows } from "../../../lib/guardian/kept-rows.ts";
import {
	answerWanted,
	awaitTheirYes,
	forgetWanted,
	leftByTheirLine,
	leftOnItsRow,
	noteWanted,
	raiseKeptRows,
	tellHeldThrough,
	theirRunEnded,
	yesTo,
} from "../../../lib/guardian/wanted.ts";
import {
	createWants,
	onWants,
	type WantEvent,
	wantId,
} from "../../../lib/internal/session/wants.ts";

const NOON = 1_800_000_000_000;
const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const KEY = "seal:retire:H1";

/** What the retire asks, apart from why. */
const ASKS = "retiring the hypha Calm Water";

const SESSION = {
	ui: { notify: () => {} },
	sessionManager: { getSessionId: () => "s-1" },
} as unknown as ExtensionContext;

/** A process's wants bound to a bus: the row that stands, and a pick of it. */
function rows() {
	const bus = createEventBus();
	const heard: WantEvent[] = [];
	onWants(bus, (want) => heard.push(want));
	const wants = createWants(NOON);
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

/**
 * Hold the retire on a row of `wants` at `at`, for `why`, asking
 * `asks`, or saying nothing of what it asks where that is null.
 */
const holds = (
	wants: ReturnType<typeof createWants>,
	why: string,
	at = NOON,
	asks: string | null = ASKS,
) =>
	noteWanted(SESSION, KEY, `${asks ?? ASKS}: ${why}`, at, {
		yes: "Retire It",
		leave: "Keep It Open",
		typed: true,
		wants,
		now: () => at,
		...(asks === null ? {} : { asks }),
	});

/** The person types `text` at `at`, a yes or not. */
const types = (text: string, at: number, yes = false) =>
	answerWanted(SESSION, yes, { text, at }, true);

/** The session's process ends and another starts on the same session. */
function startsAgain() {
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:held-for-the-persons-word")
	];
	const next = rows();
	raiseKeptRows(SESSION, { wants: next.wants, now: () => NOON + HOUR });
	return next;
}

beforeEach(() => {
	forgetWanted(SESSION);
	rmSync(keptRowsDir(), { recursive: true, force: true });
	tellHeldThrough(SESSION, () => {});
});

describe("an act whose row says what it asks, tried again while it waits", () => {
	it("keeps its row, its start and its first words where only why differs", () => {
		const { wants, standing } = rows();
		holds(wants, "its work moved");
		const was = standing();

		expect(
			holds(wants, "nobody wants it", NOON + MINUTE),
			"it was asked anew",
		).toBe(false);

		expect(was?.said).toContain("its work moved");
		expect(standing(), "its row moved").toEqual(was);
	});

	it("is raised in place, and told anew, where it asks another thing", () => {
		const { wants, standing } = rows();
		holds(wants, "its work moved");

		expect(
			holds(wants, "its work moved", NOON + MINUTE, `${ASKS}, and 2 drafts`),
			"it was not asked anew",
		).toBe(true);

		expect(standing()?.said).toContain("and 2 drafts");
	});

	it("is raised as a row where it was held with none", () => {
		const { wants, standing } = rows();
		noteWanted(SESSION, KEY, ASKS, NOON);

		expect(
			holds(wants, "its work moved", NOON + MINUTE),
			"no row was raised",
		).toBe(true);

		expect(standing()?.said).toContain("its work moved");
	});

	// A reload carries what an older build held, whose row said nothing
	// of what it asks: it is known by its words, as it was.
	it("is known by its words where its row was raised before rows said what they ask", () => {
		const { wants, standing } = rows();
		holds(wants, "its work moved", NOON, null);
		const was = standing();

		expect(holds(wants, "its work moved", NOON + MINUTE), "the same").toBe(
			false,
		);
		expect(standing()).toEqual(was);
		expect(holds(wants, "nobody wants it", NOON + MINUTE), "other").toBe(true);
	});

	it("is the one ask still after a start of its session: its row stands as it was raised again", () => {
		holds(rows().wants, "its work moved");
		const again = startsAgain();
		const was = again.standing();

		expect(
			holds(again.wants, "nobody wants it", NOON + 2 * HOUR),
			"it was asked anew",
		).toBe(false);

		expect(was?.said).toContain("its work moved");
		expect(again.standing(), "its row moved").toEqual(was);
	});
});

describe("an act whose row says what it asks, once they type a line", () => {
	it("is kept as left by their line where it is no yes: no row anew, and no yes after takes it", () => {
		const { wants, standing } = rows();
		holds(wants, "its work moved");

		types("what do you want me for?", NOON + MINUTE);

		expect(standing(), "its row stood on").toBeUndefined();
		expect(leftOnItsRow(SESSION, KEY), "it was not left").toBe(true);
		expect(leftByTheirLine(SESSION, KEY), "not by their line").toBe(true);
		expect(
			holds(wants, "nobody wants it", NOON + 2 * MINUTE),
			"it was asked anew",
		).toBe(false);
		expect(standing(), "a row rose for an ask answered").toBeUndefined();
		types("yes", NOON + 3 * MINUTE, true);
		expect(yesTo(SESSION, KEY, NOON + 3 * MINUTE)).toBeUndefined();
	});

	it("is theirs on a yes typed while it waits, and is left by no line", () => {
		const { wants } = rows();
		holds(wants, "its work moved");

		types("yes", NOON + MINUTE, true);

		expect(yesTo(SESSION, KEY, NOON + MINUTE)).toBe("yes");
		expect(leftByTheirLine(SESSION, KEY), "their yes left it").toBe(false);
	});

	it("stays as they left it on its row, through a line after and a yes after", () => {
		const { wants, standing, pick } = rows();
		holds(wants, "its work moved");
		pick("Keep It Open");

		types("carry on", NOON + MINUTE);
		types("yes", NOON + 2 * MINUTE, true);

		expect(leftOnItsRow(SESSION, KEY), "it was not left").toBe(true);
		expect(leftByTheirLine(SESSION, KEY), "said as a line's").toBe(false);
		expect(yesTo(SESSION, KEY, NOON + 2 * MINUTE)).toBeUndefined();
		expect(
			holds(wants, "nobody wants it", NOON + 3 * MINUTE),
			"it was asked anew",
		).toBe(false);
		expect(standing()).toBeUndefined();
	});

	it("is kept in its file as left by their line, so a start raises nothing and knows it so", () => {
		holds(rows().wants, "its work moved");
		types("not now", NOON + MINUTE);

		expect(readKeptRows("s-1")).toMatchObject([
			{ key: KEY, left: true, line: true, asks: ASKS },
		]);
		const again = startsAgain();

		expect(again.standing(), "a start raised it").toBeUndefined();
		expect(leftByTheirLine(SESSION, KEY), "not by their line").toBe(true);
		expect(
			holds(again.wants, "nobody wants it", NOON + 2 * HOUR),
			"it was asked anew",
		).toBe(false);
	});

	it("is not asked again for another thing either, left by their line or on its row", () => {
		const other = `${ASKS}, and 2 drafts`;
		const byLine = rows();
		holds(byLine.wants, "its work moved");
		types("not now", NOON + MINUTE);

		expect(
			holds(byLine.wants, "why", NOON + 2 * MINUTE, other),
			"it was asked anew",
		).toBe(false);
		expect(byLine.standing(), "a row rose over their line").toBeUndefined();

		forgetWanted(SESSION);
		const onRow = rows();
		holds(onRow.wants, "its work moved");
		onRow.pick("Keep It Open");

		expect(
			holds(onRow.wants, "why", NOON + 2 * MINUTE, other),
			"it was asked anew",
		).toBe(false);
		expect(onRow.standing(), "a row rose over their answer").toBeUndefined();
	});

	it("is asked anew once it has waited half a day from when it was first held", () => {
		const { wants, standing } = rows();
		holds(wants, "its work moved");
		types("not now", NOON + 11 * HOUR);

		expect(
			holds(wants, "its work moved", NOON + 12 * HOUR - 1),
			"a millisecond short of half a day",
		).toBe(false);
		expect(
			holds(wants, "its work moved", NOON + 12 * HOUR),
			"it was not asked anew at half a day",
		).toBe(true);

		expect(standing()?.said).toContain("its work moved");
		expect(leftByTheirLine(SESSION, KEY), "it stayed left").toBe(false);
	});
});

describe("an act they left, once its session was refused it and told them", () => {
	it("is theirs by a yes as their very next line, with no row, and stays left beneath it", () => {
		const { wants, standing } = rows();
		holds(wants, "its work moved");
		types("what do you want me for?", NOON + MINUTE);

		expect(awaitTheirYes(SESSION, KEY)).toEqual({
			said: "what do you want me for?",
		});
		theirRunEnded(SESSION, true);
		types("yes", NOON + 2 * MINUTE, true);

		expect(yesTo(SESSION, KEY, NOON + 2 * MINUTE)).toBe("yes");
		expect(standing(), "a row rose").toBeUndefined();
		expect(
			holds(wants, "nobody wants it", NOON + 40 * MINUTE),
			"it was asked anew",
		).toBe(false);
		expect(standing(), "a row rose once the yes ran out").toBeUndefined();
	});

	it("is awaited once: any other next line spends it, and no yes after takes it", () => {
		const { wants } = rows();
		holds(wants, "its work moved");
		types("what do you want me for?", NOON + MINUTE);
		awaitTheirYes(SESSION, KEY);
		theirRunEnded(SESSION, true);

		types("let me think", NOON + 2 * MINUTE);
		types("yes", NOON + 3 * MINUTE, true);

		expect(yesTo(SESSION, KEY, NOON + 3 * MINUTE)).toBeUndefined();
		expect(awaitTheirYes(SESSION, KEY), "awaited a second time").toBe(
			undefined,
		);
	});

	it("is theirs the same way after they left it on its row", () => {
		const { wants, pick } = rows();
		holds(wants, "its work moved");
		pick("Keep It Open");

		expect(awaitTheirYes(SESSION, KEY)).toEqual({});
		theirRunEnded(SESSION, true);
		types("do it", NOON + 2 * MINUTE, true);

		expect(yesTo(SESSION, KEY, NOON + 2 * MINUTE)).toBe("do it");
	});

	it("awaits their line only once the run that refused it has ended: a line typed into that run neither takes it nor spends it", () => {
		const { wants } = rows();
		holds(wants, "its work moved");
		types("what do you want me for?", NOON + MINUTE);
		theirRunEnded(SESSION, true);
		awaitTheirYes(SESSION, KEY);

		types("ok", NOON + 2 * MINUTE, true);
		expect(yesTo(SESSION, KEY, NOON + 2 * MINUTE), "it took").toBeUndefined();
		theirRunEnded(SESSION, true);
		types("yes", NOON + 3 * MINUTE, true);

		expect(yesTo(SESSION, KEY, NOON + 3 * MINUTE)).toBe("yes");
	});

	it("awaits none where the run that refused it was stopped or failed: no reply told them, so no yes takes it then or after", () => {
		const { wants, pick } = rows();
		holds(wants, "its work moved");
		pick("Keep It Open");
		awaitTheirYes(SESSION, KEY);

		theirRunEnded(SESSION, false);
		types("go ahead", NOON + 2 * MINUTE, true);

		expect(yesTo(SESSION, KEY, NOON + 2 * MINUTE)).toBeUndefined();
		expect(awaitTheirYes(SESSION, KEY), "awaited again").toBeUndefined();
		theirRunEnded(SESSION, true);
		types("yes", NOON + 3 * MINUTE, true);
		expect(yesTo(SESSION, KEY, NOON + 3 * MINUTE)).toBeUndefined();
	});

	it("awaits no yes while its row stands, nor after a start, where no window was told of it", () => {
		holds(rows().wants, "its work moved");
		expect(awaitTheirYes(SESSION, KEY), "its row stood").toBeUndefined();
		types("not now", NOON + MINUTE);

		startsAgain();

		expect(awaitTheirYes(SESSION, KEY), "after a start").toBeUndefined();
	});
});

describe("an act whose row says nothing of what it asks", () => {
	it("is ended by a line they type, and held anew when next tried, as it was", () => {
		const { wants } = rows();
		holds(wants, "its work moved", NOON, null);

		types("what does it change?", NOON + MINUTE);

		expect(leftOnItsRow(SESSION, KEY), "it was kept as left").toBe(false);
		expect(
			holds(wants, "its work moved", NOON + 2 * MINUTE, null),
			"it was not asked anew",
		).toBe(true);
	});
});
