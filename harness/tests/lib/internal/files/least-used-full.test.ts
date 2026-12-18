/**
 * A cache whose file system has no room for one more file is passed
 * over all the same: the hold a pass makes is one more file, and a
 * pass that waited for room to make it would take nothing from the
 * very folder that is full. Seen on a file system out of inodes,
 * where the pass answered that another held the folder and left
 * every unused file in it.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ageLeastUsed } from "../../../../lib/internal/files/least-used.ts";
import { scratchFolder } from "../../../support/firings-scratch.ts";
import { agedFile, UNUSED_A_DAY as RULE } from "./support/aged.ts";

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

const DAY = 24 * 60 * 60 * 1000;

const folder = scratchFolder("least-used-full-");

afterEach(() => {
	refused.code = undefined;
});

/** A file in the folder, last read and written two days ago. */
function unused(name: string): string {
	return agedFile(join(folder(), name), 2 * DAY);
}

describe("ageLeastUsed, where the hold can't be made", () => {
	it.each(["ENOSPC", "EDQUOT"])(
		"walks unheld where the file system has no room for it (%s)",
		async (code) => {
			const idle = unused("idle");
			refused.code = code;

			const did = await ageLeastUsed(folder(), RULE);

			expect(did).toMatchObject({ walked: true, removed: 1, left: 0 });
			expect(existsSync(idle), `${idle} is gone`).toBe(false);
		},
	);

	it("takes nothing where the hold is refused for another reason", async () => {
		const idle = unused("idle");
		refused.code = "EROFS";

		const did = await ageLeastUsed(folder(), RULE);

		expect(did).toMatchObject({ walked: false, why: "held", removed: 0 });
		expect(existsSync(idle), `${idle} stays`).toBe(true);
	});
});
