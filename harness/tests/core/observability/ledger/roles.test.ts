/**
 * The role a session was started under, kept once on the session's row
 * in either shape a ledger stands in, and what spend by role says of
 * it: a session started under none says so, a turn two sessions' logs
 * hold is counted once, and neither a shedding nor a change of the
 * ledger's shape loses a role.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { openDb } from "../../../../lib/core/internal/sqlite/db.ts";
import {
	numberLedger,
	openTurnStore,
	shedLedger,
	type TurnStore,
} from "../../../../lib/core/observability/ledger/index.ts";
import { NOON, readRows, turnAged } from "./aged.ts";
import { toOlderShape } from "./older-shape.ts";

let dir: string;
let path: string;
let store: TurnStore;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "ledger-roles-"));
	path = join(dir, "ledger.db");
});

afterEach(async () => {
	await store.close();
	rmSync(dir, { recursive: true, force: true });
});

/** A ledger in the shape named, opened as a session opens it. */
async function ledgerIn(shape: "first" | "numbered"): Promise<TurnStore> {
	const made = await openTurnStore(path);
	await made.close();
	if (shape === "numbered") await numberLedger(path);
	return await openTurnStore(path);
}

/** A session's row as a log's scan gives it, which says nothing of a role. */
const session = (sessionId: string) => ({
	sessionId,
	cwd: null,
	repo: null,
	quest: null,
	firstSeen: null,
	lastSeen: null,
});

/** The role each session's row holds, as the ledger keeps it. */
const kept = () =>
	readRows<{ session_id: string; role: string | null }>(
		path,
		"SELECT session_id, role FROM sessions ORDER BY session_id",
	);

/**
 * Take the role's column from the ledger under the store that holds
 * it open, as a harness from before roles does in writing it anew.
 */
async function losesRoles(): Promise<void> {
	const under = await openDb(path);
	await under.exec("ALTER TABLE sessions DROP COLUMN role");
	await under.close();
}

/** Spend by a way, as a key and its cost and turns. */
const spent = async (...by: Parameters<TurnStore["costBy"]>) =>
	(await store.costBy(...by)).map(({ key, cost, turns }) => [key, cost, turns]);

describe.each(["first", "numbered"] as const)(
	"a session's role in a ledger of the %s shape",
	(shape) => {
		beforeEach(async () => {
			store = await ledgerIn(shape);
		});

		it("is kept on the session's row and is what spend by role is grouped by", async () => {
			await store.recordTurns([
				turnAged("f1", 1, 1, { sessionId: "finding" }),
				turnAged("f2", 1, 2, { sessionId: "finding" }),
				turnAged("b1", 1, 8, { sessionId: "building" }),
			]);

			await store.recordRoles(
				new Map([
					["finding", "find"],
					["building", "build"],
				]),
			);

			expect(await kept()).toEqual([
				{ session_id: "building", role: "build" },
				{ session_id: "finding", role: "find" },
			]);
			expect(await spent("role")).toEqual([
				["build", 8, 1],
				["find", 3, 2],
			]);
		});

		it("says no role for a session started under none, and for one no log was read for", async () => {
			await store.recordSession(session("opened"));
			await store.recordSession(session("unread"));
			await store.recordTurns([
				turnAged("o1", 1, 1, { sessionId: "opened" }),
				turnAged("u1", 1, 2, { sessionId: "unread" }),
				turnAged("n1", 1, 4, { sessionId: "never-recorded" }),
				turnAged("f1", 1, 8, { sessionId: "finding" }),
			]);

			await store.recordRoles(
				new Map([
					["opened", null],
					["finding", "find"],
				]),
			);

			expect(await spent("role")).toEqual([
				["find", 8, 1],
				["no role", 7, 3],
			]);
		});

		it("names each model that answered under a role, when asked by role and model", async () => {
			await store.recordTurns([
				turnAged("f1", 1, 1, { sessionId: "finding", model: "kestrel-large" }),
				turnAged("f2", 1, 2, { sessionId: "finding", model: "kestrel-small" }),
				turnAged("o1", 1, 4, { sessionId: "opened", model: "kestrel-large" }),
			]);
			await store.recordRoles(new Map([["finding", "find"]]));

			expect(await spent("role", "model")).toEqual([
				["no role on kestrel-large", 4, 1],
				["find on kestrel-small", 2, 1],
				["find on kestrel-large", 1, 1],
			]);
		});

		it("lists as unread the sessions it holds no word for, and none it has a role or none for", async () => {
			for (const id of ["finding", "opened", "unread"]) {
				await store.recordSession(session(id));
			}

			await store.recordRoles(
				new Map([
					["finding", "find"],
					["opened", null],
				]),
			);

			expect(await store.rolesUnread()).toEqual(["unread"]);
		});

		it("keeps the first word of a session, whatever is said of it after", async () => {
			await store.recordRoles(
				new Map([
					["finding", "find"],
					["opened", null],
				]),
			);

			await store.recordRoles(
				new Map([
					["finding", "build"],
					["opened", "build"],
				]),
			);
			await store.recordSession(session("finding"));

			expect(await kept()).toEqual([
				{ session_id: "finding", role: "find" },
				{ session_id: "opened", role: "" },
			]);
		});

		it("counts a turn two sessions gave once, under the role of the one that gave it first", async () => {
			// The first log gives its turns; the log that continues it gives
			// them again, as a rolled log and a fork do, and then its own. A
			// log says its history's role, so the two don't differ as here:
			// this is what the ledger does where they would.
			await store.recordTurns([
				turnAged("past-1", 2, 1, { sessionId: "first" }),
				turnAged("past-2", 2, 2, { sessionId: "first" }),
			]);
			await store.recordTurns([
				turnAged("past-1", 2, 1, { sessionId: "continued" }),
				turnAged("past-2", 2, 2, { sessionId: "continued" }),
				turnAged("own", 1, 4, { sessionId: "continued" }),
			]);

			await store.recordRoles(
				new Map([
					["first", "find"],
					["continued", "build"],
				]),
			);

			expect(await spent("role")).toEqual([
				["build", 4, 1],
				["find", 3, 2],
			]);
			expect((await store.total()).cost).toBe(7);
		});

		it("still says the role of turns a shedding rolled into a row a day", async () => {
			await store.recordTurns([
				turnAged("old-1", 70, 1, { sessionId: "finding" }),
				turnAged("old-2", 70, 2, { sessionId: "finding" }),
				turnAged("old-3", 70, 4, { sessionId: "opened" }),
				turnAged("young", 1, 8, { sessionId: "finding" }),
			]);
			await store.recordRoles(
				new Map([
					["finding", "find"],
					["opened", null],
				]),
			);

			await shedLedger(path, { now: NOON });

			expect(
				await readRows(
					path,
					"SELECT COUNT(*) AS n FROM turns WHERE rolled > 0",
				),
			).toEqual([{ n: 2 }]);
			expect(await spent("role")).toEqual([
				["find", 11, 3],
				["no role", 4, 1],
			]);
		});

		it("is given its column where an older harness made the ledger, every session then under no role", async () => {
			await store.recordSession(session("opened"));
			await store.recordTurns([turnAged("t1", 1, 1, { sessionId: "opened" })]);
			await store.close();
			await toOlderShape(path, "ALTER TABLE sessions DROP COLUMN role");

			store = await openTurnStore(path);

			expect(await spent("role")).toEqual([["no role", 1, 1]]);
			expect(await store.rolesUnread()).toEqual(["opened"]);
		});

		it("is read, kept and reported by a store that held the ledger open while it lost the column", async () => {
			await store.recordSession(session("finding"));
			await store.recordTurns([
				turnAged("t1", 1, 1, { sessionId: "finding", model: "kestrel-large" }),
			]);

			await losesRoles();
			expect(await store.rolesUnread()).toEqual(["finding"]);
			await losesRoles();
			expect(await spent("model", "role")).toEqual([
				["kestrel-large on no role", 1, 1],
			]);
			await losesRoles();
			await store.recordRoles(new Map([["finding", "find"]]));

			expect(await spent("role")).toEqual([["find", 1, 1]]);
		});
	},
);

describe("a session's role across a change of the ledger's shape", () => {
	beforeEach(async () => {
		store = await ledgerIn("first");
		await store.recordTurns([
			turnAged("f1", 1, 1, { sessionId: "finding" }),
			turnAged("o1", 1, 2, { sessionId: "opened" }),
			turnAged("u1", 1, 4, { sessionId: "unread" }),
		]);
		for (const id of ["finding", "opened", "unread"]) {
			await store.recordSession(session(id));
		}
		await store.recordRoles(
			new Map([
				["finding", "find"],
				["opened", null],
			]),
		);
	});

	const asKept = [
		{ session_id: "finding", role: "find" },
		{ session_id: "opened", role: "" },
		{ session_id: "unread", role: null },
	];

	it("is kept as it was when the ledger is numbered, and when it is taken back", async () => {
		await numberLedger(path);

		expect(await kept()).toEqual(asKept);

		await numberLedger(path, { back: true });

		expect(await kept()).toEqual(asKept);
	});

	it("is read anew after a numbering of a ledger no harness that keeps roles had opened", async () => {
		await store.close();
		await toOlderShape(path, "ALTER TABLE sessions DROP COLUMN role");

		await numberLedger(path);
		store = await openTurnStore(path);

		expect(await store.rolesUnread()).toEqual(["finding", "opened", "unread"]);
		await store.recordRoles(new Map([["finding", "find"]]));
		expect(await spent("role")).toEqual([
			["no role", 6, 2],
			["find", 1, 1],
		]);
	});
});
