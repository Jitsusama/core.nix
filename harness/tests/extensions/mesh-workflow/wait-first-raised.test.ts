/**
 * An item keeps the time its ask was first raised where a session says
 * again one another session raised: said under a new name, it bore the
 * time of the saying, and the first asking lived only in its words.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	type Waiting,
	type WaitParams,
	waitOnPerson,
} from "../../../extensions/mesh-workflow/wait.ts";
import {
	addWaiting,
	type WaitingItem,
	waitingFile,
	waitingOf,
} from "../../../lib/mesh/waiting.ts";

const QUEST = "QEST-20261025-QCXZEB";
const OTHER = "QEST-20261110-0FX11G";
const OWNER = { session: "this-session", address: "QCXZEB" };
const FIRST = "2026-11-10T22:14:48.000Z";
const NOW = new Date("2026-12-17T06:45:07.000Z");

let root: string;
let folder: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "first-raised-"));
	folder = join(root, "waiting");
});
afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const waiting = (): Waiting => ({
	folder,
	quest: () => QUEST,
	window: () => undefined,
	owner: () => OWNER,
});

/** An item another session raised, since ended, at `FIRST`. */
const raisedBefore = (over: Partial<WaitingItem> = {}): WaitingItem => ({
	id: "rule-on-it",
	title: "Rule on it",
	why: "Only he can",
	minutes: 5,
	window: null,
	quest: OTHER,
	ready: true,
	doneWhen: { by: "person" },
	owner: { session: "an-ended-session", address: "0FX11G", state: "ended" },
	raisedAt: FIRST,
	...over,
});

/** What a session says of an item, with `over` laid on. */
const saying = (over: Partial<WaitParams> = {}): WaitParams => ({
	id: "rule-on-it-again",
	title: "Rule on it",
	why: "Only he can; first asked in November",
	minutes: 5,
	doneWhen: { by: "person" },
	steps: ["Read the two", "Say which"],
	...over,
});

const kept = (id = "rule-on-it-again") =>
	waitingOf(folder, QUEST).find((one) => one.id === id);

describe("an item that says again one another session raised", () => {
	it("keeps the time that one was first raised, read from the item it names", () => {
		addWaiting(folder, raisedBefore());

		const said = waitOnPerson(
			waiting(),
			saying({ saysAgain: `${OTHER}:rule-on-it` }),
			false,
			NOW,
		);

		expect(said.written, said.text).toBe(true);
		expect(kept()?.raisedAt).toBe(FIRST);
		expect(kept()?.saysAgain).toBe(`${OTHER}:rule-on-it`);
		expect(said.text).toContain(
			`It waits since ${FIRST}, when ${OTHER}:rule-on-it was first raised.`,
		);
	});

	it("names one of its own hypha by its id alone", () => {
		addWaiting(folder, raisedBefore({ quest: QUEST }));

		waitOnPerson(waiting(), saying({ saysAgain: "rule-on-it" }), false, NOW);

		expect(kept()?.raisedAt).toBe(FIRST);
		expect(kept()?.saysAgain).toBe(`${QUEST}:rule-on-it`);
	});

	// The item first raised may wait on another machine, or be gone:
	// then the time is the session's own word, and is said as that.
	it("takes the time the session says where the item it names waits on no file here", () => {
		const said = waitOnPerson(
			waiting(),
			saying({
				saysAgain: `${OTHER}:rule-on-it`,
				firstRaisedAt: "2026-11-10T17:14:48-05:00",
			}),
			false,
			NOW,
		);

		expect(said.written, said.text).toBe(true);
		expect(kept()?.raisedAt).toBe(FIRST);
		expect(said.text).toContain(
			`It waits since ${FIRST}, when ${OTHER}:rule-on-it was first raised, as this session says: no item of that name waits on this machine to hold it to.`,
		);
	});

	it("is refused a time earlier than the item it names was raised, and one yet to come", () => {
		addWaiting(folder, raisedBefore());
		const again = { saysAgain: `${OTHER}:rule-on-it` };

		const earlier = waitOnPerson(
			waiting(),
			saying({ ...again, firstRaisedAt: "2026-11-01T00:00:00Z" }),
			false,
			NOW,
		);
		const ahead = waitOnPerson(
			waiting(),
			saying({ saysAgain: "gone", firstRaisedAt: "2026-12-18T00:00:00Z" }),
			false,
			NOW,
		);

		expect(earlier.written, "earlier than the item's own").toBe(false);
		expect(earlier.text).toBe(
			`Nothing was kept: ${OTHER}:rule-on-it was first raised at ${FIRST}, and firstRaisedAt says an earlier time, 2026-11-01T00:00:00Z. Leave firstRaisedAt out and its own time is kept.`,
		);
		expect(ahead.written, "a time yet to come").toBe(false);
		expect(kept(), "and nothing waits").toBeUndefined();
	});

	it("is refused a first raising that names no item, a name that is no item's, or a time that is none", () => {
		const refused = [
			saying({ firstRaisedAt: FIRST }),
			saying({ saysAgain: "gone" }),
			saying({ saysAgain: "QEST-../../planted:x", firstRaisedAt: FIRST }),
			saying({ saysAgain: "gone", firstRaisedAt: "in November" }),
			// A bare number reads as a year to Date.parse, decades back.
			saying({ saysAgain: "gone", firstRaisedAt: "99" }),
			saying({ saysAgain: "gone", firstRaisedAt: "2026-11-10T22:14:48" }),
		].map((params) => waitOnPerson(waiting(), params, false, NOW));

		expect(refused.map((one) => one.written)).toEqual(refused.map(() => false));
		expect(refused[0]?.text).toBe(
			"Nothing was kept: firstRaisedAt is the time of the item this one says again, so name that item with saysAgain: its id, or its hypha's id, a colon and its id.",
		);
		expect(refused[1]?.text).toBe(
			`Nothing was kept: no item ${QUEST}:gone waits on this machine, so say when it was first raised with firstRaisedAt.`,
		);
	});

	// The person's word on an item at their side (done, put off) holds
	// only while the item's time is the one they answered. A time moved
	// under the same words would put back a row whose ask didn't change.
	it.each([
		["later than the item it names", {}, NOW.toISOString()],
		[
			"earlier than the item it names",
			{ saysAgain: "gone", firstRaisedAt: "2026-10-01T09:00:00.000Z" },
			"2026-10-01T09:00:00.000Z",
		],
	])(
		"keeps the time of an item that stands, raised %s, and says so",
		(_when, first, stood) => {
			addWaiting(folder, raisedBefore());
			waitOnPerson(waiting(), saying(first), false, NOW);
			expect(kept()?.raisedAt, "as it was first said").toBe(stood);

			const said = waitOnPerson(
				waiting(),
				saying({ saysAgain: `${OTHER}:rule-on-it` }),
				false,
				new Date(NOW.getTime() + 60_000),
			);

			expect(kept()?.raisedAt, "said again with the item it says again").toBe(
				stood,
			);
			expect(kept()?.saysAgain).toBe(`${OTHER}:rule-on-it`);
			expect(said.text).toContain(
				`It waits since ${stood} as before: an item that stands keeps its time, since the person's word on it holds only while that time does. That it says again ${OTHER}:rule-on-it, first raised at ${FIRST}, was kept beside it. Say that time in its why where the person should read it.`,
			);

			waitOnPerson(
				waiting(),
				saying(),
				false,
				new Date(NOW.getTime() + 120_000),
			);
			expect(kept()?.raisedAt, "and as it is said again with no word").toBe(
				stood,
			);
			expect(kept()?.saysAgain).toBe(`${OTHER}:rule-on-it`);
		},
	);

	it("takes a first raising left empty as one not given", () => {
		addWaiting(folder, raisedBefore());

		const said = waitOnPerson(
			waiting(),
			saying({ saysAgain: `${OTHER}:rule-on-it`, firstRaisedAt: " " }),
			false,
			NOW,
		);

		expect(said.written, said.text).toBe(true);
		expect(kept()?.raisedAt).toBe(FIRST);
	});

	// A file that is there and can't be read is not one that holds no
	// such item: the session's word would stand for a time it holds.
	it("is refused where the named hypha's file can't be read", () => {
		mkdirSync(folder, { recursive: true });
		writeFileSync(waitingFile(folder, OTHER), "{ half");

		const said = waitOnPerson(
			waiting(),
			saying({ saysAgain: `${OTHER}:rule-on-it`, firstRaisedAt: FIRST }),
			false,
			NOW,
		);

		expect(said.written, "refused, so nothing is written").toBe(false);
		expect(said.text).toBe(
			`Nothing was kept: this machine's file of what ${OTHER} has waiting can't be read now, so the time ${OTHER}:rule-on-it was first raised isn't known. Say it again.`,
		);
	});
});
