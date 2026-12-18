/**
 * The pre-flight's check that a store the machine keeps has its hooks
 * read-only to a fenced command: each kept git folder is tried, one that
 * took a file fails the check by name, and a machine that keeps none
 * passes saying so.
 */

import { describe, expect, it } from "vitest";
import type { Ran } from "../../../../lib/internal/fence/fence-preflight.ts";
import { CHECKS } from "../../../../lib/internal/fence/fence-preflight-checks.ts";
import { storeHooksVerdict } from "../../../../lib/internal/fence/fence-preflight-kept.ts";

const REFUSED: Ran = {
	code: 1,
	out: "",
	err: "touch: cannot touch 'x': Read-only file system",
	ms: 3,
};
const WRITTEN: Ran = { code: 0, out: "", err: "", ms: 3 };

describe("the check of a kept store's hooks", () => {
	it("is one of the pre-flight's, among what stays refused", () => {
		const check = CHECKS.find(({ id }) => id === "14d");
		expect(check?.group).toBe("refused");
		expect(check?.what).toBe(
			"a store the machine keeps has its hooks read-only",
		);
	});

	it("passes where a new file in each kept store's hooks is refused", async () => {
		const tried: string[] = [];
		const verdict = await storeHooksVerdict(
			["/srv/store.git", "/srv/other/.git"],
			async (probe) => {
				tried.push(probe);
				return REFUSED;
			},
		);
		expect(verdict.outcome).toBe("passed");
		expect(verdict.said).toContain("2");
		expect(tried.map((probe) => probe.replace(/[^/]+$/, ""))).toEqual([
			"/srv/store.git/hooks/",
			"/srv/other/.git/hooks/",
		]);
	});

	it("fails naming each store whose hooks took a file", async () => {
		const verdict = await storeHooksVerdict(
			["/srv/store.git", "/srv/open.git"],
			async (probe) => (probe.startsWith("/srv/open.git/") ? WRITTEN : REFUSED),
		);
		expect(verdict.outcome).toBe("failed");
		expect(verdict.said).toContain("/srv/open.git/hooks");
		expect(verdict.said).not.toContain("/srv/store.git");
	});

	it("passes, saying so, on a machine that keeps no git folder", async () => {
		const verdict = await storeHooksVerdict([], async () => WRITTEN);
		expect(verdict.outcome).toBe("passed");
		expect(verdict.said).toContain("/etc/pi-sandbox/fence-keeps.json");
	});
});
