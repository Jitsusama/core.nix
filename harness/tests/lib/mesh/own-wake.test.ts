/**
 * The time a session at rest names to be woken at once it has parked,
 * and the wake a neighbour's look gives it when that time has come.
 */

import {
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { PACE_MS, takeTurn } from "../../../lib/mesh/own-flow.ts";
import {
	dropWill,
	ITS_TIME,
	keepWill,
	MOST_TIMED_WAKES_A_DAY,
	NO_SOONER_MS,
	type ParkDoor,
	readAtWake,
	takeWoken,
	WILL_KEPT_MS,
	type Will,
	WOKEN_WITHIN_MS,
	wakeDue,
	willOf,
} from "../../../lib/mesh/own-wake.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const HOUR = 60 * 60_000;
const OSPREY = "01a15f3a-2255-7463-9909-afa624b025fe";
const TERN = "01a15f3a-2255-7463-9909-afa624b025ff";

let flow: string;
/** The sessions the door asked a wake of, and why. */
let woken: [string, string][];
/** What each session's marker says, for those parked. */
let parked: Map<string, { parkedAt: string; wake: string }>;
const door: ParkDoor = {
	parked: (session) => parked.get(session),
	wake: (session, why) => {
		woken.push([session, why]);
		return true;
	},
};

/** A will of `session` to be woken `hours` before noon. */
const will = (session: string, hours: number): Will => ({
	session,
	cell: "OSPREY",
	since: NOON - 26 * HOUR,
	wakes_at: new Date(NOON - hours * HOUR).toISOString(),
});

/** A marker of a session parked `hours` before noon. */
const parkedFor = (hours: number, wake = "/run/wake") => ({
	parkedAt: new Date(NOON - hours * HOUR).toISOString(),
	wake,
});

/** Every line the machine's fallow record holds. */
const recorded = (): unknown[] =>
	readdirSync(flow)
		.filter((name) => name.endsWith(".jsonl"))
		.flatMap((file) =>
			readFileSync(join(flow, file), "utf8")
				.split("\n")
				.filter((line) => line !== "")
				.map((line) => JSON.parse(line)),
		);

beforeEach(() => {
	flow = mkdtempSync(join(tmpdir(), "own-wake-"));
	woken = [];
	parked = new Map();
});
afterEach(() => {
	rmSync(flow, { recursive: true, force: true });
});

describe("the time a session names to be woken at", () => {
	it("is kept by its session, read back and let go", () => {
		expect(keepWill(flow, will(OSPREY, 1)), "kept").toBe(true);
		expect(willOf(flow, OSPREY)).toEqual(will(OSPREY, 1));

		dropWill(flow, OSPREY);

		expect(willOf(flow, OSPREY)).toBeUndefined();
	});

	it("is not kept under a name that is no session's", () => {
		expect(keepWill(flow, will("../elsewhere", 1)), "refused").toBe(false);
		expect(willOf(flow, "../elsewhere")).toBeUndefined();
	});
});

describe("the log a session woken at its time is read on", () => {
	const stamped = (minutes: number) =>
		new Date(NOON + minutes * 60_000).toISOString();
	const before = {
		type: "message",
		timestamp: stamped(-600),
		message: { role: "assistant", content: "done" },
	};
	const own = ["OSPREY1"];
	/** A delivery of the mesh's, a minute after the wake, put to `to`. */
	const word = (to: string) => ({
		type: "custom_message",
		customType: "mesh",
		timestamp: stamped(1),
		details: { messages: [{ from: "TERN22", to: [to], text: "a word" }] },
	});
	const note = {
		type: "custom_message",
		customType: "mesh",
		timestamp: stamped(1),
	};
	const turn = {
		type: "message",
		timestamp: stamped(2),
		message: { role: "assistant", content: "read" },
	};

	it("is what stood at the wake, where only news and its own turn over it came since", () => {
		const entries = [before, word("#repo/ferries"), note, turn];

		expect(readAtWake(entries, NOON, own)).toEqual([before]);
	});

	it.each<[string, unknown]>([
		["a word put to its own address", word("@OSPREY1")],
		[
			"a line written to it",
			{
				type: "message",
				timestamp: stamped(3),
				message: { role: "user", content: "go on" },
			},
		],
		[
			"a job's result",
			{
				type: "custom_message",
				customType: "job-results",
				timestamp: stamped(3),
			},
		],
	])("is the whole log where %s came since the wake", (_what, came) => {
		const entries = [before, note, turn, came];

		expect(readAtWake(entries, NOON, own)).toEqual(entries);
	});
});

describe("the wake a parked session is given at its time", () => {
	it("goes to the one whose time came first, is kept as a line and stands for its start", () => {
		keepWill(flow, will(OSPREY, 1));
		keepWill(flow, will(TERN, 3));
		parked.set(OSPREY, parkedFor(2)).set(TERN, parkedFor(4));

		const line = wakeDue(flow, NOON, door);

		expect(woken).toEqual([[TERN, ITS_TIME]]);
		expect(line).toEqual({
			kind: "wake",
			session: TERN,
			cell: "OSPREY",
			at: new Date(NOON).toISOString(),
			why: ITS_TIME,
			wakes_at: will(TERN, 3).wakes_at,
			parked_at: parkedFor(4).parkedAt,
		});
		expect(recorded()).toEqual([line]);
		expect(willOf(flow, TERN), "woken once").toBeUndefined();
		expect(
			takeWoken(flow, TERN, NOON + 60_000),
			"its start is its time's",
		).toEqual({});
		expect(
			takeWoken(flow, TERN, NOON + 60_000),
			"and no start after",
		).toBeUndefined();
		expect(willOf(flow, OSPREY), "the other waits its pace").toEqual(
			will(OSPREY, 1),
		);
	});

	it.each<[string, () => void]>([
		["its time has not come", () => keepWill(flow, will(OSPREY, -1))],
		["it is not parked, awake or gone", () => parked.clear()],
		["it parked under an hour ago", () => parked.set(OSPREY, parkedFor(0.5))],
		[
			"its seat names no file to wake it by",
			() => parked.set(OSPREY, parkedFor(2, "")),
		],
		["another session took the pace's turn", () => takeTurn(flow, NOON - 1000)],
		[
			"its will can't be read",
			() => writeFileSync(join(flow, "wakes", `${OSPREY}.json`), "{"),
		],
	])("goes to no session where %s", (_why, arrange) => {
		keepWill(flow, will(OSPREY, 1));
		parked.set(OSPREY, parkedFor(2));
		arrange();

		expect(wakeDue(flow, NOON, door)).toBeUndefined();
		expect(woken).toEqual([]);
		expect(
			takeWoken(flow, OSPREY, NOON),
			"no start is its time's",
		).toBeUndefined();
	});

	// On a worker machine its node wakes it and writes no note here, so
	// a start after the time its own will named is read as that wake.
	it("reads a start on a worker machine after its will's time as its time's, once", () => {
		keepWill(flow, will(OSPREY, 1));

		expect(
			takeWoken(flow, OSPREY, NOON),
			"no note, and no node's",
		).toBeUndefined();
		expect(takeWoken(flow, OSPREY, NOON, true), "its node woke it").toEqual({});
		expect(willOf(flow, OSPREY), "the will is spent").toBeUndefined();
		expect(
			takeWoken(flow, OSPREY, NOON, true),
			"no start after",
		).toBeUndefined();
	});

	it("reads a start on a worker machine before its will's time as no wake at its time", () => {
		keepWill(flow, will(OSPREY, -1));

		expect(
			takeWoken(flow, OSPREY, NOON, true),
			"something else woke it",
		).toBeUndefined();
	});

	it("takes no turn for a seat it can't wake, so a telling still has the pace", () => {
		keepWill(flow, will(OSPREY, 1));
		parked.set(OSPREY, parkedFor(2, ""));

		wakeDue(flow, NOON, door);

		expect(takeTurn(flow, NOON), "the turn is free").toBe(true);
	});

	it("lets go a will a day past its time whose session is not parked", () => {
		keepWill(flow, will(OSPREY, WILL_KEPT_MS / HOUR + 1));
		keepWill(flow, will(TERN, 1));

		wakeDue(flow, NOON, door);

		expect(willOf(flow, OSPREY), "a day past").toBeUndefined();
		expect(willOf(flow, TERN), "an hour past").toEqual(will(TERN, 1));
	});

	it("is the start's only within ten minutes of the wake", () => {
		keepWill(flow, will(OSPREY, 1));
		parked.set(OSPREY, parkedFor(2));
		wakeDue(flow, NOON, door);

		expect(
			takeWoken(flow, OSPREY, NOON + WOKEN_WITHIN_MS),
			"too late",
		).toBeUndefined();
		expect(takeWoken(flow, OSPREY, NOON + 1000), "and taken").toBeUndefined();
	});

	it("goes to no more sessions in a UTC day than the machine's most", () => {
		for (let nth = 0; nth < MOST_TIMED_WAKES_A_DAY + 1; nth++) {
			keepWill(flow, will(OSPREY, 1));
			parked.set(OSPREY, parkedFor(2));
			wakeDue(flow, NOON + nth * PACE_MS, door);
		}

		expect(woken).toHaveLength(MOST_TIMED_WAKES_A_DAY);
		expect(willOf(flow, OSPREY), "the one past the most waits").toEqual(
			will(OSPREY, 1),
		);
	});

	it("leaves the will where its holder could not be asked", () => {
		keepWill(flow, will(OSPREY, 1));
		parked.set(OSPREY, parkedFor(2));

		const line = wakeDue(flow, NOON, { ...door, wake: () => false });

		expect(line).toBeUndefined();
		expect(willOf(flow, OSPREY)).toEqual(will(OSPREY, 1));
		expect(
			takeWoken(flow, OSPREY, NOON),
			"no start is its time's",
		).toBeUndefined();
		expect(recorded()).toEqual([]);
	});

	it("is given no sooner than an hour after the park", () => {
		expect(NO_SOONER_MS).toBe(HOUR);
	});
});
