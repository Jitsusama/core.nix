/**
 * A session moved up to another role part way: the move kept once on
 * the session's row, beside how far its log was read for one, in
 * either shape a ledger stands in, and spend by role booking the turns
 * before the move to the role the session was started under and those
 * from it on to the role it was moved to.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { openDb } from "../../../../lib/core/internal/sqlite/db.ts";
import {
	numberLedger,
	openTurnStore,
	type TurnStore,
} from "../../../../lib/core/observability/ledger/index.ts";
import { daysAgo, turnAged } from "./aged.ts";

let dir: string;
let path: string;
let store: TurnStore;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "ledger-moves-"));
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

/** Spend by a way, as a key and its cost and turns. */
const spent = async (...by: Parameters<TurnStore["costBy"]>) =>
	(await store.costBy(...by)).map(({ key, cost, turns }) => [key, cost, turns]);

/** A session started on finding with a turn four, three, two and one days old. */
async function found(sessionId = "finding"): Promise<void> {
	await store.recordTurns([
		turnAged(`${sessionId}-4`, 4, 1, { sessionId }),
		turnAged(`${sessionId}-3`, 3, 2, { sessionId }),
		turnAged(`${sessionId}-2`, 2, 4, { sessionId }),
		turnAged(`${sessionId}-1`, 1, 8, { sessionId }),
	]);
	await store.recordRoles(new Map([[sessionId, "find"]]));
}

describe.each(["first", "numbered"] as const)(
	"a session's move up in a ledger of the %s shape",
	(shape) => {
		beforeEach(async () => {
			store = await ledgerIn(shape);
		});

		it("books its turns before the move to the role it was started under, and those from it on to the one it was moved to", async () => {
			await found();

			await store.recordMoves([
				{
					sessionId: "finding",
					read: 900,
					moved: { role: "build", at: daysAgo(2) },
				},
			]);

			expect(await spent("role"), "spend by role").toEqual([
				["build", 12, 2],
				["find", 3, 2],
			]);
		});

		it("names each model under the role its turn is booked to", async () => {
			await store.recordTurns([
				turnAged("f1", 3, 1, { sessionId: "finding", model: "kestrel-small" }),
				turnAged("f2", 1, 2, { sessionId: "finding", model: "kestrel-large" }),
			]);
			await store.recordRoles(new Map([["finding", "find"]]));

			await store.recordMoves([
				{
					sessionId: "finding",
					read: 900,
					moved: { role: "build", at: daysAgo(2) },
				},
			]);

			expect(await spent("role", "model"), "spend by role and model").toEqual([
				["build on kestrel-large", 2, 1],
				["find on kestrel-small", 1, 1],
			]);
		});

		it("lists as unread for a move the sessions started under a role and not moved, with how far each was read", async () => {
			await store.recordRoles(
				new Map([
					["building", "build"],
					["finding", "find"],
					["listing", "list"],
					["moved", "find"],
					["opened", null],
				]),
			);
			await store.recordSession({
				sessionId: "unread",
				cwd: null,
				repo: null,
				quest: null,
				firstSeen: null,
				lastSeen: null,
			});

			await store.recordMoves([
				{ sessionId: "listing", read: 4_096 },
				{
					sessionId: "moved",
					read: 10,
					moved: { role: "build", at: daysAgo(1) },
				},
			]);

			expect(await store.movesUnread(), "the sessions still read").toEqual([
				{ sessionId: "building", role: "build", read: 0 },
				{ sessionId: "finding", role: "find", read: 0 },
				{ sessionId: "listing", role: "list", read: 4_096 },
			]);
		});

		it("keeps the first move of a session, whatever is said of it after", async () => {
			await found();
			await store.recordMoves([
				{
					sessionId: "finding",
					read: 900,
					moved: { role: "build", at: daysAgo(2) },
				},
			]);

			await store.recordMoves([
				{
					sessionId: "finding",
					read: 2_000,
					moved: { role: "lead", at: daysAgo(4) },
				},
			]);

			expect(await spent("role"), "spend by role").toEqual([
				["build", 12, 2],
				["find", 3, 2],
			]);
		});

		it("books nothing to a move of a session the ledger holds no row for", async () => {
			await found();

			await store.recordMoves([
				{
					sessionId: "never-seen",
					read: 10,
					moved: { role: "build", at: daysAgo(9) },
				},
			]);

			expect(await spent("role"), "spend by role").toEqual([["find", 15, 4]]);
			expect(
				(await store.rolesUnread()).includes("never-seen"),
				"whether it was given a row",
			).toBe(false);
		});

		it("reads a move again where the ledger was written anew without one", async () => {
			await found();
			await store.recordMoves([
				{
					sessionId: "finding",
					read: 900,
					moved: { role: "build", at: daysAgo(2) },
				},
			]);
			// As a harness from before moves does in writing the ledger
			// anew under the store that holds it open.
			const under = await openDb(path);
			await under.exec("ALTER TABLE sessions DROP COLUMN moved_at");
			await under.exec("ALTER TABLE sessions DROP COLUMN moves_read");
			await under.close();

			expect(await store.movesUnread(), "the sessions still read").toEqual([
				{ sessionId: "finding", role: "find", read: 0 },
			]);
			expect(await spent("role"), "spend by role").toEqual([["find", 15, 4]]);
		});
	},
);

describe("a session's move up, as a ledger changes shape", () => {
	it.each([
		["numbered", false],
		["put back in its first shape", true],
	])("goes with its row into a ledger %s", async (_shape, back) => {
		store = await ledgerIn(back ? "numbered" : "first");
		await found();
		await store.recordMoves([
			{ sessionId: "other", read: 77 },
			{
				sessionId: "finding",
				read: 900,
				moved: { role: "build", at: daysAgo(2) },
			},
		]);
		await store.recordRoles(new Map([["other", "list"]]));
		await store.recordMoves([{ sessionId: "other", read: 77 }]);
		await store.close();

		await numberLedger(path, { back });
		store = await openTurnStore(path);

		expect(await spent("role"), "spend by role").toEqual([
			["build", 12, 2],
			["find", 3, 2],
		]);
		expect(await store.movesUnread(), "the sessions still read").toEqual([
			{ sessionId: "other", role: "list", read: 77 },
		]);
	});
});
