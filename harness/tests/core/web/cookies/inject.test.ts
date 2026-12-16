/**
 * Where the person's cookies are set: only into a profile that lies in
 * the folder the fence hides, since a profile elsewhere is one a fenced
 * command reads.
 */

import type { Page } from "puppeteer-core";
import { afterEach, describe, expect, it, vi } from "vitest";
import { injectCookies } from "../../../../lib/core/web/cookies/inject.ts";
import { sealedDir } from "../../../../lib/core/web/sealed.ts";

const profile = vi.hoisted(() => ({ at: "" }));

vi.mock("../../../../lib/core/web/browser/profile.ts", () => ({
	ownProfileDir: () => profile.at,
}));

vi.mock("../../../../lib/core/web/cookies/extract.ts", () => ({
	getCookiesForUrl: async () => [{ name: "session", value: "sealed" }],
}));

/** A page that keeps what was set into it. */
function page(): { page: Page; set: unknown[] } {
	const set: unknown[] = [];
	const setCookie = async (...cookies: unknown[]) => {
		set.push(...cookies);
	};
	return { page: { setCookie } as unknown as Page, set };
}

describe("setting the person's cookies into the browser a tool drives", () => {
	afterEach(() => vi.unstubAllEnvs());

	it("sets them into a profile in the sealed folder", async () => {
		vi.stubEnv("XDG_STATE_HOME", "/state");
		profile.at = `${sealedDir()}/chrome/1-ab`;
		const { page: driven, set } = page();

		await injectCookies(driven, "https://example.org/");

		expect(set).toHaveLength(1);
	});

	it("sets none into a profile in the temporary folder", async () => {
		vi.stubEnv("XDG_STATE_HOME", "/state");
		profile.at = "/tmp/pi-web-chrome/1-ab";
		const { page: driven, set } = page();

		await injectCookies(driven, "https://example.org/");

		expect(set).toEqual([]);
	});
});
