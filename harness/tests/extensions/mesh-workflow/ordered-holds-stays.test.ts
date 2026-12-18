/**
 * A session whose start said it stays on its machine refuses a carry a
 * node or another cell ordered, saying who gave the word and why, and
 * goes by one it asked of itself.
 *
 * Whatever sends a machine's idle sessions away reads the word and
 * asks no carry, but an order has more than one asker, so the session
 * holds the word itself.
 */

import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { orderedHolds } from "../../../extensions/mesh-workflow/peer/ordered-holds.ts";
import { createBoard } from "../../../lib/mesh/lease.ts";
import type { Stays } from "../../../lib/mesh/presence-stays.ts";

const SESSION = "01a19111-stays";

const WORD: Stays = {
	why: "it asks root of the cloud machines by a key kept here",
	by: "7M6JKG",
	at: "2026-12-18T09:00:00.000Z",
};

/** An idle session that nothing else holds, and no window views. */
const idle = () => ({
	ctx: {
		hasUI: false,
		isIdle: () => true,
		hasPendingMessages: () => false,
		sessionManager: { getSessionId: () => SESSION },
	} as unknown as ExtensionContext,
	events: undefined,
	prompts: 0,
	board: createBoard(mkdtempSync(join(tmpdir(), "ordered-stays-"))),
	session: SESSION,
	viewed: () => false,
});

describe("a session whose start said it stays, ordered to go", () => {
	it("refuses, saying who gave the word and why", async () => {
		const said = await orderedHolds({ ...idle(), stays: WORD }, true);

		expect(said).toContain(
			`its start said it stays on this machine, and 7M6JKG gave the word, and why: ${WORD.why}`,
		);
		expect(said).toContain(
			"it goes only by a carry it asks of itself or the person's own",
		);
	});

	it("says only how long its why is where no cell is named as its giver", async () => {
		const typed = "a line he typed of his own realm";

		const said = await orderedHolds(
			{ ...idle(), stays: { why: typed, at: WORD.at } },
			true,
		);

		expect(said).toContain(
			`no cell is named as its giver, so its ${typed.length} letters of why are not said`,
		);
		expect(said).not.toContain(typed);
	});

	it("goes by a carry it asked of itself", async () => {
		const said = await orderedHolds(
			{
				...idle(),
				stays: WORD,
				going: { to: "skiff", by: "7M6JKG", itself: true },
			},
			true,
		);

		expect(said).toBeUndefined();
	});

	it("refuses a carry a node chose, though it names where it goes", async () => {
		const said = await orderedHolds(
			{ ...idle(), stays: WORD, going: { to: "skiff", by: "node@osprey" } },
			true,
		);

		expect(said).toContain("its start said it stays on this machine");
	});

	it("is held by nothing where its start gave no word", async () => {
		expect(await orderedHolds(idle(), true)).toBeUndefined();
	});
});
