import type { Browser } from "puppeteer-core";
import { afterEach, describe, expect, it } from "vitest";
import {
	getBrowser,
	sharedState,
} from "../../../../lib/core/web/browser/shared.ts";
import { CookieJar } from "../../../../lib/core/web/jar.ts";

/**
 * The cookies page reads share live on the process, so they outlive a
 * reload onto a newer harness. One an older harness filled may hold a
 * cookie of the person's it copied for a page of this machine, which
 * the harness that copies none must not seed a read with.
 */

/** A browser that is up, as an older harness left it over the pipe. */
function keptBrowser(): Browser {
	const kept = {
		connected: true,
		process: () => ({ spawnargs: ["--remote-debugging-pipe"] }),
	};
	return kept as unknown as Browser;
}

afterEach(() => {
	const state = sharedState();
	state.browser = undefined;
	state.jar = undefined;
	state.jarOfThisRule = undefined;
});

describe("the cookies page reads share, kept from before a reload", () => {
	it("are begun anew once by the harness that copies none for this machine", async () => {
		const filled = new CookieJar();
		filled.absorb(
			[],
			[{ name: "proven", value: "word", domain: "live.localhost", path: "/" }],
		);
		const state = sharedState();
		state.browser = keptBrowser();
		state.jar = filled;

		await getBrowser();

		expect(state.jar).not.toBe(filled);
		expect(state.jar?.contents()).toEqual([]);
	});

	it("are kept from then on, so reads go on sharing what sites set", async () => {
		const state = sharedState();
		state.browser = keptBrowser();
		await getBrowser();
		const begun = state.jar;
		begun?.absorb(
			[],
			[{ name: "clearance", value: "ok", domain: "shop.example", path: "/" }],
		);

		await getBrowser();

		expect(state.jar).toBe(begun);
		expect(state.jar?.contents().map((cookie) => cookie.name)).toEqual([
			"clearance",
		]);
	});
});
