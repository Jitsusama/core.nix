/**
 * Reading every session record a machine holds, in each realm's
 * registry, for a reader that must know what it couldn't read: a record
 * that won't read may be any session's, living on any hypha.
 */

import {
	chmodSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { readRecordsSeen } from "../../../../../lib/internal/quest/sessions/records-seen.ts";
import { openRecord } from "../../../../../lib/internal/quest/sessions/session-registry.ts";

const TOUCHED = new Date("2026-12-10T08:00:00.000Z");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "records-seen-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** A registry named `realm` under the root, holding `files` by name. */
function registry(realm: string, files: Record<string, string>): string {
	const dir = join(root, realm, "sessions");
	mkdirSync(dir, { recursive: true });
	for (const [name, text] of Object.entries(files)) {
		writeFileSync(join(dir, name), text);
		utimesSync(join(dir, name), TOUCHED, TOUCHED);
	}
	return dir;
}

/** A record of session `id`, as its file holds it. */
function recordOf(id: string): string {
	return JSON.stringify(
		openRecord({
			sessionId: id,
			instanceId: "inst-1",
			cwd: "/work",
			questId: "QEST-20261101-AAAAAA",
			now: new Date("2026-12-01T09:00:00.000Z"),
		}),
	);
}

describe("the session records a machine holds", () => {
	it("are those of every registry given, each with when its file was last touched", async () => {
		const home = registry("home", { "a.json": recordOf("a") });
		const work = registry("work", { "b.json": recordOf("b") });

		const read = await readRecordsSeen([home, work]);

		expect(
			read.seen.map((one) => [one.record.sessionId, one.heartbeatAt]),
		).toEqual([
			["a", TOUCHED.toISOString()],
			["b", TOUCHED.toISOString()],
		]);
		expect(read.unreadAt, "nothing went unread").toBe(Number.NEGATIVE_INFINITY);
	});

	it("are none, with nothing unread, where a registry was never made", async () => {
		const read = await readRecordsSeen([join(root, "nowhere", "sessions")]);

		expect(read).toEqual({ seen: [], unreadAt: Number.NEGATIVE_INFINITY });
	});

	it("say when a record that won't read was last touched, and read the rest", async () => {
		const home = registry("home", {
			"a.json": recordOf("a"),
			"torn.json": '{"sessionId": "torn"',
			"odd.json": JSON.stringify({ sessionId: 7 }),
			"notes.txt": "not a record",
		});
		const later = new Date(TOUCHED.getTime() + 3_600_000);
		utimesSync(join(home, "odd.json"), later, later);

		const read = await readRecordsSeen([home]);

		expect(read.seen.map((one) => one.record.sessionId)).toEqual(["a"]);
		expect(
			read.unreadAt,
			"the latest touch of the two that wouldn't read",
		).toBe(later.getTime());
	});

	it("say a record may be touched at any time where a registry can't be listed", async () => {
		const home = registry("home", { "a.json": recordOf("a") });
		const shut = registry("work", { "b.json": recordOf("b") });
		chmodSync(shut, 0o000);

		try {
			const read = await readRecordsSeen([home, shut]);

			expect(read.seen.map((one) => one.record.sessionId)).toEqual(["a"]);
			// Root lists any folder, so there the registry reads whole.
			expect(read.unreadAt).toBe(
				process.getuid?.() === 0
					? Number.NEGATIVE_INFINITY
					: Number.POSITIVE_INFINITY,
			);
		} finally {
			chmodSync(shut, 0o700);
		}
	});
});
