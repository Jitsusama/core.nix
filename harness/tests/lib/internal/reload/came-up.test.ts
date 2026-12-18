/**
 * Whether a session that asked to be started again came up, as its
 * log says it, counted for each harness laid.
 */

import { describe, expect, it } from "vitest";
import {
	CAME_UP,
	cameUpOn,
	commitOf,
	countByLaid,
	LONG_DOWN_MS,
	ON_A_TREE,
	RestartsRead,
	sayCount,
} from "../../../../lib/internal/reload/came-up.ts";
import {
	OWN_START_WITHIN_MS,
	RESTARTING,
} from "../../../../lib/internal/reload/started-again.ts";

const NOON = Date.parse("2026-12-17T12:00:00Z");
const NEW = "/store/abc-harness-0.1.0-57b8dfe4";
const OLD = "/store/def-harness-0.1.0-366ccb2f";

/** A time `ms` after noon, as an entry says it. */
const at = (ms: number) => new Date(NOON + ms).toISOString();

/** The entry a session writes as it asks for its start, `ms` after noon. */
const asking = (ms: number, more: Record<string, unknown> = {}) => ({
	type: "custom",
	customType: RESTARTING,
	data: { laid: NEW, from: OLD, at: at(ms), ...more },
});

/** The mark a pi running `runs` writes `ms` after noon, for the ask at `asked`. */
const mark = (ms: number, asked: number, runs = NEW) => ({
	type: "custom",
	customType: CAME_UP,
	data: { laid: NEW, runs, asked: at(asked), at: at(ms) },
});

const turn = { type: "message", message: { role: "user" } };
const parting = { type: "custom", customType: "mesh-leases-kept", data: {} };

/** What a log of `entries` says of its starts, judged `ms` after noon. */
function read(entries: readonly unknown[], ms: number) {
	const log = new RestartsRead();
	for (const entry of entries) log.take(JSON.stringify(entry));
	return log.done(NOON + ms).map((one) => one.became);
}

describe("the mark a pi writes as it comes up", () => {
	it("answers the newest ask, naming both harnesses", () => {
		const branch = [asking(-60_000), mark(-50_000, -60_000), asking(0)];

		expect(cameUpOn(branch, NEW, NOON + 3_000, NOON + 9_000)).toEqual({
			laid: NEW,
			runs: NEW,
			asked: at(0),
			at: at(9_000),
		});
	});

	it("keeps how long the session was down, from the bound on", () => {
		const branch = [asking(0)];
		const up = (ms: number) => cameUpOn(branch, NEW, NOON + 3_000, NOON + ms);

		expect(up(LONG_DOWN_MS - 1), "inside it, the mark as it was").toEqual({
			laid: NEW,
			runs: NEW,
			asked: at(0),
			at: at(LONG_DOWN_MS - 1),
		});
		expect(up(LONG_DOWN_MS)?.downMs, "at it").toBe(LONG_DOWN_MS);
		expect(up(9_424_991)?.downMs, "hours past it").toBe(9_424_991);
	});

	it.each<[string, unknown[], number]>([
		["the log asked for no start", [turn], NOON],
		[
			"the pi began before the ask, as the one that asked",
			[asking(0)],
			NOON - 1,
		],
		["the ask is answered already", [asking(0), mark(5_000, 0)], NOON + 9_000],
		[
			"the ask says the session stayed",
			[asking(0, { stayed: true })],
			NOON + 1,
		],
		["the ask names no time", [asking(0, { at: undefined })], NOON + 1],
		["the ask names no harness", [asking(0, { laid: undefined })], NOON + 1],
	])("is not written where %s", (what, branch, began) => {
		expect(cameUpOn(branch, NEW, began, NOON + 10_000), what).toBeUndefined();
	});
});

describe("what became of each start a log asked for", () => {
	it.each<[string, string, unknown[], number]>([
		[
			"came-up",
			"a mark names the harness asked for",
			[asking(0), parting, mark(4_000, 0)],
			0,
		],
		[
			"another",
			"a mark names another harness",
			[asking(0), mark(4_000, 0, OLD)],
			0,
		],
		[
			"late",
			"a mark came past a start's own time",
			[asking(0), mark(OWN_START_WITHIN_MS, 0)],
			0,
		],
		[
			"stayed",
			"the session said its quit didn't hold",
			[asking(0), asking(100, { stayed: true })],
			0,
		],
		[
			"went-on",
			"a turn follows with no mark",
			[asking(0), turn],
			OWN_START_WITHIN_MS,
		],
		[
			"never",
			"nothing but its parting follows",
			[asking(0), parting],
			OWN_START_WITHIN_MS,
		],
		[
			"coming",
			"it was asked too lately to judge",
			[asking(0), parting],
			OWN_START_WITHIN_MS - 1,
		],
	])("says %s where %s", (became, what, entries, ms) => {
		expect(read(entries, ms), what).toEqual([became]);
	});

	it("reads a second ask with no start between as the same pi going on", () => {
		const entries = [asking(0), asking(60_000), mark(64_000, 60_000)];

		expect(read(entries, 120_000)).toEqual(["went-on", "came-up"]);
	});

	it("counts a start asked onto a tree apart from any harness laid", () => {
		const onto = {
			asked: { reason: "to try it", tree: "/trees/mine/harness" },
		};
		const log = new RestartsRead();
		log.take(JSON.stringify(asking(0, onto)));
		log.take(JSON.stringify(mark(4_000, 0, "/trees/mine/harness")));

		expect(log.done(NOON)).toEqual([
			{ laid: ON_A_TREE, asked: at(0), became: "came-up" },
		]);
	});

	it("reads past a line a dying pi cut short", () => {
		const log = new RestartsRead();
		log.take(JSON.stringify(asking(0)));
		log.take(`{"type":"custom","customType":"${CAME_UP}","da`);
		log.take(JSON.stringify(mark(4_000, 0)));

		expect(log.done(NOON).map((one) => one.became)).toEqual(["came-up"]);
	});
});

describe("the count for each harness laid", () => {
	const restart = (laid: string, ms: number, became: "came-up" | "never") => ({
		laid,
		asked: at(ms),
		became,
	});

	it("names a harness by the commit its folder's name ends on", () => {
		expect(commitOf(NEW)).toBe("57b8dfe4");
	});

	it("counts each harness apart, the first asked first", () => {
		const counts = countByLaid([
			restart("57b8dfe4", 9_000, "never"),
			restart("366ccb2f", 0, "came-up"),
			restart("57b8dfe4", 5_000, "came-up"),
		]);

		expect(counts.map((one) => [one.laid, one.begun, one.never])).toEqual([
			["366ccb2f", 1, 0],
			["57b8dfe4", 2, 1],
		]);
		expect(counts.map(sayCount)).toEqual([
			"366ccb2f: 1 restart begun: 1 came up on it.",
			"57b8dfe4: 2 restarts begun: 1 came up on it, 1 never came up.",
		]);
	});

	it("says a harness no pi wrote a mark on is not read", () => {
		const [count] = countByLaid([restart("366ccb2f", 0, "never")]);

		expect(count && sayCount(count)).toBe(
			"366ccb2f: 1 restart begun; not read, since no pi that came up on it wrote its mark, as a harness from before the mark writes none.",
		);
	});
});
