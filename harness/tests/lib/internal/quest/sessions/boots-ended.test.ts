/**
 * Which sessions the ends of boots took and restore still offers back:
 * each until it is back, the person lets it go or its hypha does,
 * whatever boots come between.
 */

import { describe, expect, it } from "vitest";
import {
	type BootsEnded,
	bootsSeen,
	lastBootSessions,
	NO_BOOTS,
	offeredBack,
} from "../../../../../lib/internal/quest/sessions/boots-ended.ts";
import {
	closeRecord,
	openRecord,
	pruneRecords,
	reopenRecord,
	type SessionRecord,
} from "../../../../../lib/internal/quest/sessions/session-registry.ts";

const OPENED = new Date("2026-10-28T08:00:00Z");

/** A session running in `boot`. */
const ranIn = (sessionId: string, boot: string, questId?: string) =>
	openRecord({
		sessionId,
		instanceId: `inst-${sessionId}`,
		cwd: `/work/${sessionId}`,
		...(questId ? { questId } : {}),
		process: { hostId: "here", pid: 1, startToken: "t", bootToken: boot },
		now: OPENED,
	});

/** A session that ran in `boot` and ended as `reason` at `at`. */
const ended = (
	sessionId: string,
	boot: string,
	reason: "died" | "signalled" | "quit" | "parked",
	at: string,
	questId?: string,
) => closeRecord(ranIn(sessionId, boot, questId), reason, new Date(at));

/** A session brought back in `boot`. */
const backIn = (record: SessionRecord, boot: string) =>
	reopenRecord(record, {
		instanceId: "inst-back",
		process: { hostId: "here", pid: 2, startToken: "t", bootToken: boot },
	});

const ids = (records: readonly SessionRecord[]) =>
	records.map((record) => record.sessionId);

/** The first boot's end: one lost with it, one asleep, one lost hours before. */
const FIRST = [
	ended("cut-off", "first", "signalled", "2026-10-29T01:00:00Z"),
	ended("asleep", "first", "parked", "2026-10-28T21:00:00Z"),
	ended("crashed-midway", "first", "died", "2026-10-28T20:00:00Z"),
	ended("quit", "first", "quit", "2026-10-29T00:50:00Z"),
];

/** What the second boot reads of the first, and so keeps. */
const inSecond = bootsSeen(NO_BOOTS, FIRST, "second");

/** The second boot's end, with nothing of the first's brought back. */
const SECOND = [
	...FIRST,
	ended("lost-again", "second", "signalled", "2026-10-30T09:00:00Z"),
];
const inThird = bootsSeen(inSecond, SECOND, "third");

describe("the sessions boots' ends took", () => {
	it("offers what the last boot's end took, and nothing lost before it", () => {
		const found = lastBootSessions(FIRST, "second", inSecond);

		expect(found.boot).toBe("first");
		expect(ids(found.offered)).toEqual(["cut-off"]);
		expect(ids(found.parked)).toEqual(["asleep"]);
		expect(ids(found.older)).toEqual(["crashed-midway"]);
	});

	it("loses none of a boot's offer to a second boot before they are back", () => {
		const found = lastBootSessions(SECOND, "third", inThird);

		expect(found.boot, "the file names the boot that ended last").toBe(
			"second",
		);
		expect(ids(found.offered)).toEqual(["lost-again", "cut-off"]);
		expect(ids(found.parked)).toEqual(["asleep"]);
		expect(ids(found.older)).toEqual(["crashed-midway"]);
	});

	it("loses none of it to a third boot in which no session ran", () => {
		const inFourth = bootsSeen(inThird, SECOND, "fourth");
		const found = lastBootSessions(SECOND, "fourth", inFourth);

		expect(ids(found.offered)).toEqual(["lost-again", "cut-off"]);
		expect(ids(found.parked)).toEqual(["asleep"]);
	});

	it("offers a session once, by the boot that last took it, and none that is back", () => {
		const [cutOff, asleep, ...rest] = FIRST as [
			SessionRecord,
			SessionRecord,
			...SessionRecord[],
		];
		const records = [
			closeRecord(
				backIn(cutOff, "second"),
				"signalled",
				new Date("2026-10-30T09:00:00Z"),
			),
			backIn(asleep, "third"),
			...rest,
		];
		const boots = bootsSeen(inSecond, records, "third");
		const found = lastBootSessions(records, "third", boots);

		expect(ids(found.offered)).toEqual(["cut-off"]);
		expect(found.offered[0]?.process?.bootToken).toBe("second");
		expect(found.parked, "one running again is offered no more").toEqual([]);
	});

	it("keeps a boot's end where it was once the sessions that ran to it are back", () => {
		// The first pi to start after a boot may be the one session that
		// ran to its end: read from the rest alone, the boot would seem
		// to end hours earlier, at a crash nobody brought back.
		const [cutOff, , crashed] = FIRST as [
			SessionRecord,
			SessionRecord,
			SessionRecord,
		];
		const records = [backIn(cutOff, "second"), crashed];

		const found = lastBootSessions(
			records,
			"second",
			bootsSeen(NO_BOOTS, records, "second"),
		);

		expect(found.boot).toBe("first");
		expect(found.offered).toEqual([]);
		expect(ids(found.older)).toEqual(["crashed-midway"]);
	});

	it("keeps naming the boot that ended, rather than an older one, once all are back", () => {
		const records = FIRST.map((record) => backIn(record, "second"));
		const older = ended("old", "zeroth", "signalled", "2026-10-20T01:00:00Z");

		const boots = bootsSeen(inSecond, [...records, older], "second");
		const found = lastBootSessions([...records, older], "second", boots);

		expect(found.boot).toBe("first");
		expect(found.offered).toEqual([]);
	});

	it("lets go for good the boots the person put off, once another boot ends", () => {
		// The person put off the first boot's offer while it was the one
		// shown; where it is shown keeps only the last boot put off.
		const word = { putOff: "first" };
		const boots = bootsSeen(inSecond, SECOND, "third", { word });
		const found = lastBootSessions(SECOND, "third", boots);

		expect(ids(found.offered)).toEqual(["lost-again"]);
		expect(found.parked).toEqual([]);
		expect(ids(found.older).sort()).toEqual(["crashed-midway", "cut-off"]);

		// A put-off since moved to another boot leaves it let go.
		const later = bootsSeen(boots, SECOND, "fourth", {
			word: { putOff: "other" },
		});
		expect(ids(lastBootSessions(SECOND, "fourth", later).offered)).toEqual([
			"lost-again",
		]);
	});

	it("leaves the boot shown now to whoever shows it, put off or not", () => {
		const boots = bootsSeen(inSecond, FIRST, "second", {
			word: { putOff: "first" },
		});

		expect(ids(lastBootSessions(FIRST, "second", boots).offered)).toEqual([
			"cut-off",
		]);
	});

	it("offers no more a session the person forgot, whatever boots follow", () => {
		const word = { forgotten: ["cut-off", "asleep"] };
		const boots = bootsSeen(inSecond, SECOND, "third", { word });

		const found = lastBootSessions(SECOND, "third", boots);
		expect(ids(found.offered)).toEqual(["lost-again"]);
		expect(found.parked).toEqual([]);

		const later = bootsSeen(boots, SECOND, "fourth");
		expect(ids(lastBootSessions(SECOND, "fourth", later).offered)).toEqual([
			"lost-again",
		]);
	});

	it("has a sealed hypha let go what an earlier boot lost, never what the last did", () => {
		const records = [
			ended("early", "first", "signalled", "2026-10-29T01:00:00Z", "QEST-A"),
			ended("late", "second", "signalled", "2026-10-30T09:00:00Z", "QEST-A"),
		];
		const boots = bootsSeen(
			bootsSeen(NO_BOOTS, records.slice(0, 1), "second"),
			records,
			"third",
		);

		const found = lastBootSessions(records, "third", boots, () => false);

		expect(ids(found.offered)).toEqual(["late"]);
		expect(ids(found.older)).toEqual(["early"]);
	});

	it("forgets a boot once nothing it took is left to offer", () => {
		// Only the boot read as the last before this one is kept past that.
		const records = SECOND.filter((record) => record.sessionId === "quit");

		const boots = bootsSeen(inThird, records, "fourth");

		expect(Object.keys(boots.boots)).toEqual(["first"]);
		expect(Object.keys(bootsSeen(inThird, [], "fourth").boots)).toEqual([]);
	});

	it("offers nothing when this boot can't be told from the last", () => {
		const found = lastBootSessions(SECOND, undefined, inThird);

		expect(found.offered).toEqual([]);
		expect(found.parked).toEqual([]);
		expect(found.older).toHaveLength(3);
	});

	it("says of one record whether it is still offered", () => {
		const offered = (id: string, boots: BootsEnded = inThird) =>
			offeredBack(
				SECOND.find((record) => record.sessionId === id) as SessionRecord,
				"third",
				boots,
			);

		expect(offered("cut-off"), "lost at the first boot's end").toBe(true);
		expect(offered("asleep"), "parked through a boot's end").toBe(true);
		expect(offered("lost-again"), "lost at the second's end").toBe(true);
		expect(offered("crashed-midway"), "lost before its boot ended").toBe(false);
		expect(offered("quit"), "closed on purpose").toBe(false);
		expect(offered("cut-off", NO_BOOTS), "of a boot nobody read").toBe(false);
	});
});

describe("forgetting old records", () => {
	it("keeps the record of a session still offered, however old", () => {
		const { kept, dropped } = pruneRecords(SECOND, {
			now: new Date("2026-12-31T00:00:00Z"),
			retentionDays: 30,
			keeps: (record) => offeredBack(record, "third", inThird),
		});

		expect(ids(kept).sort()).toEqual(["asleep", "cut-off", "lost-again"]);
		expect(ids(dropped).sort()).toEqual(["crashed-midway", "quit"]);
	});
});
