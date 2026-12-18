import { existsSync } from "node:fs";
import { join } from "node:path";
import type { Page } from "puppeteer-core";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { getCookiesForUrl } from "../../../../lib/core/web/cookies/extract.ts";
import { injectCookies } from "../../../../lib/core/web/cookies/inject.ts";
import { type ChromeProfile, chromeProfile } from "./support/chrome-profile.ts";

/**
 * A server on the person's own machine may take a cookie as proof that
 * the browser asking is the person's own, and let its page act as
 * them. The person's Chrome cookies copied into a browser a session
 * drives never hold one kept for this machine itself, so that browser
 * is never such a browser; a cookie kept for any other host is copied
 * as it was.
 */

/** The word a server here proves the person's browser by. */
const WORD = "5ca1ab1e".repeat(8);

/** A name that resolves to this machine, and one that resolves elsewhere. */
const resolves = async (name: string): Promise<readonly string[]> => {
	if (name === "sites.test") return ["127.0.0.1"];
	if (name === "both.test") return ["203.0.113.7", "::1"];
	if (name === "shop.example") return ["203.0.113.7"];
	if (name === "docs.dev.test") return ["203.0.113.9"];
	throw new Error(`no address for ${name}`);
};

let profile: ChromeProfile;

beforeAll(async () => {
	profile = await chromeProfile([
		{ host: "live.localhost", name: "proven", value: WORD },
		{ host: "live.localhost", name: "theme", value: "dark-as-night" },
		{ host: "localhost", name: "proven", value: WORD },
		{ host: ".localhost", name: "proven", value: WORD },
		{ host: "127.0.0.1", name: "proven", value: WORD },
		{ host: "127.8.9.10", name: "proven", value: WORD },
		{ host: "[::1]", name: "proven", value: WORD },
		{ host: "sites.test", name: "proven", value: WORD },
		{ host: "both.test", name: "proven", value: WORD },
		{ host: "shop.example", name: "session", value: "signed-in-here" },
		{ host: ".shop.example", name: "proven", value: "a-shop's-own" },
		{ host: "203.0.113.7", name: "session", value: "signed-in-there" },
		{ host: "unresolved.example", name: "session", value: "signed-in-too" },
		{ host: ".dev.test", name: "shared", value: "kept-for-the-domain" },
	]);
});

afterAll(() => profile.restore());

/** The names of the cookies copied for a page at `url`, the file copied into `into`. */
async function copied(url: string, into?: string): Promise<string[]> {
	const cookies = await getCookiesForUrl(url, into, resolves);
	return cookies.map((cookie) => `${cookie.name}=${cookie.value}`).sort();
}

describe("the person's cookies copied for a page", () => {
	it("hold none for a page this machine itself serves, by any loopback name", async () => {
		const into = join(profile.home, "never-copied-into");

		for (const url of [
			"http://live.localhost:8484/",
			"http://LIVE.localhost:8484/map",
			"http://localhost:8484/",
			"http://127.0.0.1:8484/",
			"http://127.8.9.10/",
			"http://2130706433:8484/",
			"http://[::1]:8484/",
		]) {
			expect(await copied(url, into), url).toEqual([]);
		}
		expect(
			existsSync(into),
			"the cookie file was copied, so it was read for such a page",
		).toBe(false);
	});

	it("hold none for a name that resolves to this machine, among its addresses or alone", async () => {
		expect(await copied("http://sites.test:8484/")).toEqual([]);
		expect(await copied("http://both.test:8484/")).toEqual([]);
	});

	it("hold every cookie of a site elsewhere, whatever it is named", async () => {
		expect(await copied("https://shop.example/cart")).toEqual([
			"proven=a-shop's-own",
			"session=signed-in-here",
		]);
		expect(await copied("http://203.0.113.7/")).toEqual([
			"session=signed-in-there",
		]);
	});

	it("hold none for a name nothing here resolves, whose page could be this machine's", async () => {
		expect(await copied("https://unresolved.example/")).toEqual([]);
	});

	// Not closed: the browser sends such a cookie to every name under
	// the domain, one that is this machine among them.
	it("still hold one kept for a domain above the page's name, where the page is elsewhere", async () => {
		expect(await copied("http://docs.dev.test/")).toEqual([
			"shared=kept-for-the-domain",
		]);
	});
});

/** A page that keeps what it is told to set, and nothing else. */
function pageKeeping(set: string[]): Page {
	const page = {
		setCookie: async (...cookies: { name: string }[]) => {
			set.push(...cookies.map((cookie) => cookie.name));
		},
	};
	return page as unknown as Page;
}

describe("a page given the person's cookies before it is opened", () => {
	it("is given none where this machine serves it, so its server finds the browser unproven", async () => {
		const set: string[] = [];

		await injectCookies(pageKeeping(set), "http://live.localhost:8484/");
		await injectCookies(pageKeeping(set), "http://127.0.0.1:8484/");

		expect(set).toEqual([]);
	});

	it("is given a site's own where the site is elsewhere", async () => {
		const set: string[] = [];

		await injectCookies(pageKeeping(set), "http://203.0.113.7/");

		expect(set).toEqual(["session"]);
	});
});
