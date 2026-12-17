/**
 * An item keeps the time its ask was first raised where a session says
 * again one another session raised: said under a new name, it bore the
 * time of the saying, and the first asking lived only in its words.
 */

import { mkdtempSync, rmSync } from "node:fs";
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
		].map((params) => waitOnPerson(waiting(), params, false, NOW));

		expect(refused.map((one) => one.written)).toEqual([
			false,
			false,
			false,
			false,
		]);
		expect(refused[0]?.text).toBe(
			"Nothing was kept: firstRaisedAt is the time of the item this one says again, so name that item with saysAgain: its id, or its hypha's id, a colon and its id.",
		);
		expect(refused[1]?.text).toBe(
			`Nothing was kept: no item ${QUEST}:gone waits on this machine, so say when it was first raised with firstRaisedAt.`,
		);
	});

	// An item said under today's time before this could be said keeps
	// its name: said again with what it says again, its time is mended.
	it("mends the time of an item already kept, and never moves it later", () => {
		addWaiting(folder, raisedBefore());
		waitOnPerson(waiting(), saying(), false, NOW);
		expect(kept()?.raisedAt, "said first with no word of it").toBe(
			NOW.toISOString(),
		);

		waitOnPerson(
			waiting(),
			saying({ saysAgain: `${OTHER}:rule-on-it` }),
			false,
			new Date(NOW.getTime() + 60_000),
		);
		expect(kept()?.raisedAt, "mended").toBe(FIRST);

		waitOnPerson(waiting(), saying(), false, new Date(NOW.getTime() + 120_000));
		expect(kept()?.raisedAt, "and kept as it is said again").toBe(FIRST);
		expect(kept()?.saysAgain).toBe(`${OTHER}:rule-on-it`);
	});
});
