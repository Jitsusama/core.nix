/**
 * Which session a log carries on from: the one whose log rolled into
 * it, and none for a fork of the fresh log, which lives beside it.
 */

import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	forkOfRolled,
	sessionRolledFrom,
} from "../../../../lib/internal/session/rolled-fork.ts";
import { ROLLOVER_RECORD } from "../../../../lib/internal/session/rollover.ts";

let dir: string;
let rolled: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "rolled-fork-"));
	rolled = join(dir, "rolled.jsonl");
	writeFileSync(rolled, `${JSON.stringify({ type: "session", id: "s-1" })}\n`);
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** A branch holding the record of a roll from the log at `parentSession`. */
const branchRolledFrom = (parentSession: string) => [
	{ type: "message" },
	{
		type: "custom",
		customType: ROLLOVER_RECORD,
		data: { parentSession, parentLeaf: "e-9" },
	},
];

describe("the session a log carries on from", () => {
	it("is the one whose log rolled into it, by that log's own header", () => {
		const branch = branchRolledFrom(rolled);

		expect(sessionRolledFrom(branch, { parentSession: rolled })).toBe("s-1");
		expect(
			forkOfRolled(branch, { parentSession: rolled }),
			"the log that rolled was read as a fork",
		).toBe(false);
	});

	it("is none for a fork of the fresh log, whose header names the log it was made of", () => {
		const branch = branchRolledFrom(rolled);
		const header = { parentSession: join(dir, "fresh.jsonl") };

		expect(forkOfRolled(branch, header), "a fork was read as no fork").toBe(
			true,
		);
		expect(sessionRolledFrom(branch, header)).toBeUndefined();
	});

	it("is none where no log rolled into it, or the one that did can't be read", () => {
		const gone = join(dir, "gone.jsonl");

		expect(sessionRolledFrom([{ type: "message" }], {})).toBeUndefined();
		expect(
			sessionRolledFrom(branchRolledFrom(gone), { parentSession: gone }),
		).toBeUndefined();
	});

	it("is the one that rolled where the log says no header, which tells a fork apart for nobody", () => {
		expect(sessionRolledFrom(branchRolledFrom(rolled), undefined)).toBe("s-1");
	});
});
