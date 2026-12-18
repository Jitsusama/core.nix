/**
 * What lies under a scratch's own `handover` that no carry takes
 * (lib/internal/carry/left-own-handover.ts): a session's own folders
 * and files there are counted and named, and a machine's folder, the
 * node's folders and a link are told from them.
 */

import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	ownHandover,
	ownSaid,
} from "../../../../lib/internal/carry/left-own-handover.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A scratch whose `handover` holds each of `files`, by its path there. */
function scratchWith(files: Record<string, string>): string {
	const scratch = folder(made, "scratch");
	mkdirSync(join(scratch, "handover"));
	for (const [path, text] of Object.entries(files)) {
		const file = join(scratch, "handover", path);
		mkdirSync(join(file, ".."), { recursive: true });
		writeFileSync(file, text);
	}
	return scratch;
}

describe("what lies under a scratch's own handover that no carry takes", () => {
	it("counts and names a session's own folder and file there", () => {
		const scratch = scratchWith({
			"lane-helpers/one.sh": "12345",
			"lane-helpers/deep/two.sh": "123",
			"work.bundle": "1234567",
		});

		expect(ownHandover(scratch)).toEqual({
			// The folder, its file, the folder in it and that one's file; the bundle.
			entries: 5,
			bytes: 15,
			named: ["lane-helpers/", "work.bundle"],
		});
	});

	it("passes over a machine's folder, the node's folders and an empty folder", () => {
		const scratch = scratchWith({
			"kestrel/s-1.done.json": "{}",
			"kestrel/s-1.session.jsonl": "{}",
			"tern/s-1.carry-dropped.json": "{}",
			"outbox/s-1.arrival.json": "{}",
			"gates/abc/request.json": "{}",
			"lends/abc/request.json": "{}",
		});
		mkdirSync(join(scratch, "handover", "skiff"));

		expect(ownHandover(scratch)).toEqual({ entries: 0, bytes: 0, named: [] });
	});

	it("counts a link as one entry and follows it nowhere", () => {
		const elsewhere = folder(made, "elsewhere");
		writeFileSync(join(elsewhere, "big"), "x".repeat(1000));
		const scratch = scratchWith({});
		symlinkSync(elsewhere, join(scratch, "handover", "linked"));

		expect(ownHandover(scratch)).toEqual({
			entries: 1,
			bytes: 0,
			named: ["linked"],
		});
	});

	it("says nothing of a scratch with no handover, or one that is a link", () => {
		const bare = folder(made, "scratch");
		expect(ownHandover(bare)).toBeUndefined();

		const linked = folder(made, "scratch");
		symlinkSync(folder(made, "elsewhere"), join(linked, "handover"));
		expect(ownHandover(linked), "a link is never listed").toBeUndefined();
	});

	it("says what it found as one line a record keeps", () => {
		expect(ownSaid({ entries: 1, bytes: 7, named: ["work.bundle"] })).toBe(
			"1 entry (7 bytes) lies under its scratch's own handover, which no carry takes: work.bundle",
		);
		expect(
			ownSaid({
				entries: 20_000,
				bytes: 9,
				named: ["lane-helpers/"],
				past: true,
			}),
		).toBe(
			"20000 entries (9 bytes, and more than were read) lie under its scratch's own handover, which no carry takes: lane-helpers/",
		);
	});
});
