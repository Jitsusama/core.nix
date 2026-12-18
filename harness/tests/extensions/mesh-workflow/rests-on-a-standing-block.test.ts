/**
 * A peer whose block still stands waits on the peer that block names,
 * though its last run, a reply to another peer, ended on no line.
 *
 * A session's `Blocked:` stands through a reply to a peer that ends
 * unmarked (away-workflow's block-stands.ts). Read from its last run
 * alone, a session that answered one peer would wait no longer on the
 * peer its block names, whose next word came as an fyi and began no
 * turn.
 */

import { rmSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	keptWantsDir,
	writeKept,
} from "../../../lib/internal/session/kept-wants.ts";
import { fromElsewhere, peer, session, startSession } from "./support/mesh.ts";

const SINCE = "2026-03-02T10:00:00.000Z";
const ON_2AF2DH = "(b)'s rebase waits on your go and 2AF2DH landing main.";

/** A branch whose last run ended saying `last`. */
function endedSaying(last: string): unknown[] {
	return [
		{ type: "message", id: "e0", parentId: null, message: { role: "user" } },
		{
			type: "message",
			id: "e1",
			parentId: "e0",
			message: { role: "assistant", content: [{ type: "text", text: last }] },
		},
	];
}

/** The session's file says the block `said` stands. */
const blockStands = (said: string) =>
	writeKept(session, [{ kind: "blocked", said, since: SINCE }]);

afterEach(() => {
	rmSync(keptWantsDir(), { recursive: true, force: true });
});

describe("a peer whose last run answered another peer, ending on no line", () => {
	it("takes a turn for an fyi from the peer its standing block names", async () => {
		blockStands(ON_2AF2DH);
		peer("session-2af", ["2AF2DH"], []);
		const { sent } = await startSession(
			{},
			{ isIdle: () => true },
			endedSaying("Told ISXEG8 where the branch stands."),
		);

		fromElsewhere({
			from: "2AF2DH",
			to: ["@7M6JKG"],
			text: "main is 4f1e2d3c",
		});

		await vi.waitFor(() => expect(sent).toHaveLength(1));
		expect(sent[0]?.options).toEqual({ triggerTurn: true });
	});

	it("takes none where no block stands", async () => {
		peer("session-2af", ["2AF2DH"], []);
		const { sent } = await startSession(
			{},
			{ isIdle: () => true },
			endedSaying("Told ISXEG8 where the branch stands."),
		);

		fromElsewhere({
			from: "2AF2DH",
			to: ["@7M6JKG"],
			text: "main is 4f1e2d3c",
		});

		await vi.waitFor(() => expect(sent).toHaveLength(1));
		expect(sent[0]?.options).toEqual({ triggerTurn: false });
	});

	it("takes none from a peer the block does not name", async () => {
		blockStands("the deploy key, which is yours alone to turn.");
		peer("session-2af", ["2AF2DH"], []);
		const { sent } = await startSession(
			{},
			{ isIdle: () => true },
			endedSaying("Told ISXEG8 where the branch stands."),
		);

		fromElsewhere({
			from: "2AF2DH",
			to: ["@7M6JKG"],
			text: "main is 4f1e2d3c",
		});

		await vi.waitFor(() => expect(sent).toHaveLength(1));
		expect(sent[0]?.options).toEqual({ triggerTurn: false });
	});

	// A `Waiting:` that says nothing of the block leaves it standing, so
	// the session waits on the peers of both lines.
	it("takes one too where its last run ended waiting on another peer", async () => {
		blockStands(ON_2AF2DH);
		peer("session-2af", ["2AF2DH"], []);
		const { sent } = await startSession(
			{},
			{ isIdle: () => true },
			endedSaying("Asked.\n\nWaiting: on ISXEG8's on-VM checks."),
		);

		fromElsewhere({
			from: "2AF2DH",
			to: ["@7M6JKG"],
			text: "main is 4f1e2d3c",
		});

		await vi.waitFor(() => expect(sent).toHaveLength(1));
		expect(sent[0]?.options).toEqual({ triggerTurn: true });
	});
});
