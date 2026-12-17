/**
 * Which hyphae stand open with nobody alive, as one machine reads it:
 * active, holding something here, no cell present on it or under it,
 * and a day with no living session.
 */

import { describe, expect, it } from "vitest";
import type { RecordSeen } from "../../../../../lib/internal/quest/sessions/last-living.ts";
import {
	type HyphaOpen,
	NOBODY_ALIVE_MS,
	openWithNobodyAlive,
} from "../../../../../lib/internal/quest/sessions/left-open.ts";
import {
	closeRecord,
	openRecord,
} from "../../../../../lib/internal/quest/sessions/session-registry.ts";

const LEFT = "QEST-20261101-AAAAAA";
const UNDER = "QEST-20261101-BBBBBB";

const NOW = Date.parse("2026-12-16T12:00:00.000Z");
const OVER_A_DAY_AGO = new Date(NOW - NOBODY_ALIVE_MS - 60_000);
const INSIDE_THE_DAY = new Date(NOW - NOBODY_ALIVE_MS + 60_000);

/** A hypha begun 1 November, active and holding a tree here. */
function hypha(more: Partial<HyphaOpen> = {}): HyphaOpen {
	return {
		id: LEFT,
		status: "active",
		started: "2026-11-01",
		holdsHere: true,
		sessions: [],
		...more,
	};
}

/** A record of a session on the hypha `quest`, closed at `closed`. */
function closedOn(quest: string, closed: Date): RecordSeen {
	const record = closeRecord(
		openRecord({
			sessionId: "sess-1",
			instanceId: "inst-1",
			cwd: "/work",
			questId: quest,
			now: new Date("2026-11-03T09:00:00.000Z"),
		}),
		"quit",
		closed,
	);
	return { record, heartbeatAt: closed.toISOString() };
}

/** The hyphae named of `hyphae`, by the records `seen` and the cells on `loaded`. */
function named(
	hyphae: readonly HyphaOpen[],
	seen: readonly RecordSeen[] = [],
	loaded: readonly string[] = [],
): string[] {
	return openWithNobodyAlive(hyphae, seen, loaded, NOW);
}

describe("a hypha open with nobody alive", () => {
	it("is an active one holding something here, its last session over a day gone", () => {
		expect(named([hypha()], [closedOn(LEFT, OVER_A_DAY_AGO)])).toEqual([LEFT]);
	});

	it("is not one whose session ended inside the day", () => {
		expect(named([hypha()], [closedOn(LEFT, INSIDE_THE_DAY)])).toEqual([]);
	});

	it("is not one a cell present on the mesh has loaded", () => {
		expect(named([hypha()], [closedOn(LEFT, OVER_A_DAY_AGO)], [LEFT])).toEqual(
			[],
		);
	});

	it("is not one above a hypha a cell present has loaded", () => {
		const under = hypha({ id: UNDER, parent: LEFT, holdsHere: false });

		expect(named([hypha(), under], [], [UNDER])).toEqual([]);
	});

	it("is not one this machine holds nothing for", () => {
		expect(named([hypha({ holdsHere: false })])).toEqual([]);
	});

	it("is not one put down or sealed by somebody's word", () => {
		const put = ["paused", "blocked", "concluded", "retired"].map((status) =>
			hypha({ status }),
		);

		expect(named(put)).toEqual([]);
	});

	it("is not one rested by a word, at a growth below the working ones", () => {
		const rested = ["queued", "bench", "someday"].map((priority) =>
			hypha({ priority }),
		);

		expect(named(rested)).toEqual([]);
		expect(named([hypha({ priority: "driving" })])).toEqual([LEFT]);
		expect(named([hypha({ priority: "active" })])).toEqual([LEFT]);
	});

	it("is not one made today, which has had no session yet", () => {
		expect(named([hypha({ started: "2026-12-16" })])).toEqual([]);
	});

	it("ends its walk up where a hypha names itself above itself", () => {
		const loop = hypha({ id: UNDER, parent: UNDER });

		expect(named([hypha(), loop], [], [UNDER])).toEqual([LEFT]);
	});
});
