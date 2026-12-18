/**
 * A cache whose file system has no room for one more file is passed
 * over all the same: the hold a pass makes is one more file, and a
 * pass that waited for room to make it would take nothing from the
 * very folder that is full. Seen on a file system out of inodes,
 * where the pass answered that another held the folder and left
 * every unused file in it.
 */

import {
	existsSync,
	mkdtempSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	ageLeastUsed,
	type LeastUsedRule,
} from "../../../../lib/internal/files/least-used.ts";

/** What making the hold fails with, when it should fail. */
const refused = vi.hoisted(() => ({ code: undefined as string | undefined }));

vi.mock("node:fs", async (importOriginal) => {
	const real = await importOriginal<typeof import("node:fs")>();
	return {
		...real,
		writeFileSync: ((path, ...rest) => {
			const code = refused.code;
			if (code !== undefined && String(path).endsWith("/.aging")) {
				throw Object.assign(new Error(`${code}: open '${String(path)}'`), {
					code,
				});
			}
			return real.writeFileSync(path, ...rest);
		}) as typeof real.writeFileSync,
	};
});

const HOUR = 60 * 60 * 1000;
const DAY = 24 * HOUR;

/** A rule that takes any name unused for a day, and bounds nothing else. */
const RULE: LeastUsedRule = {
	idleMs: DAY,
	mostBytes: Number.MAX_SAFE_INTEGER,
	usedLatelyMs: HOUR,
	everyMs: HOUR,
	most: { entries: Number.MAX_SAFE_INTEGER, bytes: Number.MAX_SAFE_INTEGER },
	named: () => true,
};

let folder = "";

beforeEach(() => {
	folder = mkdtempSync(join(tmpdir(), "least-used-full-"));
});

afterEach(() => {
	refused.code = undefined;
	rmSync(folder, { recursive: true, force: true });
});

/** A file in the folder, last read and written two days ago. */
function unused(name: string): string {
	const at = join(folder, name);
	writeFileSync(at, "compiled");
	const then = new Date(Date.now() - 2 * DAY);
	utimesSync(at, then, then);
	return at;
}

describe("ageLeastUsed, where the hold can't be made", () => {
	it.each(["ENOSPC", "EDQUOT"])(
		"walks unheld where the file system has no room for it (%s)",
		async (code) => {
			const idle = unused("idle");
			refused.code = code;

			const did = await ageLeastUsed(folder, RULE);

			expect(did).toMatchObject({ walked: true, removed: 1, left: 0 });
			expect(existsSync(idle), `${idle} is gone`).toBe(false);
		},
	);

	it("takes nothing where the hold is refused for another reason", async () => {
		const idle = unused("idle");
		refused.code = "EROFS";

		const did = await ageLeastUsed(folder, RULE);

		expect(did).toMatchObject({ walked: false, why: "held", removed: 0 });
		expect(existsSync(idle), `${idle} stays`).toBe(true);
	});
});
