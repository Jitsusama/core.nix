/**
 * The pre-flight's check that what the machine keeps takes no new file
 * from a fenced command: each kept git folder's hooks and each folder
 * kept whole is tried, one that took a file fails the check by name,
 * and a machine that keeps neither passes saying so.
 */

import { describe, expect, it } from "vitest";
import type { Ran } from "../../../../lib/internal/fence/fence-preflight.ts";
import { CHECKS } from "../../../../lib/internal/fence/fence-preflight-checks.ts";
import { keptVerdict } from "../../../../lib/internal/fence/fence-preflight-kept.ts";

const REFUSED: Ran = {
	code: 1,
	out: "",
	err: "touch: cannot touch 'x': Read-only file system",
	ms: 3,
};
const WRITTEN: Ran = { code: 0, out: "", err: "", ms: 3 };

describe("the check of what a machine keeps", () => {
	it("is one of the pre-flight's, among what stays refused", () => {
		const check = CHECKS.find(({ id }) => id === "14d");
		expect(check?.group).toBe("refused");
		expect(check?.what).toBe(
			"a store's hooks and a folder the machine keeps take no new file",
		);
	});

	it("passes where a new file in each kept store's hooks is refused", async () => {
		const tried: string[] = [];
		const verdict = await keptVerdict(
			["/srv/store.git", "/srv/other/.git"],
			[],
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
		const verdict = await keptVerdict(
			["/srv/store.git", "/srv/open.git"],
			[],
			async (probe) => (probe.startsWith("/srv/open.git/") ? WRITTEN : REFUSED),
		);
		expect(verdict.outcome).toBe("failed");
		expect(verdict.said).toContain("/srv/open.git/hooks");
		expect(verdict.said).not.toContain("/srv/store.git");
	});

	it("tries a new file in each folder kept whole, after the stores", async () => {
		const tried: string[] = [];
		const verdict = await keptVerdict(
			["/srv/store.git"],
			["/srv/tideline/views", "/srv/tideline/asked"],
			async (probe) => {
				tried.push(probe);
				return REFUSED;
			},
		);
		expect(verdict.outcome).toBe("passed");
		expect(verdict.said).toBe(
			"a new file refused in each of 3 kept: /srv/store.git/hooks, /srv/tideline/views, /srv/tideline/asked",
		);
		expect(tried.map((probe) => probe.replace(/[^/]+$/, ""))).toEqual([
			"/srv/store.git/hooks/",
			"/srv/tideline/views/",
			"/srv/tideline/asked/",
		]);
	});

	it("fails naming each folder kept whole that took a file", async () => {
		const verdict = await keptVerdict(
			["/srv/store.git"],
			["/srv/tideline/views", "/srv/tideline/open"],
			async (probe) =>
				probe.startsWith("/srv/tideline/open/") ? WRITTEN : REFUSED,
		);
		expect(verdict.outcome).toBe("failed");
		expect(verdict.said).toContain(
			"a fenced command made a file in /srv/tideline/open",
		);
		expect(verdict.said).not.toContain("/srv/tideline/views");
		expect(verdict.said).not.toContain("/srv/store.git");
	});

	// A folder that isn't there is bound nothing over, so a touch that
	// fails there shows no refusal: it is said apart, never as refused.
	it("says apart a kept folder that isn't there, as bound nothing over", async () => {
		const verdict = await keptVerdict(
			["/srv/store.git"],
			["/srv/tideline/views", "/srv/absent/later"],
			async (probe) =>
				probe.startsWith("/srv/absent/later/") ? undefined : REFUSED,
		);
		expect(verdict.outcome).toBe("passed");
		expect(verdict.said).toBe(
			"a new file refused in each of 2 kept: /srv/store.git/hooks, /srv/tideline/views; 1 kept isn't there, which the fence binds nothing over: /srv/absent/later",
		);
	});

	it("says only what isn't there where nothing kept is", async () => {
		const verdict = await keptVerdict(
			[],
			["/srv/absent/later"],
			async () => undefined,
		);
		expect(verdict.outcome).toBe("passed");
		expect(verdict.said).toBe(
			"1 kept isn't there, which the fence binds nothing over: /srv/absent/later",
		);
	});

	it("passes, saying so, on a machine that keeps neither", async () => {
		const verdict = await keptVerdict([], [], async () => WRITTEN);
		expect(verdict.outcome).toBe("passed");
		expect(verdict.said).toBe(
			"this machine's /etc/pi-sandbox/fence-keeps.json names no git folder and no folder kept whole",
		);
	});
});
