/**
 * What a session's start says of the park markers a boot ended: each
 * by its session, in the host's log, since a marker's going is not
 * undone and nothing else says a session was parked.
 */

import { existsSync, mkdtempSync, rmSync, utimesSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	clearedSaid,
	sweepOutlived,
} from "../../../extensions/park-workflow/outlived.ts";
import {
	type Parked,
	parkedPath,
	writeParked,
} from "../../../lib/internal/session/park.ts";

let folder: string;

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "park-outlived-"));
});

afterEach(() => {
	vi.restoreAllMocks();
	rmSync(folder, { recursive: true, force: true });
});

/** Parks `session`, its marker written at `when`. */
function parkedAt(session: string, when: Date): void {
	const marker: Parked = {
		session,
		sessionFile: `/logs/${session}.jsonl`,
		cwd: "/src",
		addresses: ["5L7BXF"],
		parkedAt: when.toISOString(),
		pid: 7532,
		wake: join(folder, `${session}.wake`),
	};
	writeParked(marker, folder);
	utimesSync(parkedPath(session, folder), when, when);
}

describe("clearing what a boot outlived", () => {
	it("says each marker it took by its session, and nothing of one this boot wrote", () => {
		// This machine booted long before the test began, so only a marker
		// dated before any machine's boot reads as outlived.
		parkedAt("s-nov-17", new Date("2000-11-17T05:50:43Z"));
		parkedAt("s-nov-21", new Date("2000-11-21T13:23:48Z"));
		parkedAt("s-now", new Date());
		const said: string[] = [];

		sweepOutlived(folder, (line) => said.push(line));

		expect({
			said,
			stand: ["s-nov-17", "s-nov-21", "s-now"].filter((session) =>
				existsSync(parkedPath(session, folder)),
			),
		}).toEqual({
			said: [
				"park: cleared 2 park markers written before this boot, whose holders went with it; each session resumes from its log: s-nov-17, s-nov-21",
			],
			stand: ["s-now"],
		});
	});

	it("says nothing where no marker went", () => {
		parkedAt("s-now", new Date());
		const said: string[] = [];

		sweepOutlived(folder, (line) => said.push(line));

		expect(said).toEqual([]);
	});

	it("says it on standard error, the host's log, unless told where", () => {
		parkedAt("s-old", new Date("2000-11-17T05:50:43Z"));
		const written: string[] = [];
		vi.spyOn(process.stderr, "write").mockImplementation((chunk) => {
			written.push(String(chunk));
			return true;
		});

		sweepOutlived(folder);

		expect(written).toEqual([`${clearedSaid(["s-old"])}\n`]);
	});
});
