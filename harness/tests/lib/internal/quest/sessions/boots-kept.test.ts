/**
 * What is kept of the boots that ended, on disk, so a later boot still
 * offers what an earlier one's end took.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { lastBootSessions } from "../../../../../lib/internal/quest/sessions/boots-ended.ts";
import {
	bootsEndedPath,
	keepBootsEnded,
	personsWordAt,
	readBootsEnded,
	restoreStillOffers,
} from "../../../../../lib/internal/quest/sessions/boots-kept.ts";
import {
	closeRecord,
	openRecord,
	type SessionRecord,
} from "../../../../../lib/internal/quest/sessions/session-registry.ts";

let state: string;
beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "boots-kept-"));
});
afterEach(() => rmSync(state, { recursive: true, force: true }));

const ended = (
	sessionId: string,
	boot: string,
	reason: "signalled" | "parked" | "quit",
	at: string,
) =>
	closeRecord(
		openRecord({
			sessionId,
			instanceId: `inst-${sessionId}`,
			cwd: `/work/${sessionId}`,
			process: { hostId: "here", pid: 1, startToken: "t", bootToken: boot },
			now: new Date("2026-10-28T08:00:00Z"),
		}),
		reason,
		new Date(at),
	);

const FIRST = [
	ended("cut-off", "first", "signalled", "2026-10-29T01:00:00Z"),
	ended("asleep", "first", "parked", "2026-10-28T21:00:00Z"),
];
const SECOND = [
	...FIRST,
	ended("lost-again", "second", "signalled", "2026-10-30T09:00:00Z"),
];

const ids = (records: readonly SessionRecord[]) =>
	records.map((record) => record.sessionId);

describe("the boots kept on disk", () => {
	it("still offers in a third boot what the first one's end took", () => {
		const path = bootsEndedPath(state);
		keepBootsEnded(path, FIRST, "second");

		const kept = keepBootsEnded(path, SECOND, "third");
		const found = lastBootSessions(SECOND, "third", kept);

		expect(ids(found.offered)).toEqual(["lost-again", "cut-off"]);
		expect(ids(found.parked)).toEqual(["asleep"]);
		expect(readBootsEnded(path)).toEqual(kept);
	});

	it("reads a file that is missing or not its shape as nothing kept", () => {
		const path = bootsEndedPath(state);
		expect(readBootsEnded(path)).toEqual({ boots: {}, forgotten: [] });

		writeFileSync(path, '{"v":1,"boots":[1],"forgotten":"x"}');
		expect(readBootsEnded(path)).toEqual({ boots: {}, forgotten: [] });
	});

	it("reads what the person said of the offer where it is shown", () => {
		const word = join(state, "reopen.json");
		expect(personsWordAt(word)).toEqual({});

		writeFileSync(
			word,
			JSON.stringify({ putOff: "first", forgotten: ["cut-off", 3], shut: [] }),
		);
		expect(personsWordAt(word)).toEqual({
			putOff: "first",
			forgotten: ["cut-off"],
		});
	});

	it("says of one session, by its record here, whether restore still offers it", () => {
		const registry = join(state, "sessions");
		mkdirSync(registry);
		for (const record of SECOND) {
			writeFileSync(
				join(registry, `${record.sessionId}.json`),
				JSON.stringify(record),
			);
		}
		const path = bootsEndedPath(state);
		keepBootsEnded(path, FIRST, "second");
		keepBootsEnded(path, SECOND, "third");
		const at = { registry, boots: path, thisBoot: "third" };

		expect(restoreStillOffers("asleep", at), "parked through a boot").toBe(
			true,
		);
		expect(restoreStillOffers("cut-off", at), "lost at a boot's end").toBe(
			true,
		);
		expect(restoreStillOffers("never-heard-of", at), "no record").toBe(false);
		expect(restoreStillOffers("../escape", at), "no session's id").toBe(false);
		expect(
			restoreStillOffers("asleep", { ...at, thisBoot: undefined }),
			"with no token nothing is told apart",
		).toBe(false);
	});
});
