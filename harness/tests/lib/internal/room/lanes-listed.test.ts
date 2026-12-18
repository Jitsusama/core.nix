/**
 * How a session folder under a room's trees is judged from what the
 * node and the harness's records say of its sessions: ended only
 * where a record says every one of them ended, living where one
 * lives, and not known otherwise, with a line for each in the list;
 * and which of the folders not known no record speaks for.
 */

import { describe, expect, it } from "vitest";
import {
	laneJudged,
	laneLine,
	type SessionRead,
	sessionJudged,
} from "../../../../lib/internal/room/lanes-listed.ts";

const ONE = "01a24551-25de-7528-af05-ab00eba482f1";
const TWO = "01a25d87-c885-7bb6-b577-9c3e92a86aed";
const FOLDER = "/room/trees/abc123-1205082752-3b885b54";

/** A session as the records read it, nothing said of it unless given. */
const read = (id: string, over: Partial<SessionRead> = {}): SessionRead => ({
	id,
	harness: { hyphae: [] },
	...over,
});

describe("a session of a folder under a room's trees", () => {
	it("ended where the node says it ended here", () => {
		expect(sessionJudged(read(ONE, { node: "ended" }))).toEqual({
			id: ONE,
			is: "ended",
			by: "the node says it ended here",
		});
	});

	it.each([
		["runs", "the node says it runs"],
		["parked", "the node says it is parked"],
		["carried", "the node says it was carried to another machine"],
	] as const)("lives where the node says it %s", (node, by) => {
		const sealed = { hyphae: [{ id: "QEST-1-AAAAAA", sealed: true }] };
		expect(sessionJudged(read(ONE, { node, harness: sealed }))).toEqual({
			id: ONE,
			is: "lives",
			by,
		});
	});

	it("ended where the node says nothing of it and every hypha that names it is sealed", () => {
		const harness = {
			record: "closed" as const,
			hyphae: [
				{ id: "QEST-1-AAAAAA", sealed: true },
				{ id: "QEST-1-BBBBBB", sealed: true },
			],
		};
		expect(sessionJudged(read(ONE, { node: "unknown", harness }))).toEqual({
			id: ONE,
			is: "ended",
			by: "the node says nothing of it, and the records of QEST-1-AAAAAA and QEST-1-BBBBBB, the hyphae that name it, say each is sealed",
		});
	});

	it.each([
		["one hypha that names it is not sealed", "closed", [true, false]],
		["its own record here was never closed", "open", [true]],
		["its own record here says it is parked", "parked", [true]],
		["no hypha's record names it", "closed", []],
	] as const)(
		"is not known where the node says nothing of it and %s",
		(_why, record, seals) => {
			const harness = {
				record,
				hyphae: seals.map((sealed, at) => ({ id: `QEST-1-HYPH${at}`, sealed })),
			};
			expect(sessionJudged(read(ONE, { harness })).is).toBe("unknown");
		},
	);
});

describe("a session no record speaks for", () => {
	it.each([
		["this machine keeps no record of its own for it", undefined],
		["its own record here is closed", "closed"],
	] as const)(
		"is one the node says nothing of, no hypha's record names, and %s",
		(_why, record) => {
			const harness = { hyphae: [], ...(record ? { record } : {}) };

			expect(sessionJudged(read(ONE, { node: "unknown", harness }))).toEqual({
				id: ONE,
				is: "unknown",
				by: "the node says nothing of it, and no hypha's record here names it",
				unrecorded: true,
			});
		},
	);

	it.each([
		["its own record here was never closed", "open", []],
		["its own record here says it is parked", "parked", []],
		["a hypha that is not sealed names it", "closed", [false]],
		["one hypha of two that name it is not sealed", undefined, [true, false]],
	] as const)("is none where %s", (_why, record, seals) => {
		const harness = {
			...(record ? { record } : {}),
			hyphae: seals.map((sealed, at) => ({ id: `QEST-1-HYPH${at}`, sealed })),
		};

		const judged = sessionJudged(read(ONE, { node: "unknown", harness }));

		expect(judged.is).toBe("unknown");
		expect(judged.unrecorded).toBeUndefined();
	});

	it.each(["runs", "parked", "carried", "ended"] as const)(
		"is none the node says %s",
		(node) => {
			expect(sessionJudged(read(ONE, { node })).unrecorded).toBeUndefined();
		},
	);
});

describe("a folder no record speaks for", () => {
	it("is one no record names a session for", () => {
		expect(laneJudged(FOLDER, [])).toMatchObject({
			is: "not known",
			unrecorded: true,
		});
	});

	it("is one every session of which ended or is a session no record speaks for", () => {
		const judged = laneJudged(FOLDER, [
			read(ONE, { node: "ended" }),
			read(TWO, { node: "unknown" }),
		]);

		expect(judged).toMatchObject({ is: "not known", unrecorded: true });
	});

	it.each([
		["lives", { node: "parked" }],
		[
			"a hypha not sealed names",
			{ harness: { hyphae: [{ id: "QEST-1-AAAAAA", sealed: false }] } },
		],
		[
			"has a record here never closed",
			{ harness: { hyphae: [], record: "open" } },
		],
	] as const)(
		"is none where one of its sessions %s, though no record speaks for another",
		(_why, over) => {
			const judged = laneJudged(FOLDER, [
				read(ONE, { node: "unknown" }),
				read(TWO, over),
			]);

			expect(judged.unrecorded).toBeUndefined();
		},
	);

	it("is none where every session of it ended", () => {
		const judged = laneJudged(FOLDER, [read(ONE, { node: "ended" })]);

		expect(judged.unrecorded).toBeUndefined();
	});

	it("is none where the records or the node weren't read whole, whatever was read", () => {
		const unread = "the node couldn't be asked";

		expect(laneJudged(FOLDER, [], unread).unrecorded).toBeUndefined();
		expect(
			laneJudged(FOLDER, [read(ONE, { node: "unknown" })], unread).unrecorded,
		).toBeUndefined();
	});
});

describe("a folder under a room's trees", () => {
	it("is an ended session's where every session its records name ended", () => {
		const judged = laneJudged(FOLDER, [
			read(ONE, { node: "ended" }),
			read(TWO, { node: "ended" }),
		]);

		expect(judged.is).toBe("ended");
		expect(judged.sessions.map((one) => one.is)).toEqual(["ended", "ended"]);
	});

	it("is a living session's where one of its sessions lives, though the rest ended", () => {
		const judged = laneJudged(FOLDER, [
			read(ONE, { node: "ended" }),
			read(TWO, { node: "parked" }),
		]);

		expect(judged.is).toBe("lives");
		expect(judged.why).toContain(`session ${TWO}`);
	});

	it("is not known where no record names a session that began in it", () => {
		const judged = laneJudged(FOLDER, []);

		expect(judged.is).toBe("not known");
		expect(judged.why).toBe(
			"no record on this machine names a session that began in it",
		);
	});

	it("is not known where one of its sessions can't be told ended, though the rest ended", () => {
		const judged = laneJudged(FOLDER, [
			read(ONE, { node: "ended" }),
			read(TWO, { node: "unknown" }),
		]);

		expect(judged.is).toBe("not known");
		expect(judged.why).toContain(`session ${TWO}`);
	});

	it("is not known, whatever its sessions' records say, where a reading failed", () => {
		const judged = laneJudged(
			FOLDER,
			[read(ONE, { node: "ended" })],
			"the node couldn't be asked",
		);

		expect(judged.is).toBe("not known");
		expect(judged.why).toBe("the node couldn't be asked");
	});

	it("has a line naming its sessions, what stands in it, its bytes and what came of it", () => {
		const judged = laneJudged(FOLDER, [read(ONE, { node: "ended" })]);

		const line = laneLine({
			...judged,
			stands: "nobody",
			bytes: 4096,
			more: true,
			came: "taken",
		});

		expect(line.split("\t")).toEqual([
			FOLDER,
			"ended",
			"over 4096 bytes",
			`sessions: ${ONE} ended (the node says it ended here)`,
			"stands in it: nobody",
			"every session that began in it ended",
			"taken",
		]);
	});

	it("says in its line that no session is told and that its bytes weren't counted", () => {
		const line = laneLine({ ...laneJudged(FOLDER, []), stands: "not read" });

		expect(line.split("\t").slice(2, 5)).toEqual([
			"bytes not counted",
			"sessions: none told",
			"stands in it: not read",
		]);
	});
});
