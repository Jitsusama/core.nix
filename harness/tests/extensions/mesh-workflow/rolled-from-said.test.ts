/**
 * The session a start says its own rolled from, in its presence: said
 * by a start on the fresh log a rollover wrote, and by none on a log
 * forked from that one, which copies the roll's record with the rest
 * of its branch and lives beside its source.
 */

import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { ROLLOVER_RECORD } from "../../../lib/internal/session/rollover.ts";
import { createBoard } from "../../../lib/mesh/lease.ts";
import {
	keepProposed,
	keptProposed,
	ownChangesBeside,
} from "../../../lib/mesh/looks/own-changes.ts";
import { MESH_CARRY } from "../../../lib/mesh/own-window.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import {
	fixture,
	leased,
	ownBoard,
	ownPresence,
	peer,
	session,
	startSession,
} from "./support/mesh.ts";

/** The session the fixture's own was before its log rolled over. */
const BEFORE = "01a15f00-2255-7463-9909-0000000before";

/** The log that rolled over, as the roll's record names it. */
const earlierLog = () => join(fixture.root, `${BEFORE}.jsonl`);

/** The record a roll leaves, as every log made of the fresh one holds it. */
const record = () => ({
	type: "custom",
	id: "r1",
	parentId: null,
	timestamp: "2026-12-11T09:30:00.000Z",
	customType: ROLLOVER_RECORD,
	data: {
		parentSession: earlierLog(),
		parentLeaf: "e0",
		dropped: 3,
		carried: { [MESH_CARRY]: { session: BEFORE } },
	},
});

/** A start on a log that holds the roll's record under `header`. */
async function startedUnder(header: typeof fixture.header): Promise<void> {
	fixture.header = header;
	await startSession({}, {}, [record()]);
}

/** The presence the session the log rolled from left, read as it stands. */
const presenceBefore = () =>
	createPresences(join(fixture.paths.mesh, "presence")).of(BEFORE);

describe("the session a start says its own rolled from", () => {
	it("is the one its log rolled from, on the fresh log the roll wrote", async () => {
		await startedUnder({ parentSession: earlierLog() });

		expect(ownPresence()).toMatchObject({ rolled_from: BEFORE });
	});

	// A fork lives beside its source, which says the name; two sessions
	// that both say it would each ask for what was kept for the one.
	it("is none on a log forked from the fresh one", async () => {
		await startedUnder({
			parentSession: join(fixture.root, "the-fresh-log.jsonl"),
		});

		expect(ownPresence()).not.toHaveProperty("rolled_from");
	});

	// The fresh log's session took that presence as its own at its start;
	// one found at a fork's start is of that session living again.
	it("leaves the presence of the one named standing, at a fork's start", async () => {
		peer(BEFORE, ["BEF0RE"], ["#harness"]);

		await startedUnder({
			parentSession: join(fixture.root, "the-fresh-log.jsonl"),
		});

		expect(presenceBefore()?.groups).toEqual(["#harness"]);
	});

	it("takes none of the leases the one named holds, at a fork's start", async () => {
		leased(BEFORE, { kind: "hold", subject: "the release" });

		await startedUnder({
			parentSession: join(fixture.root, "the-fresh-log.jsonl"),
		});

		expect(ownBoard()).toEqual([]);
		expect(
			createBoard(join(fixture.paths.mesh, "leases")).of(BEFORE)?.leases,
			"left with the session that holds them",
		).toMatchObject([{ kind: "hold", subject: "the release" }]);
	});

	it("takes none of the changes the one named proposed, at a fork's start", async () => {
		const looks = join(fixture.root, "looks");
		fixture.paths = { ...fixture.paths, looks };
		const change = "https://github.com/acme/widgets/pull/7";
		keepProposed(ownChangesBeside(looks), BEFORE, [change]);

		await startedUnder({
			parentSession: join(fixture.root, "the-fresh-log.jsonl"),
		});

		expect(keptProposed(ownChangesBeside(looks), [session])).toEqual([]);
		expect(keptProposed(ownChangesBeside(looks), [BEFORE])).toEqual([change]);
	});

	// Only a header that names another log tells a fork: a log with no
	// header carries on as the same peer, as it did before the name.
	it("is said still where the log says no header", async () => {
		await startedUnder(undefined);

		expect(ownPresence()).toMatchObject({ rolled_from: BEFORE });
	});
});
