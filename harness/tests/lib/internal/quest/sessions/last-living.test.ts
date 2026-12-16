/**
 * When a hypha last had a living session, as one machine reads it: by
 * its own records for the sessions it holds one of, and by `started`
 * alone for the rest.
 */

import { describe, expect, it } from "vitest";
import {
	lastLivingSession,
	type RecordSeen,
} from "../../../../../lib/internal/quest/sessions/last-living.ts";
import {
	closeRecord,
	openRecord,
	switchQuest,
} from "../../../../../lib/internal/quest/sessions/session-registry.ts";
import type { QuestSession } from "../../../../../lib/quest/types.ts";

const HYPHA = "QEST-20261101-AAAAAA";
const OTHER = "QEST-20261101-BBBBBB";

/** The day the hypha began, and the end of it, from which it counts. */
const BEGAN = "2026-11-01";
const BEGAN_ENDS = Date.parse("2026-11-02T00:00:00.000Z");

const OPENED = new Date("2026-11-03T09:00:00.000Z");
const LEFT = new Date("2026-11-05T12:00:00.000Z");
const CLOSED = new Date("2026-11-08T17:30:00.000Z");
const BEAT = "2026-11-20T08:15:00.000Z";

/** A record of session `id`, opened on the hypha. */
function opened(id = "sess-1", questId: string | undefined = HYPHA) {
	return openRecord({
		sessionId: id,
		instanceId: "inst-1",
		cwd: "/work",
		questId,
		now: OPENED,
	});
}

/** A session as a README lists it. */
function listed(
	id: string,
	started: string | undefined,
	status: QuestSession["status"] = "detached",
): QuestSession {
	return { id, status, ...(started === undefined ? {} : { started }) };
}

/** When the hypha, listing `sessions`, last had a living one, by `seen`. */
function last(
	sessions: readonly QuestSession[],
	seen: readonly RecordSeen[] = [],
): number {
	return lastLivingSession({ id: HYPHA, started: BEGAN, sessions }, seen);
}

describe("when a hypha last had a living session", () => {
	it("is the end of the day it began, where it lists no session", () => {
		expect(last([])).toBe(BEGAN_ENDS);
	});

	it("is its record's last heartbeat, for a session whose record stands open on it", () => {
		const seen = [{ record: opened(), heartbeatAt: BEAT }];

		expect(last([listed("sess-1", OPENED.toISOString(), "active")], seen)).toBe(
			Date.parse(BEAT),
		);
	});

	it("is its record's close, a park among them, though the file was touched since", () => {
		const quit = closeRecord(opened(), "quit", CLOSED);
		const parked = closeRecord(opened(), "parked", CLOSED);

		for (const record of [quit, parked]) {
			expect(
				last(
					[listed("sess-1", OPENED.toISOString(), "active")],
					[{ record, heartbeatAt: BEAT }],
				),
				record.endReason,
			).toBe(CLOSED.getTime());
		}
	});

	it("is when a session left it for another hypha, however long that session lives on", () => {
		const record = switchQuest(opened(), OTHER, LEFT);

		expect(
			last(
				[listed("sess-1", OPENED.toISOString())],
				[{ record, heartbeatAt: BEAT }],
			),
		).toBe(LEFT.getTime());
	});

	it("counts a record that names it though its README lists no such session", () => {
		expect(last([], [{ record: opened("unlisted"), heartbeatAt: BEAT }])).toBe(
			Date.parse(BEAT),
		);
	});

	it("is when a session with no record here started, whatever its status reads", () => {
		const started = "2026-11-10T10:00:00.000Z";

		for (const status of ["active", "detached"] as const) {
			expect(last([listed("far", started, status)]), status).toBe(
				Date.parse(started),
			);
		}
	});

	it("is the latest any session shows", () => {
		const record = closeRecord(opened(), "quit", CLOSED);

		expect(
			last(
				[
					listed("sess-1", OPENED.toISOString()),
					listed("far", "2026-11-12T10:00:00.000Z", "active"),
					listed("older", "2026-11-02T10:00:00.000Z"),
				],
				[{ record, heartbeatAt: BEAT }],
			),
		).toBe(Date.parse("2026-11-12T10:00:00.000Z"));
	});

	it("is its record's last heartbeat, for a session attached by hand beside the hypha it has loaded", () => {
		const seen = [{ record: opened("sess-1", OTHER), heartbeatAt: BEAT }];
		const started = OPENED.toISOString();

		expect(last([listed("sess-1", started, "active")], seen)).toBe(
			Date.parse(BEAT),
		);
		expect(
			last([listed("sess-1", started)], seen),
			"once it is detached, by when it started",
		).toBe(OPENED.getTime());
	});

	it("is its record's last heartbeat, for a session attached again to a hypha it once left", () => {
		const record = switchQuest(opened(), OTHER, LEFT);
		const seen = [{ record, heartbeatAt: BEAT }];

		expect(last([listed("sess-1", OPENED.toISOString(), "active")], seen)).toBe(
			Date.parse(BEAT),
		);
	});

	it("is never, for an attached session with no record that the caller says may still run here", () => {
		const asked: string[] = [];
		const at = (
			status: QuestSession["status"],
			runs: boolean,
			seen: RecordSeen[] = [],
		): number =>
			lastLivingSession(
				{
					id: HYPHA,
					started: BEGAN,
					sessions: [listed("sess-1", OPENED.toISOString(), status)],
				},
				seen,
				(session) => {
					asked.push(session.id);
					return runs;
				},
			);

		expect(at("active", true)).toBe(Number.POSITIVE_INFINITY);
		expect(at("active", false), "one that runs no more").toBe(OPENED.getTime());
		expect(asked).toEqual(["sess-1", "sess-1"]);
		expect(at("detached", true), "a detached one").toBe(OPENED.getTime());
		expect(
			at("active", true, [{ record: opened(), heartbeatAt: BEAT }]),
			"one with a record, which says it",
		).toBe(Date.parse(BEAT));
		expect(asked, "neither of which is asked after").toHaveLength(2);
	});

	it("is never, so the hypha keeps what it claims, where a date can't be read", () => {
		expect(last([listed("undated", undefined)])).toBe(Number.POSITIVE_INFINITY);
		expect(last([listed("odd", "last Tuesday")])).toBe(
			Number.POSITIVE_INFINITY,
		);
		expect(
			lastLivingSession({ id: HYPHA, started: "soon", sessions: [] }, []),
		).toBe(Number.POSITIVE_INFINITY);
		expect(
			last([], [{ record: { ...opened(), openedAt: "then" } }]),
			"a record with no heartbeat and no opening to read",
		).toBe(Number.POSITIVE_INFINITY);
	});
});
