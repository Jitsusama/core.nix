/**
 * A role's entries through a roll of the log: the fresh log keeps the
 * start's entry and the move's as the parent held them, under their
 * ids and their first times, so a start still reads the model to come
 * back on, a later compaction that the session was moved, and the
 * spend ledger the moment its work is booked to building from.
 */

import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	rollOver,
	writeRolled,
} from "../../../lib/internal/session/rollover.ts";
import { moveSaid } from "../../../lib/ledger/index.ts";
import {
	DRIFT_ENTRY,
	movedTo,
	movesUpFrom,
	ROLE_ENTRY,
	wasMovedUp,
} from "../../../lib/roles/index.ts";

const FABLE = { provider: "anthropic", id: "fable" };

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "rolled-role-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

/** The session's branch, as a roll reads one. */
const branchOf = (manager: SessionManager) =>
	manager.getBranch() as unknown as Parameters<typeof rollOver>[0];

const user = (text: string) => ({
	role: "user" as const,
	content: text,
	timestamp: Date.now(),
});

/**
 * A session started on leading, moved up at its first compaction and
 * compacted once more, as pi itself writes it, rolled into a fresh
 * log. It answers the two entries as the parent held them and the
 * fresh log, as pi opens it and as its lines.
 */
function rolledAfterItsMove() {
	const manager = SessionManager.create(dir, dir);
	manager.appendModelChange("anthropic", "opus");
	const started = manager.appendCustomEntry(ROLE_ENTRY, {
		role: "lead",
		model: "anthropic/opus:high",
		rank: 0,
		passed: [],
	});
	const early = manager.appendMessage(user("early"));
	const first = manager.appendCompaction("what happened early", early, 1000);
	manager.appendModelChange("anthropic", "fable");
	const moved = manager.appendCustomEntry(DRIFT_ENTRY, {
		from: "lead",
		to: "build",
		kind: "build",
		model: "anthropic/fable",
		effort: "high",
		compaction: first,
	});
	const later = manager.appendMessage(user("later"));
	manager.appendCompaction("what happened later", later, 1000);
	manager.appendMessage(user("after"));
	const rolled = rollOver(branchOf(manager), {
		parentSession: manager.getSessionFile() ?? "",
		cwd: manager.getCwd(),
		// Without it pi reads the fresh log as an old one, and names each
		// entry anew.
		version: manager.getHeader()?.version,
	});
	if (!rolled) throw new Error("expected a rollover");
	const path = writeRolled(dir, rolled);
	const held = (id: string) =>
		manager.getBranch().find((entry) => entry.id === id);
	return {
		started: held(started),
		moved: held(moved),
		fresh: SessionManager.open(path).getBranch(),
		lines: readFileSync(path, "utf8").split("\n"),
	};
}

describe("a moved session's log, rolled", () => {
	it("keeps the start's entry and the move's as the parent held them", () => {
		const { started, moved, fresh } = rolledAfterItsMove();
		/** An entry less the one before it, which a roll says anew. */
		const said = (entry: object | undefined) => ({
			...entry,
			parentId: undefined,
		});

		expect(
			fresh.map(said),
			"the fresh log's entries, each with its id, time and words",
		).toEqual(expect.arrayContaining([said(started), said(moved)]));
	});

	it("still says where the session was moved to, and that it was", () => {
		const { fresh } = rolledAfterItsMove();

		expect(
			fresh.map(movedTo).filter((to) => to !== undefined),
			"where a start puts it back",
		).toEqual([{ model: FABLE, level: "high" }]);
		expect(wasMovedUp(fresh), "whether it was moved").toBe(true);
		expect(movesUpFrom(fresh, FABLE), "the row to move it from").toBe(
			undefined,
		);
	});

	it("says the move to the ledger at the time it was first made", () => {
		const { moved, lines } = rolledAfterItsMove();

		expect(
			lines.map(moveSaid).filter((said) => said !== undefined),
			"the moves its lines say",
		).toEqual([{ role: "build", at: moved?.timestamp }]);
	});
});
