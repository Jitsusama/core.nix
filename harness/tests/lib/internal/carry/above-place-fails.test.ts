/**
 * Laying the READMEs a carry brought, where the folder holding them
 * can't be put in its place: what an earlier carry laid is put back,
 * where that move works, and the failure is said.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { layAbove } from "../../../../lib/internal/carry/above.ts";

/** The folder no fresh copies can be moved onto, while one is named. */
const refused = vi.hoisted((): { onto?: string } => ({}));

// A move onto a folder just moved aside fails only where the disk or
// another process is at fault, so the fault is put here: the fresh
// copies' move alone is refused, and every other reaches the disk, the
// move that puts the earlier ones back among them.
vi.mock("node:fs", async (original) => {
	const fs = await original<typeof import("node:fs")>();
	const renameSync = ((...args: Parameters<typeof fs.renameSync>) => {
		const [from, to] = args;
		const fresh = typeof from === "string" && !from.endsWith(".old");
		if (fresh && to === refused.onto) {
			throw Object.assign(new Error("EIO: as the test asked"), { code: "EIO" });
		}
		fs.renameSync(...args);
	}) as typeof fs.renameSync;
	return { ...fs, renameSync };
});

const LEAD = "QEST-20260101-LEADQQ";
const HUB = "QEST-20260102-HUBQQQ";
const SEAT = "QEST-20260103-SEATQQ";

describe("laying the READMEs a carry brought, where they can't be put in place", () => {
	let workspaces: string;
	beforeEach(() => {
		workspaces = mkdtempSync(join(tmpdir(), "carry-above-fails-"));
		mkdirSync(join(workspaces, SEAT));
	});
	afterEach(() => {
		refused.onto = undefined;
		rmSync(workspaces, { recursive: true, force: true });
	});

	it("puts back what an earlier carry laid, and says why it failed", () => {
		layAbove(workspaces, SEAT, [{ quest: HUB, readme: "earlier\n" }]);
		refused.onto = join(workspaces, ".above", SEAT);

		expect(() =>
			layAbove(workspaces, SEAT, [{ quest: LEAD, readme: "newer\n" }]),
		).toThrow(/EIO: as the test asked/);

		expect(
			readFileSync(join(refused.onto, HUB, "README.md"), "utf8"),
			"the earlier copy is where it was",
		).toBe("earlier\n");
		expect(readdirSync(refused.onto)).toEqual([HUB]);
		expect(
			readdirSync(join(workspaces, ".above")),
			"and nothing half laid is left beside them",
		).toEqual([SEAT]);
	});

	it("says why it failed where no earlier carry laid any", () => {
		refused.onto = join(workspaces, ".above", SEAT);

		expect(() =>
			layAbove(workspaces, SEAT, [{ quest: LEAD, readme: "newer\n" }]),
		).toThrow(/EIO: as the test asked/);

		expect(readdirSync(join(workspaces, ".above"))).toEqual([]);
	});
});
